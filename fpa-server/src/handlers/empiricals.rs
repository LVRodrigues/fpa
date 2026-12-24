use super::counts::{self, CountQuery};
use std::sync::Arc;

use crate::{
    ctx::Context,
    error::{Error, ErrorResponse},
    model::{
        empiricals::{self, ActiveModel, Model},
        frontiers::{self, Entity as Frontiers},
        page::Page,
        prelude::*,
        sea_orm_active_enums::EmpiricalType,
    },
    state::AppState,
};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use log::{debug, trace};
use sea_orm::{ActiveModelTrait, ColumnTrait, Condition, EntityTrait, QueryFilter, Set};
use serde::Deserialize;
use serde_json::json;
use utoipa::ToSchema;
use uuid::Uuid;

/// List the empirical adjustment factors of a count.
#[utoipa::path(
    tag = "Empiricals",
    get,
    path = "/api/projects/{project}/frontiers/{frontier}/empiricals",
    operation_id = "listEmpiricals",
    responses(
        (status = OK, description = "Success", body = Page<empiricals::Model>),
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
        "List all Empirical's Factor for a Frontier (project: {} - frontier: {})",
        project, frontier
    );

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;

    let count = counts::resolve(project, frontier, query.count, false, &db).await?;
    let items = Empiricals::find()
        .filter(empiricals::Column::CountId.eq(count.count_id))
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

/// Empirical's properties.
#[derive(Debug, Deserialize, ToSchema)]
pub struct EmpiricalParam {
    /// Empirical`s Factor
    pub empirical: EmpiricalType,
    /// Productivity in hours per FP (1–50), or an additional effort percentage (0–100).
    pub value: i32,
}

/// Update an empirical adjustment factor of an editable count.
#[utoipa::path(
    tag = "Empiricals",
    put,
    path = "/api/projects/{project}/frontiers/{frontier}/empiricals",
    operation_id = "updateEmpirical",
    responses(
        (status = OK, description = "Success", body = empiricals::Model),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project not founded.", body = ErrorResponse),
        (status = CONFLICT, description = "The selected count is finalized and read-only.", body = ErrorResponse),
        (status = NOT_ACCEPTABLE, description = "Empirical value outside the permitted range.", body = ErrorResponse),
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
    Json(params): Json<EmpiricalParam>,
) -> Result<impl IntoResponse, Error> {
    debug!(
        "Update a Empirical Factor (project: {} - frontier: {} - params: {:?})",
        project, frontier, params
    );

    if params.empirical == EmpiricalType::Productivity {
        if params.value < 1 || params.value > 50 {
            return Err(Error::ProductivityInvalid);
        }
    } else {
        if params.value < 0 || params.value > 100 {
            return Err(Error::EmpiricalInvalid);
        }
    }

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;

    let count = counts::resolve(project, frontier, query.count, true, &db).await?;
    let mut conditions = Condition::all();
    conditions = conditions.add(empiricals::Column::CountId.eq(count.count_id));
    conditions = conditions.add(frontiers::Column::Project.eq(project));
    conditions = conditions.add(empiricals::Column::Frontier.eq(frontier));
    conditions = conditions.add(empiricals::Column::Empirical.eq(params.empirical));

    let data = match Empiricals::find()
        .inner_join(Frontiers)
        .filter(conditions)
        .one(&db)
        .await?
    {
        Some(v) => v,
        None => return Err(Error::NotFound),
    };

    let mut data: ActiveModel = data.into();
    data.value = Set(params.value);

    let data: Model = data.update(&db).await?;
    match db.commit().await {
        Ok(it) => it,
        Err(_) => return Err(Error::DatabaseTransaction),
    };

    trace!("::: {:?}", json!(data));
    Ok((StatusCode::OK, Json(data)))
}
