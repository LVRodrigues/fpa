use std::sync::Arc;

use crate::{
    ctx::Context,
    error::{Error, ErrorResponse},
    model::{
        page::{Page, PageParams},
        prelude::*,
        projects::{self, ActiveModel, Model},
        sea_orm_active_enums::CountType,
    },
    state::AppState,
};
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, Uri},
    response::IntoResponse,
    Json,
};
use log::{debug, trace};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseTransaction, EntityTrait, ModelTrait,
    PaginatorTrait, QueryFilter, QuerySelect, Set,
};
use serde_derive::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, ToSchema)]
pub struct ProjectListItem {
    #[serde(flatten)]
    project: Model,
    /// Whether the authenticated user may edit or delete this project.
    can_manage: bool,
}

fn can_manage(ctx: &Context, project: &Model) -> bool {
    project.tenant == *ctx.tenant() && (project.user == *ctx.id() || ctx.is_administrator())
}

async fn project_for_write(
    db: &DatabaseTransaction,
    ctx: &Context,
    project: Uuid,
) -> Result<Model, Error> {
    let data = Projects::find_by_id(project)
        .filter(projects::Column::Tenant.eq(*ctx.tenant()))
        .lock_exclusive()
        .one(db)
        .await?
        .ok_or(Error::NotFound)?;
    if !can_manage(ctx, &data) {
        return Err(Error::Forbidden);
    }
    Ok(data)
}

/// Search for a set of Projects.
#[utoipa::path(
    tag = "Projects",
    get,
    path = "/api/projects",
    operation_id = "listProjects",
    responses(
        (status = OK, description = "Success.", body = Page<ProjectListItem>),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(PageParams),
    security(("fpa-security" = []))
)]
pub async fn list(
    params: Query<PageParams>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    debug!("List all projects");

    let mut conditions = Condition::all();
    if let Some(name) = params.name() {
        conditions = conditions.add(projects::Column::Name.ilike(format!("%{name}%")));
    }

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    let paginator = Projects::find()
        .filter(conditions)
        .paginate(&db, params.size());

    let items = paginator.fetch_page(params.page() - 1).await?;
    let mut page: Page<ProjectListItem> = Page::new();
    page.pages = paginator.num_pages().await?;
    page.index = params.page();
    page.size = items.len() as u64;
    page.records = paginator.num_items().await?;
    page.items = items
        .into_iter()
        .map(|project| ProjectListItem {
            can_manage: can_manage(&ctx, &project),
            project,
        })
        .collect();

    Ok(Json(page))
}

/// Select a specific Project.
#[utoipa::path(
    tag = "Projects",
    get,
    path = "/api/projects/{project}",
    operation_id = "getProject",
    responses(
        (status = OK, description = "Success.", body = projects::Model),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project not founded.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(
        ("project" = Uuid, Path, description = "Project Unique ID.")
    ),
    security(("fpa-security" = []))
)]
pub async fn by_id(
    Path(project): Path<Uuid>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    debug!("Select a specific project (project: {:?})", project);

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;

    let data = match Projects::find_by_id(project).one(&db).await? {
        Some(v) => v,
        None => return Err(Error::NotFound),
    };

    Ok(Json(data))
}

/// Project's properties.
#[derive(Debug, Deserialize, ToSchema)]
pub struct ProjectParam {
    /// Project's name.
    pub name: String,
    /// Project's description.
    pub description: Option<String>,
    /// Default count type for new boundaries. Defaults to application on creation. Omission preserves the current value on update.
    pub count_type: Option<CountType>,
}

/// Create a new Project.
#[utoipa::path(
    tag = "Projects",
    post,
    path = "/api/projects",
    operation_id = "createProject",
    responses(
        (status = CREATED, description = "Success.", body = projects::Model, headers(("Location", description = "New project address."))),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = CONFLICT, description = "The project name must be unique.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    security(("fpa-security" = []))
)]
pub async fn create(
    context: Option<Context>,
    state: State<Arc<AppState>>,
    Json(params): Json<ProjectParam>,
) -> Result<impl IntoResponse, Error> {
    debug!("Create a new project");

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    let config = state.configuration();

    let project = projects::ActiveModel {
        project: Set(Uuid::now_v7()),
        tenant: Set(ctx.tenant().clone()),
        user: Set(ctx.id().clone()),
        time: Set(OffsetDateTime::now_utc()),
        name: Set(params.name.to_owned()),
        description: Set(params.description.to_owned()),
        count_type: Set(params.count_type.unwrap_or_default()),
    };
    let project: projects::Model = match project.insert(&db).await {
        Ok(v) => v,
        Err(e) => {
            match e.sql_err() {
                Some(sea_orm::SqlErr::UniqueConstraintViolation(_)) => {
                    return Err(Error::ProjectNameDuplicated)
                }
                _ => return Err(Error::ProjectCreate),
            };
        }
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
        .path_and_query(format!("/api/projects/{}", &project.project))
        .build()
        .unwrap()
        .to_string()
        .parse()
        .unwrap();
    trace!("::: {:?}", location);

    let mut header = HeaderMap::new();
    header.insert("Location", location);

    Ok((StatusCode::CREATED, header, Json(project)))
}

/// Update a existing Project.
#[utoipa::path(
    tag = "Projects",
    put,
    path = "/api/projects/{project}",
    operation_id = "updateProject",
    responses(
        (status = OK, description = "Success.", body = projects::Model),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Only the project owner or an organization administrator may edit this project.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project not founded.", body = ErrorResponse),
        (status = CONFLICT, description = "The project name must be unique.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(
        ("project" = Uuid, Path, description = "Project Unique ID.")
    ),
    security(("fpa-security" = []))
)]
pub async fn update(
    Path(project): Path<Uuid>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
    Json(params): Json<ProjectParam>,
) -> Result<impl IntoResponse, Error> {
    debug!("Update a existing project (project: {:?})", project);

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;

    let data = project_for_write(&db, &ctx, project).await?;
    let count_type = params.count_type.unwrap_or(data.count_type);
    let mut data: ActiveModel = data.into();
    data.count_type = Set(count_type);
    data.name = Set(params.name);
    data.description = Set(params.description);

    let data: Model = match data.update(&db).await {
        Ok(v) => v,
        Err(e) => {
            match e.sql_err() {
                Some(sea_orm::SqlErr::UniqueConstraintViolation(_)) => {
                    return Err(Error::ProjectNameDuplicated)
                }
                _ => return Err(Error::ProjectUpdate),
            };
        }
    };

    match db.commit().await {
        Ok(it) => it,
        Err(_) => return Err(Error::DatabaseTransaction),
    };

    Ok((StatusCode::OK, Json(data)))
}

/// Remove a existing Project.
#[utoipa::path(
    tag = "Projects",
    delete,
    path = "/api/projects/{project}",
    operation_id = "deleteProject",
    responses(
        (status = NO_CONTENT, description = "Success."),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Only the project owner or an organization administrator may delete this project.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project not founded.", body = ErrorResponse),
        (status = PRECONDITION_FAILED, description = "Project has related records.", body = ErrorResponse),
        (status = CONFLICT, description = "An unexpected number of rows were affected.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse),
    ),
    params(
        ("project" = Uuid, Path, description = "Project Unique ID.")
    ),
    security(("fpa-security" = []))
)]
pub async fn remove(
    Path(project): Path<Uuid>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    debug!("Remove a existing project (project: {:?})", project);

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;

    let data = project_for_write(&db, &ctx, project).await?;

    match data.delete(&db).await {
        Ok(v) => {
            if v.rows_affected != 1 {
                return Err(Error::MultipleRowsAffected);
            }
        }
        Err(_) => return Err(Error::ProjectConstraints),
    };
    match db.commit().await {
        Ok(it) => it,
        Err(_) => return Err(Error::DatabaseTransaction),
    };

    trace!("::: Project {} removed.", project);
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_management_requires_ownership_or_administration_in_the_same_tenant() {
        let project = Model {
            project: Uuid::now_v7(),
            tenant: Uuid::now_v7(),
            user: Uuid::now_v7(),
            name: "Example".into(),
            count_type: CountType::Application,
            description: None,
            time: OffsetDateTime::now_utc(),
        };
        let other_user = Uuid::now_v7();
        let other_tenant = Uuid::now_v7();
        let allowed = |user, tenant, admin| {
            let ctx = Context::new(user, tenant, String::new(), String::new(), admin);
            can_manage(&ctx, &project)
        };
        assert!(allowed(project.user, project.tenant, false));
        assert!(allowed(other_user, project.tenant, true));
        assert!(!allowed(other_user, project.tenant, false));
        assert!(!allowed(other_user, other_tenant, true));
        assert!(!allowed(project.user, other_tenant, false));
    }
}
