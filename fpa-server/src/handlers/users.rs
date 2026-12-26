use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, Method, StatusCode},
    response::IntoResponse,
    Json,
};
use reqwest::{RequestBuilder, Response};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    ctx::Context,
    error::{Error, ErrorResponse},
    keycloak::AccountService,
    model::page::{Page, PageParams},
    state::AppState,
};

#[derive(Deserialize, Serialize, ToSchema)]
pub struct Member {
    id: Uuid,
    username: String,
    name: String,
    email: Option<String>,
    groups: Vec<String>,
    #[serde(rename = "self")]
    is_self: bool,
    administrator: bool,
}

#[derive(Deserialize)]
struct Directory {
    records: u64,
    items: Vec<Member>,
}

#[derive(Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    Users,
    Administrators,
}

#[derive(Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct GroupChange {
    group: Group,
}

async fn send(request: RequestBuilder) -> Result<Response, Error> {
    let response = request
        .send()
        .await
        .map_err(|_| Error::DirectoryUnavailable)?;
    match response.status() {
        StatusCode::OK => Ok(response),
        StatusCode::UNAUTHORIZED => Err(Error::Unauthorized),
        StatusCode::FORBIDDEN => Err(Error::Forbidden),
        StatusCode::NOT_FOUND => Err(Error::NotFound),
        StatusCode::CONFLICT => Err(Error::GroupConflict),
        _ => Err(Error::DirectoryUnavailable),
    }
}

/// Search organization members by name, username or email.
#[utoipa::path(
    tag = "Users", get, path = "/api/users", operation_id = "listUsers",
    params(PageParams),
    responses(
        (status = OK, description = "Members and their Keycloak groups.", body = Page<Member>),
        (status = UNAUTHORIZED, description = "Authentication required.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Administrator required.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Directory unavailable.", body = ErrorResponse)
    ),
    security(("fpa-security" = []))
)]
pub async fn list(
    ctx: Context,
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(params): Query<PageParams>,
) -> Result<impl IntoResponse, Error> {
    ctx.require_administrator()?;
    let size = params.size();
    let first = (params.page() - 1) * size;
    let account = AccountService::new(&state, &ctx, &headers)?;
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("first", &first.to_string())
        .append_pair("size", &size.to_string())
        .append_pair("search", &params.name().unwrap_or_default())
        .finish();
    let request = account.request(Method::GET, &format!("fpa/users?{query}"));
    let directory = send(request)
        .await?
        .json::<Directory>()
        .await
        .map_err(|_| Error::DirectoryUnavailable)?;
    let page = Page {
        pages: directory.records.div_ceil(size),
        index: params.page(),
        size: directory.items.len() as u64,
        records: directory.records,
        items: directory.items,
    };
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(page)))
}

/// Move another member between the users and administrators groups.
#[utoipa::path(
    tag = "Users", put, path = "/api/users/{user}/group", operation_id = "changeUserGroup",
    params(("user" = Uuid, Path, description = "Member ID.")),
    request_body = GroupChange,
    responses(
        (status = OK, description = "Updated member.", body = Member),
        (status = UNAUTHORIZED, description = "Authentication required.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Administrator required. Self changes are forbidden.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Unknown member.", body = ErrorResponse),
        (status = CONFLICT, description = "Conflicting group or role assignments.", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Invalid group."),
        (status = SERVICE_UNAVAILABLE, description = "Directory unavailable.", body = ErrorResponse)
    ),
    security(("fpa-security" = []))
)]
pub async fn change_group(
    ctx: Context,
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(user): Path<Uuid>,
    Json(input): Json<GroupChange>,
) -> Result<impl IntoResponse, Error> {
    ctx.require_administrator()?;
    if user == *ctx.id() {
        return Err(Error::Forbidden);
    }
    let account = AccountService::new(&state, &ctx, &headers)?;
    let request = account
        .request(Method::PUT, &format!("fpa/users/{user}/group"))
        .json(&input);
    let member = send(request)
        .await?
        .json::<Member>()
        .await
        .map_err(|_| Error::DirectoryUnavailable)?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(member)))
}
