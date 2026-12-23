use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};
use serde::Deserialize;
use uuid::Uuid;

use super::{frontiers as frontier_handlers, functions as function_handlers};
use crate::{
    ctx::Context,
    error::Error,
    model::{
        frontier_counts::{self, Entity, Model},
        frontiers, functions,
        prelude::*,
        sea_orm_active_enums::CountType,
    },
    state::AppState,
};

#[derive(Debug, Default, Deserialize)]
pub struct CountQuery {
    pub count: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct CountInput {
    pub name: String,
    #[serde(default)]
    pub stage: String,
    pub count_type: CountType,
    pub use_adjustment_factors: bool,
    pub use_empirical_factors: bool,
    pub source_count: Option<Uuid>,
}

impl CountInput {
    fn validate(&self) -> Result<(), Error> {
        if self.name.trim().is_empty()
            || self.name.trim().chars().count() > 255
            || self.stage.trim().chars().count() > 255
        {
            return Err(Error::CountMetadataInvalid);
        }
        Ok(())
    }
}

async fn boundary(
    project: Uuid,
    frontier: Uuid,
    db: &DatabaseTransaction,
) -> Result<frontiers::Model, Error> {
    Frontiers::find_by_id(frontier)
        .filter(frontiers::Column::Project.eq(project))
        .one(db)
        .await?
        .ok_or(Error::NotFound)
}

// Omitted count IDs select the latest measurement for older API clients.
pub async fn resolve(
    project: Uuid,
    frontier: Uuid,
    id: Option<Uuid>,
    write: bool,
    db: &DatabaseTransaction,
) -> Result<Model, Error> {
    boundary(project, frontier, db).await?;
    let mut query = Entity::find().filter(frontier_counts::Column::Frontier.eq(frontier));
    if let Some(id) = id {
        query = query.filter(frontier_counts::Column::CountId.eq(id));
    }
    query = query
        .order_by_desc(frontier_counts::Column::CreatedAt)
        .order_by_desc(frontier_counts::Column::CountId);
    if write {
        query = query.lock_exclusive();
    }
    let count = query.one(db).await?.ok_or(Error::NotFound)?;
    if write && count.closed_at.is_some() {
        return Err(Error::CountClosed);
    }
    Ok(count)
}

pub async fn list(
    Path((project, frontier)): Path<(Uuid, Uuid)>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    boundary(project, frontier, &db).await?;
    let counts = Entity::find()
        .filter(frontier_counts::Column::Frontier.eq(frontier))
        .order_by_desc(frontier_counts::Column::CreatedAt)
        .order_by_desc(frontier_counts::Column::CountId)
        .all(&db)
        .await?;
    Ok(Json(counts))
}

pub async fn by_id(
    Path((project, frontier, count)): Path<(Uuid, Uuid, Uuid)>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    Ok(Json(
        resolve(project, frontier, Some(count), false, &db).await?,
    ))
}

pub async fn initial(
    boundary: &frontiers::Model,
    count_type: CountType,
    db: &DatabaseTransaction,
) -> Result<Model, Error> {
    Ok(frontier_counts::ActiveModel {
        count_id: Set(boundary.frontier),
        frontier: Set(boundary.frontier),
        tenant: Set(boundary.tenant),
        source_count: Set(None),
        name: Set("Initial count".to_string()),
        stage: Set(String::new()),
        count_type: Set(count_type),
        created_at: Set(Utc::now().into()),
        use_adjustment_factors: Set(boundary.use_adjustment_factors),
        use_empirical_factors: Set(boundary.use_empirical_factors),
        closed_at: Set(None),
        frozen_functions: Set(None),
        result: Set(None),
        original_frozen_functions: Set(None),
        original_result: Set(None),
        reconciled_at: Set(None),
    }
    .insert(db)
    .await?)
}

pub async fn create(
    Path((project, frontier)): Path<(Uuid, Uuid)>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
    Json(input): Json<CountInput>,
) -> Result<impl IntoResponse, Error> {
    input.validate()?;
    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    let boundary = boundary(project, frontier, &db).await?;
    let source = if let Some(id) = input.source_count {
        let source = resolve(project, frontier, Some(id), false, &db).await?;
        // The source count must be finalized, so copying cannot race with edits.
        if source.closed_at.is_none() {
            return Err(Error::CountMetadataInvalid);
        }
        Some(source)
    } else {
        None
    };
    let count = frontier_counts::ActiveModel {
        count_id: Set(Uuid::now_v7()),
        frontier: Set(frontier),
        tenant: Set(boundary.tenant),
        source_count: Set(input.source_count),
        name: Set(input.name.trim().to_owned()),
        stage: Set(input.stage.trim().to_owned()),
        count_type: Set(input.count_type),
        created_at: Set(Utc::now().into()),
        use_adjustment_factors: Set(input.use_adjustment_factors),
        use_empirical_factors: Set(input.use_empirical_factors),
        closed_at: Set(None),
        frozen_functions: Set(None),
        result: Set(None),
        original_frozen_functions: Set(None),
        original_result: Set(None),
        reconciled_at: Set(None),
    }
    .insert(&db)
    .await?;
    if let Some(source) = source {
        for old in Factors::find()
            .filter(crate::model::factors::Column::CountId.eq(source.count_id))
            .all(&db)
            .await?
        {
            let mut factor: crate::model::factors::ActiveModel = old.into();
            factor.count_id = Set(count.count_id);
            factor.insert(&db).await?;
        }
        for old in Empiricals::find()
            .filter(crate::model::empiricals::Column::CountId.eq(source.count_id))
            .all(&db)
            .await?
        {
            let mut empirical: crate::model::empiricals::ActiveModel = old.into();
            empirical.count_id = Set(count.count_id);
            empirical.insert(&db).await?;
        }
        function_handlers::copy_baseline(&source, &count, &db, &ctx).await?;
    } else {
        frontier_handlers::add_factors(&db, frontier, count.count_id, boundary.tenant).await?;
        frontier_handlers::add_empiricals(
            &db,
            frontier,
            count.count_id,
            boundary.tenant,
            state.configuration(),
        )
        .await?;
    }
    db.commit().await.map_err(|_| Error::DatabaseTransaction)?;
    Ok((StatusCode::CREATED, Json(count)))
}

pub async fn update(
    Path((project, frontier, count)): Path<(Uuid, Uuid, Uuid)>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
    Json(input): Json<CountInput>,
) -> Result<impl IntoResponse, Error> {
    input.validate()?;
    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    let previous = resolve(project, frontier, Some(count), true, &db).await?;
    if input.count_type != previous.count_type {
        let records = Functions::find()
            .filter(functions::Column::CountId.eq(count))
            .all(&db)
            .await?;
        if records
            .iter()
            .any(|f| !input.count_type.accepts(f.count_action))
        {
            return Err(Error::CountScopeInvalid);
        }
    }
    let mut data: frontier_counts::ActiveModel = previous.into();
    data.name = Set(input.name.trim().to_owned());
    data.stage = Set(input.stage.trim().to_owned());
    data.count_type = Set(input.count_type);
    data.use_adjustment_factors = Set(input.use_adjustment_factors);
    data.use_empirical_factors = Set(input.use_empirical_factors);
    let updated = data.update(&db).await?;
    db.commit().await.map_err(|_| Error::DatabaseTransaction)?;
    Ok(Json(updated))
}

pub async fn finalize(
    Path((project, frontier, count)): Path<(Uuid, Uuid, Uuid)>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    let selected = resolve(project, frontier, Some(count), false, &db).await?;
    if selected.closed_at.is_some() {
        return Ok(Json(selected));
    }
    let selected = resolve(project, frontier, Some(count), true, &db).await?;
    let records = function_handlers::count_functions(&selected, &db).await?;
    let result = super::count_results::measure(&selected, &records, &db).await?;
    let mut data: frontier_counts::ActiveModel = selected.into();
    data.result = Set(Some(
        serde_json::to_value(result).map_err(|_| Error::DatabaseTransaction)?,
    ));
    data.frozen_functions = Set(Some(
        serde_json::to_value(records).map_err(|_| Error::DatabaseTransaction)?,
    ));
    data.closed_at = Set(Some(Utc::now().into()));
    let updated = data.update(&db).await?;
    db.commit().await.map_err(|_| Error::DatabaseTransaction)?;
    Ok(Json(updated))
}

/// Correct a finalized legacy enhancement using its original frozen measurement and baseline.
/// The prior snapshot and result are retained for audit; repeated requests are idempotent.
pub async fn reconcile(
    Path((project, frontier, count)): Path<(Uuid, Uuid, Uuid)>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    resolve(project, frontier, Some(count), false, &db).await?;
    let selected = Entity::find_by_id(count)
        .filter(frontier_counts::Column::Frontier.eq(frontier))
        .lock_exclusive()
        .one(&db)
        .await?
        .ok_or(Error::NotFound)?;
    if selected.count_type != CountType::Enhancement
        || selected.source_count.is_none()
        || selected.closed_at.is_none()
    {
        return Err(Error::CountMetadataInvalid);
    }
    if selected.reconciled_at.is_some() {
        return Ok(Json(selected));
    }
    let original = selected
        .frozen_functions
        .clone()
        .ok_or(Error::CountMetadataInvalid)?;
    let records: Vec<function_handlers::Function> =
        serde_json::from_value(original.clone()).map_err(|_| Error::DatabaseTransaction)?;
    let effective = super::reconciliation::effective(&selected, records, &db).await?;
    let result =
        serde_json::to_value(super::count_results::measure(&selected, &effective, &db).await?)
            .map_err(|_| Error::DatabaseTransaction)?;
    let snapshot = serde_json::to_value(effective).map_err(|_| Error::DatabaseTransaction)?;
    if selected.result.as_ref() == Some(&result) && original == snapshot {
        return Ok(Json(selected));
    }
    let original_result = selected.result.clone();
    let mut updated: frontier_counts::ActiveModel = selected.into();
    updated.original_frozen_functions = Set(Some(original));
    updated.original_result = Set(original_result);
    updated.frozen_functions = Set(Some(snapshot));
    updated.result = Set(Some(result));
    updated.reconciled_at = Set(Some(Utc::now().into()));
    let updated = updated.update(&db).await?;
    db.commit().await.map_err(|_| Error::DatabaseTransaction)?;
    Ok(Json(updated))
}
