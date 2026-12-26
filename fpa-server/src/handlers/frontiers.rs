use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, Uri},
    response::IntoResponse,
    Json,
};
use log::{debug, trace};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseTransaction, DbErr, EntityTrait, Iterable,
    ModelTrait, PaginatorTrait, QueryFilter, Set,
};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    configuration::Configuration,
    model::{
        self, factors,
        prelude::Frontiers,
        sea_orm_active_enums::{EmpiricalType, FactorType, InfluenceType},
    },
};
use crate::{
    ctx::Context,
    error::{Error, ErrorResponse},
    model::{
        frontiers::{self, ActiveModel, Model},
        page::{Page, PageParams},
    },
    state::AppState,
};

/// Search for a set of Frontiers for a Project.
#[utoipa::path(
    tag = "Frontiers",
    get,
    path = "/api/projects/{project}/frontiers",
    operation_id = "listFrontiers",
    responses(
        (status = OK, description = "Page of frontiers, empty when none match.", body = Page<frontiers::Model>),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(
        ("project" = Uuid, description = "Project Unique ID."),
        PageParams,
    ),
    security(("fpa-security" = []))
)]
pub async fn list(
    Path(project): Path<Uuid>,
    Query(params): Query<PageParams>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    debug!("List of set of Frontiers (project: {}).", project);

    let mut conditions = Condition::all();
    conditions = conditions.add(frontiers::Column::Project.eq(project));
    if let Some(name) = params.name() {
        conditions = conditions.add(frontiers::Column::Name.ilike(format!("%{name}%")));
    }

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    let paginator = Frontiers::find()
        .filter(conditions)
        .paginate(&db, params.size());

    let items = paginator.fetch_page(params.page() - 1).await?;
    let mut page: Page<Model> = Page::new();
    page.pages = paginator.num_pages().await?;
    page.index = params.page();
    page.size = items.len() as u64;
    page.records = paginator.num_items().await?;
    page.items = items;

    Ok(Json(page))
}

/// Select a specific Frontier
#[utoipa::path(
    tag = "Frontiers",
    get,
    path = "/api/projects/{project}/frontiers/{frontier}",
    operation_id = "getFrontier",
    responses(
        (status = OK, description = "Success.", body = frontiers::Model),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project not founded.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(
        ("project" = Uuid, Path, description = "Project Unique ID."),
        ("frontier" = Uuid, Path, description = "Frontier Unique ID."),
    ),
    security(("fpa-security" = []))    
)]
pub async fn by_id(
    Path((project, frontier)): Path<(Uuid, Uuid)>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    debug!(
        "Select a specific Frontier (project: {} - frontier: {}).",
        project, frontier
    );

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;

    let mut conditions = Condition::all();
    conditions = conditions.add(frontiers::Column::Project.eq(project));
    conditions = conditions.add(frontiers::Column::Frontier.eq(frontier));

    let data = Frontiers::find().filter(conditions).one(&db).await?;
    let data = match data {
        Some(v) => Json(v),
        None => return Err(Error::NotFound),
    };

    Ok(data)
}

/// Frontier's properties.
#[derive(Debug, Deserialize, ToSchema)]
pub struct FrontierParam {
    /// Frontier's name.
    pub name: String,
    /// Description for the Frontier.
    pub description: Option<String>,
    /// Default methodological adjustment setting for new counts. Omission preserves the frontier setting on update.
    pub use_adjustment_factors: Option<bool>,
    /// Default empirical adjustment setting for new counts. Omission preserves the frontier setting on update.
    pub use_empirical_factors: Option<bool>,
}

/// Create a new Frontier for a selected Project.
#[utoipa::path(
    tag = "Frontiers",
    post,
    path = "/api/projects/{project}/frontiers",
    operation_id = "createFrontier",
    description = "Creates the frontier and its initial count and factors. A project with enhancement as its default starts with an application inventory.",
    responses(
        (status = CREATED, description = "Success.", body = frontiers::Model, headers(("Location", description = "New Frontier address."))),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Only organization administrators may perform this action.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project not found.", body = ErrorResponse),
        (status = CONFLICT, description = "The name must be unique for the selected project.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(
        ("project" = Uuid, Path, description = "Project Unique ID."),
    ),
    security(("fpa-security" = []))
)]
pub async fn create(
    Path(project): Path<Uuid>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
    Json(params): Json<FrontierParam>,
) -> Result<impl IntoResponse, Error> {
    debug!("Create a new Frontier (project: {}).", project);

    let ctx = context.unwrap();
    ctx.require_administrator()?;
    let db = state.connection(ctx.tenant()).await?;
    let config = state.configuration();

    let frontier = frontiers::ActiveModel {
        project: Set(project.clone()),
        tenant: Set(ctx.tenant().clone()),
        frontier: Set(Uuid::now_v7()),
        name: Set(params.name.to_owned()),
        description: Set(params.description.to_owned()),
        use_adjustment_factors: Set(params.use_adjustment_factors.unwrap_or(false)),
        use_empirical_factors: Set(params.use_empirical_factors.unwrap_or(false)),
    };
    let frontier = match frontier.insert(&db).await {
        Ok(v) => v,
        Err(e) => {
            match e.sql_err() {
                Some(sea_orm::SqlErr::UniqueConstraintViolation(_)) => {
                    return Err(Error::FrontierNameDuplicated)
                }
                _ => return Err(Error::FrontierCreate),
            };
        }
    };

    let project = model::projects::Entity::find_by_id(project)
        .one(&db)
        .await?
        .ok_or(Error::NotFound)?;
    let count = super::counts::initial(&frontier, project.count_type, &db).await?;
    trace!("Adding factors to the new Frontier.");
    match add_factors(&db, frontier.frontier, count.count_id, *ctx.tenant()).await {
        Ok(_) => (),
        Err(_) => return Err(Error::ProjectFactorCreate),
    };

    trace!("Adding empiricals to the new Frontier.");
    match add_empiricals(
        &db,
        frontier.frontier,
        count.count_id,
        *ctx.tenant(),
        config,
    )
    .await
    {
        Ok(_) => (),
        Err(_) => return Err(Error::ProjectEmpiricalCreate),
    };

    match db.commit().await {
        Ok(it) => it,
        Err(_) => return Err(Error::DatabaseTransaction),
    };

    let location = Uri::builder()
        .scheme(config.scheme.clone())
        .authority(format!(
            "{}:{}",
            config.authority.clone(),
            config.port.clone()
        ))
        .path_and_query(format!(
            "/api/projects/{}/frontiers/{}",
            &frontier.project, frontier.frontier
        ))
        .build()
        .unwrap()
        .to_string()
        .parse()
        .unwrap();
    trace!("::: {:?}", location);

    let mut header = HeaderMap::new();
    header.insert("Location", location);

    Ok((StatusCode::CREATED, header, Json(frontier)))
}

pub(crate) async fn add_factors(
    db: &DatabaseTransaction,
    frontier: Uuid,
    count_id: Uuid,
    tenant: Uuid,
) -> Result<(), DbErr> {
    for factor_type in FactorType::iter() {
        let factor = factors::ActiveModel {
            frontier: Set(frontier),
            count_id: Set(count_id),
            tenant: Set(tenant),
            factor: Set(factor_type),
            influence: Set(InfluenceType::Absent),
        };
        factor.insert(db).await?;
    }
    Ok(())
}

pub(crate) async fn add_empiricals(
    db: &DatabaseTransaction,
    frontier: Uuid,
    count_id: Uuid,
    tenant: Uuid,
    config: &Configuration,
) -> Result<(), DbErr> {
    let coordination = model::empiricals::ActiveModel {
        frontier: Set(frontier),
        count_id: Set(count_id),
        tenant: Set(tenant),
        empirical: Set(EmpiricalType::Coordination),
        value: Set(config.empiricals.coordination),
    };
    coordination.insert(db).await?;

    let deployment = model::empiricals::ActiveModel {
        frontier: Set(frontier),
        count_id: Set(count_id),
        tenant: Set(tenant),
        empirical: Set(EmpiricalType::Deployment),
        value: Set(config.empiricals.deployment),
    };
    deployment.insert(db).await?;

    let planning = model::empiricals::ActiveModel {
        frontier: Set(frontier),
        count_id: Set(count_id),
        tenant: Set(tenant),
        empirical: Set(EmpiricalType::Planning),
        value: Set(config.empiricals.planning),
    };
    planning.insert(db).await?;

    let productivity = model::empiricals::ActiveModel {
        frontier: Set(frontier),
        count_id: Set(count_id),
        tenant: Set(tenant),
        empirical: Set(EmpiricalType::Productivity),
        value: Set(config.empiricals.productivity),
    };
    productivity.insert(db).await?;

    let testing = model::empiricals::ActiveModel {
        frontier: Set(frontier),
        count_id: Set(count_id),
        tenant: Set(tenant),
        empirical: Set(EmpiricalType::Testing),
        value: Set(config.empiricals.testing),
    };
    testing.insert(db).await?;

    Ok(())
}

/// Update a existing Frontier.
#[utoipa::path(
    tag = "Frontiers",
    put,
    path = "/api/projects/{project}/frontiers/{frontier}",
    operation_id = "updateFrontier",
    responses(
        (status = OK, description = "Success.", body = frontiers::Model),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project or Frontier not founded.", body = ErrorResponse),
        (status = CONFLICT, description = "The name must be unique for the selected project.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(
        ("project" = Uuid, Path, description = "Project Unique ID."),
        ("frontier" = Uuid, Path, description = "Frontier Unique ID."),
    ),
    security(("fpa-security" = []))
)]
pub async fn update(
    Path((project, frontier)): Path<(Uuid, Uuid)>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
    Json(params): Json<FrontierParam>,
) -> Result<impl IntoResponse, Error> {
    debug!(
        "Update a existing Frontier (project: {} - frontier: {}).",
        project, frontier
    );

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;

    let mut conditions = Condition::all();
    conditions = conditions.add(frontiers::Column::Project.eq(project));
    conditions = conditions.add(frontiers::Column::Frontier.eq(frontier));

    let data = Frontiers::find().filter(conditions).one(&db).await?;
    let data = match data {
        Some(v) => v,
        None => return Err(Error::NotFound),
    };

    let mut data: ActiveModel = data.into();
    data.name = Set(params.name);
    data.description = Set(params.description);
    if let Some(value) = params.use_adjustment_factors {
        data.use_adjustment_factors = Set(value);
    }
    if let Some(value) = params.use_empirical_factors {
        data.use_empirical_factors = Set(value);
    }

    let data: Model = match data.update(&db).await {
        Ok(v) => v,
        Err(e) => {
            match e.sql_err() {
                Some(sea_orm::SqlErr::UniqueConstraintViolation(_)) => {
                    return Err(Error::FrontierNameDuplicated)
                }
                _ => return Err(Error::FrontierUpdate),
            };
        }
    };

    match db.commit().await {
        Ok(it) => it,
        Err(_) => return Err(Error::DatabaseTransaction),
    };

    Ok((StatusCode::OK, Json(data)))
}

/// Remove a existing Frontier.
#[utoipa::path(
    tag = "Frontiers",
    delete,
    path = "/api/projects/{project}/frontiers/{frontier}",
    operation_id = "deleteFrontier",
    responses(
        (status = NO_CONTENT, description = "Success."),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Only organization administrators may perform this action.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project or Frontier not founded.", body = ErrorResponse),
        (status = PRECONDITION_FAILED, description = "Frontier has related records.", body = ErrorResponse),
        (status = CONFLICT, description = "An unexpected number of rows were affected.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse),
    ),
    params(
        ("project" = Uuid, Path, description = "Project Unique ID."),
        ("frontier" = Uuid, Path, description = "Frontier Unique ID."),
    ),
    security(("fpa-security" = []))
)]
pub async fn remove(
    Path((project, frontier)): Path<(Uuid, Uuid)>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    debug!(
        "Remove a existing Frontier (project: {} - frontier: {}).",
        project, frontier
    );

    let ctx = context.unwrap();
    ctx.require_administrator()?;
    let db = state.connection(ctx.tenant()).await?;

    let mut conditions = Condition::all();
    conditions = conditions.add(frontiers::Column::Project.eq(project));
    conditions = conditions.add(frontiers::Column::Frontier.eq(frontier));

    let data = Frontiers::find().filter(conditions).one(&db).await?;
    let data = match data {
        Some(v) => v,
        None => return Err(Error::NotFound),
    };

    if model::frontier_counts::Entity::find()
        .filter(model::frontier_counts::Column::Frontier.eq(frontier))
        .filter(model::frontier_counts::Column::ClosedAt.is_not_null())
        .count(&db)
        .await?
        > 0
    {
        return Err(Error::FrontierConstraints);
    }
    match data.delete(&db).await {
        Ok(v) => {
            if v.rows_affected != 1 {
                return Err(Error::MultipleRowsAffected);
            }
        }
        Err(_) => return Err(Error::FrontierConstraints),
    };
    match db.commit().await {
        Ok(it) => it,
        Err(_) => return Err(Error::DatabaseTransaction),
    }

    trace!("::: Frontier {} removed.", frontier);
    Ok(StatusCode::NO_CONTENT)
}
