use super::counts::{self, CountQuery};
use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    Json,
};
use log::{debug, trace};
use reqwest::StatusCode;
use sea_orm::{ActiveModelTrait, ColumnTrait, Condition, EntityTrait, QueryFilter, Set};
use serde::Deserialize;
use serde_json::json;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    ctx::Context,
    error::{Error, ErrorResponse},
    model::{
        factors::{self, ActiveModel, Model},
        frontiers::{self, Entity as Frontiers},
        page::Page,
        prelude::*,
        sea_orm_active_enums::{FactorType, InfluenceType},
    },
    state::AppState,
};

/// List the methodological adjustment factors of a count.
#[utoipa::path(
    tag = "Factors",
    get,
    path = "/api/projects/{project}/frontiers/{frontier}/factors",
    operation_id = "listFactors",
    responses(
        (status = OK, description = "Success", body = Page<factors::Model>),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project not founded.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(
        ("project" = Uuid, description = "Project Unique ID."),
        ("frontier" = Uuid, Path, description = "Frontier Unique ID."),
        CountQuery,
    ),
    security(("fpa-security" = []))
)]
pub async fn list(
    Path((project, frontier)): Path<(Uuid, Uuid)>,
    Query(query): Query<CountQuery>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    debug!(
        "List all factors for a Frontier (project: {} - frontier: {})",
        project, frontier
    );

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;

    let count = counts::resolve(project, frontier, query.count, false, &db).await?;
    let items = Factors::find()
        .filter(factors::Column::CountId.eq(count.count_id))
        .all(&db)
        .await?;
    let mut page: Page<Model> = Page::new();
    page.pages = 1;
    page.index = 1;
    page.size = items.len() as u64;
    page.records = items.len() as u64;
    page.items = items;

    trace!("::: {:?}", json!(page));
    Ok(Json(page))
}

/// Adjustments Factors's properties.
#[derive(Debug, Deserialize, ToSchema)]
pub struct FactorParam {
    /// Methodological factor of the count.
    pub factor: FactorType,
    /// Influence of the factor on this count.
    pub influence: InfluenceType,
}

/// Update a methodological adjustment factor of an editable count.
#[utoipa::path(
    tag = "Factors",
    put,
    path = "/api/projects/{project}/frontiers/{frontier}/factors",
    operation_id = "updateFactor",
    responses(
        (status = OK, description = "Success", body = factors::Model),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project not founded.", body = ErrorResponse),
        (status = CONFLICT, description = "The selected count is finalized and read-only.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(
        ("project" = Uuid, description = "Project Unique ID."),
        ("frontier" = Uuid, Path, description = "Frontier Unique ID."),
        CountQuery,
    ),
    security(("fpa-security" = []))
)]
pub async fn update(
    Path((project, frontier)): Path<(Uuid, Uuid)>,
    Query(query): Query<CountQuery>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
    Json(params): Json<FactorParam>,
) -> Result<impl IntoResponse, Error> {
    debug!(
        "Update a adjustement Factor (project: {} - frontier: {} - params: {:?})",
        project, frontier, params
    );

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;

    let count = counts::resolve(project, frontier, query.count, true, &db).await?;
    let mut conditions = Condition::all();
    conditions = conditions.add(factors::Column::CountId.eq(count.count_id));
    conditions = conditions.add(frontiers::Column::Project.eq(project));
    conditions = conditions.add(factors::Column::Frontier.eq(frontier));
    conditions = conditions.add(factors::Column::Factor.eq(params.factor));

    let data = match Factors::find()
        .inner_join(Frontiers)
        .filter(conditions)
        .one(&db)
        .await?
    {
        Some(v) => v,
        None => return Err(Error::NotFound),
    };

    let mut data: ActiveModel = data.into();
    data.influence = Set(params.influence);

    let data: Model = data.update(&db).await?;
    match db.commit().await {
        Ok(it) => it,
        Err(_) => return Err(Error::DatabaseTransaction),
    }

    trace!("::: {:?}", json!(data));
    Ok((StatusCode::OK, Json(data)))
}
