use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};
use serde::Deserialize;
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{frontiers as frontier_handlers, functions as function_handlers};
use crate::{
    ctx::Context,
    error::{Error, ErrorResponse},
    model::{
        frontier_counts::{self, Entity, Model},
        frontiers, functions,
        prelude::*,
        sea_orm_active_enums::CountType,
    },
    state::AppState,
};

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct CountQuery {
    /// Count ID. If omitted, the latest non-generated count of the frontier is used.
    pub count: Option<Uuid>,
}

/// Count metadata and initial factor settings.
#[derive(Debug, Deserialize, ToSchema)]
pub struct CountInput {
    /// Non-empty count name, trimmed on save.
    #[schema(min_length = 1, max_length = 255)]
    pub name: String,
    /// Project stage used to group compatible counts.
    #[serde(default)]
    #[schema(max_length = 255, default = "")]
    pub stage: String,
    pub count_type: CountType,
    pub use_adjustment_factors: bool,
    pub use_empirical_factors: bool,
    /// Optional finalized source for application or development counts. Enhancement requires a
    /// finalized application count from the same frontier. The source cannot be changed on update.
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
    } else {
        query = query.filter(frontier_counts::Column::GeneratedApplication.eq(false));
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

#[utoipa::path(
    tag = "Counts",
    get,
    path = "/api/projects/{project}/frontiers/{frontier}/counts",
    operation_id = "listFrontierCounts",
    description = "List the frontier history in reverse creation order, including draft, finalized and generated application counts.",
    responses(
        (status = OK, description = "Success.", body = [Model]),
        (status = UNAUTHORIZED, description = "Invalid or missing access token.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project, frontier, count or source was not found.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Service temporarily unavailable.", body = ErrorResponse),
    ),
    params(
        ("project" = Uuid, Path, description = "Project ID."),
        ("frontier" = Uuid, Path, description = "Frontier ID."),
    ),
    security(("fpa-security" = []))
)]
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

#[utoipa::path(
    tag = "Counts",
    get,
    path = "/api/projects/{project}/frontiers/{frontier}/counts/{count}",
    operation_id = "getFrontierCount",
    description = "Retrieve metadata and the preserved result of a specific count.",
    responses(
        (status = OK, description = "Success.", body = Model),
        (status = UNAUTHORIZED, description = "Invalid or missing access token.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project, frontier, count or source was not found.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Service temporarily unavailable.", body = ErrorResponse),
    ),
    params(
        ("project" = Uuid, Path, description = "Project ID."),
        ("frontier" = Uuid, Path, description = "Frontier ID."),
        ("count" = Uuid, Path, description = "Count ID."),
    ),
    security(("fpa-security" = []))
)]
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
    // A new frontier has no application inventory yet.
    let count_type = if count_type == CountType::Enhancement {
        CountType::Application
    } else {
        count_type
    };
    Ok(frontier_counts::ActiveModel {
        count_id: Set(boundary.frontier),
        frontier: Set(boundary.frontier),
        tenant: Set(boundary.tenant),
        source_count: Set(None),
        generated_application: Set(false),
        name: Set("Initial count".to_string()),
        stage: Set(String::new()),
        count_type: Set(count_type),
        created_at: Set(OffsetDateTime::now_utc()),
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

async fn copy_factors(source: Uuid, target: Uuid, db: &DatabaseTransaction) -> Result<(), Error> {
    for old in Factors::find()
        .filter(crate::model::factors::Column::CountId.eq(source))
        .all(db)
        .await?
    {
        let mut factor: crate::model::factors::ActiveModel = old.into();
        factor.count_id = Set(target);
        factor.insert(db).await?;
    }
    for old in Empiricals::find()
        .filter(crate::model::empiricals::Column::CountId.eq(source))
        .all(db)
        .await?
    {
        let mut empirical: crate::model::empiricals::ActiveModel = old.into();
        empirical.count_id = Set(target);
        empirical.insert(db).await?;
    }
    Ok(())
}

async fn enhancement_baseline(
    project: Uuid,
    frontier: Uuid,
    source_id: Option<Uuid>,
    db: &DatabaseTransaction,
) -> Result<Model, Error> {
    let source_id = source_id.ok_or(Error::CountBaselineRequired)?;
    let source = resolve(project, frontier, Some(source_id), false, db).await?;
    if source.closed_at.is_none() || source.count_type != CountType::Application {
        return Err(Error::CountBaselineRequired);
    }
    Ok(source)
}

#[utoipa::path(
    tag = "Counts",
    post,
    path = "/api/projects/{project}/frontiers/{frontier}/counts",
    operation_id = "createFrontierCount",
    description = "Create an editable count. Enhancement requires a finalized application baseline in this frontier. Copying a source reuses its retained functions and factors.",
    request_body = CountInput,
    responses(
        (status = CREATED, description = "Success.", body = Model),
        (status = UNAUTHORIZED, description = "Invalid or missing access token.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Only organization administrators may perform this action.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project, frontier, count or source was not found.", body = ErrorResponse),
        (status = NOT_ACCEPTABLE, description = "Invalid metadata, count scope or required application baseline.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Service temporarily unavailable.", body = ErrorResponse),
    ),
    params(
        ("project" = Uuid, Path, description = "Project ID."),
        ("frontier" = Uuid, Path, description = "Frontier ID."),
    ),
    security(("fpa-security" = []))
)]
pub async fn create(
    Path((project, frontier)): Path<(Uuid, Uuid)>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
    Json(input): Json<CountInput>,
) -> Result<impl IntoResponse, Error> {
    input.validate()?;
    let ctx = context.unwrap();
    ctx.require_administrator()?;
    let db = state.connection(ctx.tenant()).await?;
    let boundary = boundary(project, frontier, &db).await?;
    let source = if input.count_type == CountType::Enhancement {
        Some(enhancement_baseline(project, frontier, input.source_count, &db).await?)
    } else if let Some(id) = input.source_count {
        let source = resolve(project, frontier, Some(id), false, &db).await?;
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
        generated_application: Set(false),
        name: Set(input.name.trim().to_owned()),
        stage: Set(input.stage.trim().to_owned()),
        count_type: Set(input.count_type),
        created_at: Set(OffsetDateTime::now_utc()),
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
        copy_factors(source.count_id, count.count_id, &db).await?;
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

#[utoipa::path(
    tag = "Counts",
    put,
    path = "/api/projects/{project}/frontiers/{frontier}/counts/{count}",
    operation_id = "updateFrontierCount",
    description = "Update an editable count. The source ID remains the original source. Changing the count type must be compatible with its functions and baseline.",
    request_body = CountInput,
    responses(
        (status = OK, description = "Success.", body = Model),
        (status = UNAUTHORIZED, description = "Invalid or missing access token.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project, frontier, count or source was not found.", body = ErrorResponse),
        (status = NOT_ACCEPTABLE, description = "Invalid metadata, count scope or required application baseline.", body = ErrorResponse),
        (status = CONFLICT, description = "The count is finalized and read-only.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Service temporarily unavailable.", body = ErrorResponse),
    ),
    params(
        ("project" = Uuid, Path, description = "Project ID."),
        ("frontier" = Uuid, Path, description = "Frontier ID."),
        ("count" = Uuid, Path, description = "Count ID."),
    ),
    security(("fpa-security" = []))
)]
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
        if input.count_type == CountType::Enhancement {
            enhancement_baseline(project, frontier, previous.source_count, &db).await?;
        }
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

#[utoipa::path(
    tag = "Counts",
    post,
    path = "/api/projects/{project}/frontiers/{frontier}/counts/{count}/finalize",
    operation_id = "finalizeFrontierCount",
    description = "Freeze the measured functions and results. Finalizing a development or enhancement automatically generates its application baseline. Repeated requests return the finalized count.",
    responses(
        (status = OK, description = "Success.", body = Model),
        (status = UNAUTHORIZED, description = "Invalid or missing access token.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Only organization administrators may perform this action.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project, frontier, count or source was not found.", body = ErrorResponse),
        (status = NOT_ACCEPTABLE, description = "Required application baseline is missing or invalid.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Service temporarily unavailable.", body = ErrorResponse),
    ),
    params(
        ("project" = Uuid, Path, description = "Project ID."),
        ("frontier" = Uuid, Path, description = "Frontier ID."),
        ("count" = Uuid, Path, description = "Count ID."),
    ),
    security(("fpa-security" = []))
)]
pub async fn finalize(
    Path((project, frontier, count)): Path<(Uuid, Uuid, Uuid)>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    let ctx = context.unwrap();
    ctx.require_administrator()?;
    let db = state.connection(ctx.tenant()).await?;
    let selected = lock_count(project, frontier, count, &db).await?;
    if selected.closed_at.is_some() {
        if selected.count_type != CountType::Application {
            ensure_application(&selected, &db, &ctx).await?;
        }
        db.commit().await.map_err(|_| Error::DatabaseTransaction)?;
        return Ok(Json(selected));
    }
    if selected.count_type == CountType::Enhancement {
        enhancement_baseline(project, frontier, selected.source_count, &db).await?;
    }
    let records = function_handlers::count_functions(&selected, &db).await?;
    let result = super::count_results::measure(&selected, &records, &db).await?;
    let mut data: frontier_counts::ActiveModel = selected.into();
    data.result = Set(Some(
        serde_json::to_value(result).map_err(|_| Error::DatabaseTransaction)?,
    ));
    data.frozen_functions = Set(Some(
        serde_json::to_value(records).map_err(|_| Error::DatabaseTransaction)?,
    ));
    data.closed_at = Set(Some(OffsetDateTime::now_utc()));
    let updated = data.update(&db).await?;
    if updated.count_type != CountType::Application {
        ensure_application(&updated, &db, &ctx).await?;
    }
    db.commit().await.map_err(|_| Error::DatabaseTransaction)?;
    Ok(Json(updated))
}

async fn lock_count(
    project: Uuid,
    frontier: Uuid,
    count: Uuid,
    db: &DatabaseTransaction,
) -> Result<Model, Error> {
    boundary(project, frontier, db).await?;
    Entity::find_by_id(count)
        .filter(frontier_counts::Column::Frontier.eq(frontier))
        .lock_exclusive()
        .one(db)
        .await?
        .ok_or(Error::NotFound)
}

async fn ensure_application(
    source: &Model,
    db: &DatabaseTransaction,
    ctx: &Context,
) -> Result<Model, Error> {
    let closed_at = source.closed_at.ok_or(Error::CountMetadataInvalid)?;
    if source.count_type == CountType::Application {
        return Err(Error::CountMetadataInvalid);
    }
    let existing = Entity::find()
        .filter(frontier_counts::Column::SourceCount.eq(source.count_id))
        .filter(frontier_counts::Column::GeneratedApplication.eq(true))
        .one(db)
        .await?;
    if existing.is_none() {
        ctx.require_administrator()?;
    }
    if let Some(existing) = &existing {
        // A reconciliation of a legacy source may also require correcting its derived snapshot.
        if source.reconciled_at.is_none() || existing.reconciled_at == source.reconciled_at {
            return Ok(existing.clone());
        }
    }
    let previous = match &existing {
        Some(existing) => function_handlers::count_functions(existing, db).await?,
        None => Vec::new(),
    };
    let records = super::reconciliation::application_baseline(
        function_handlers::count_functions(source, db).await?,
        &previous,
    );
    let snapshot = serde_json::to_value(&records).map_err(|_| Error::DatabaseTransaction)?;
    let count = if let Some(existing) = existing {
        existing
    } else {
        let count = frontier_counts::ActiveModel {
            count_id: Set(Uuid::now_v7()),
            frontier: Set(source.frontier),
            tenant: Set(source.tenant),
            source_count: Set(Some(source.count_id)),
            generated_application: Set(true),
            name: Set(source.name.clone()),
            stage: Set(source.stage.clone()),
            count_type: Set(CountType::Application),
            created_at: Set(closed_at),
            use_adjustment_factors: Set(source.use_adjustment_factors),
            // Inventory size is independent of the effort spent delivering the source count.
            use_empirical_factors: Set(false),
            closed_at: Set(None),
            frozen_functions: Set(None),
            result: Set(None),
            original_frozen_functions: Set(None),
            original_result: Set(None),
            reconciled_at: Set(None),
        }
        .insert(db)
        .await?;
        copy_factors(source.count_id, count.count_id, db).await?;
        count
    };
    let result = serde_json::to_value(super::count_results::measure(&count, &records, db).await?)
        .map_err(|_| Error::DatabaseTransaction)?;
    let mut completed: frontier_counts::ActiveModel = count.clone().into();
    if count.closed_at.is_some() && count.original_result.is_none() {
        completed.original_result = Set(count.result);
        completed.original_frozen_functions = Set(count.frozen_functions);
    }
    completed.closed_at = Set(Some(closed_at));
    completed.frozen_functions = Set(Some(snapshot));
    completed.result = Set(Some(result));
    completed.reconciled_at = Set(source.reconciled_at);
    Ok(completed.update(db).await?)
}

/// Generate or retrieve the application snapshot of an already finalized delivery.
#[utoipa::path(
    tag = "Counts",
    post,
    path = "/api/projects/{project}/frontiers/{frontier}/counts/{count}/application",
    operation_id = "generateApplicationBaseline",
    description = "Generate or retrieve the immutable application snapshot for a finalized development or enhancement. Repeated requests return the same application count.",
    responses(
        (status = OK, description = "Success.", body = Model),
        (status = UNAUTHORIZED, description = "Invalid or missing access token.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Only organization administrators may perform this action.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project, frontier, count or source was not found.", body = ErrorResponse),
        (status = NOT_ACCEPTABLE, description = "The source is an application count or is not finalized.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Service temporarily unavailable.", body = ErrorResponse),
    ),
    params(
        ("project" = Uuid, Path, description = "Project ID."),
        ("frontier" = Uuid, Path, description = "Frontier ID."),
        ("count" = Uuid, Path, description = "Count ID."),
    ),
    security(("fpa-security" = []))
)]
pub async fn application(
    Path((project, frontier, count)): Path<(Uuid, Uuid, Uuid)>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    let source = lock_count(project, frontier, count, &db).await?;
    let generated = ensure_application(&source, &db, &ctx).await?;
    db.commit().await.map_err(|_| Error::DatabaseTransaction)?;
    Ok(Json(generated))
}

/// Correct a finalized legacy enhancement using its original frozen measurement and baseline.
/// The prior snapshot and result are retained for audit; repeated requests are idempotent.
#[utoipa::path(
    tag = "Counts",
    post,
    path = "/api/projects/{project}/frontiers/{frontier}/counts/{count}/reconcile",
    operation_id = "reconcileFrontierCount",
    description = "Reconcile a finalized historical enhancement with its source baseline and preserve the initial result for audit. Repeated requests are idempotent.",
    responses(
        (status = OK, description = "Success.", body = Model),
        (status = UNAUTHORIZED, description = "Invalid or missing access token.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Only organization administrators may perform this action.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project, frontier, count or source was not found.", body = ErrorResponse),
        (status = NOT_ACCEPTABLE, description = "The count is not a finalized enhancement with a source baseline.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Service temporarily unavailable.", body = ErrorResponse),
    ),
    params(
        ("project" = Uuid, Path, description = "Project ID."),
        ("frontier" = Uuid, Path, description = "Frontier ID."),
        ("count" = Uuid, Path, description = "Count ID."),
    ),
    security(("fpa-security" = []))
)]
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
    updated.reconciled_at = Set(Some(OffsetDateTime::now_utc()));
    let updated = updated.update(&db).await?;
    ensure_application(&updated, &db, &ctx).await?;
    db.commit().await.map_err(|_| Error::DatabaseTransaction)?;
    Ok(Json(updated))
}
