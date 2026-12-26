use std::sync::Arc;

use axum::{
    extract::State,
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    ctx::Context,
    error::{Error, ErrorResponse},
    model::{deletion_requests, projects, tenants, users},
    state::AppState,
};

#[derive(Serialize, ToSchema)]
pub struct PersonalData {
    pub user: Uuid,
    pub tenant: Uuid,
    pub organization: String,
    pub name: String,
    pub email: String,
    #[schema(value_type = String, format = DateTime)]
    #[serde(with = "time::serde::rfc3339")]
    pub registered_at: OffsetDateTime,
    pub projects: Vec<ProjectReference>,
    pub deletion_request: Option<deletion_requests::Model>,
}

#[derive(Serialize, ToSchema)]
pub struct ProjectReference {
    pub project: Uuid,
    pub name: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Correction {
    #[schema(min_length = 1, max_length = 255)]
    pub name: String,
    #[schema(format = Email, max_length = 255)]
    pub email: String,
}

impl Correction {
    fn validate(self) -> Result<Self, Error> {
        let name = self.name.trim();
        let email = self.email.trim();
        if name.is_empty()
            || name.chars().count() > 255
            || name.chars().any(char::is_control)
            || !valid_email(email)
        {
            return Err(Error::PersonalDataInvalid);
        }
        Ok(Self {
            name: name.to_owned(),
            email: email.to_owned(),
        })
    }
}

fn valid_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    email.len() <= 254
        && local.len() <= 64
        && !local.is_empty()
        && !local.starts_with('.')
        && !local.ends_with('.')
        && !local.contains("..")
        && local
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".!#$%&'*+/=?^_`{|}~-".contains(&b))
        && domain.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

async fn pending_request(
    db: &DatabaseTransaction,
    ctx: &Context,
) -> Result<Option<deletion_requests::Model>, Error> {
    Ok(deletion_requests::Entity::find_by_id(*ctx.id())
        .filter(deletion_requests::Column::Tenant.eq(*ctx.tenant()))
        .one(db)
        .await?)
}

async fn read(state: &AppState, ctx: &Context) -> Result<PersonalData, Error> {
    let db = state.connection(ctx.tenant()).await?;
    let profile = users::Entity::find_by_id(*ctx.id())
        .filter(users::Column::Tenant.eq(*ctx.tenant()))
        .one(&db)
        .await?
        .ok_or(Error::NotFound)?;
    let organization = tenants::Entity::find_by_id(*ctx.tenant())
        .one(&db)
        .await?
        .ok_or(Error::NotFound)?;
    let projects = projects::Entity::find()
        .filter(projects::Column::Tenant.eq(*ctx.tenant()))
        .filter(projects::Column::User.eq(*ctx.id()))
        .select_only()
        .column(projects::Column::Project)
        .column(projects::Column::Name)
        .order_by_asc(projects::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(&db)
        .await?
        .into_iter()
        .map(|(project, name)| ProjectReference { project, name })
        .collect();
    Ok(PersonalData {
        user: profile.user,
        tenant: profile.tenant,
        organization: organization.name,
        name: profile.name,
        email: profile.email,
        registered_at: profile.time,
        projects,
        deletion_request: pending_request(&db, ctx).await?,
    })
}

/// Read the authenticated user's FPA profile, project links and pending deletion request.
#[utoipa::path(
    tag = "Personal data", get, path = "/api/me", operation_id = "getPersonalData",
    responses(
        (status = OK, description = "Personal data.", body = PersonalData),
        (status = UNAUTHORIZED, description = "Authentication required.", body = ErrorResponse)
    ),
    security(("fpa-security" = []))
)]
pub async fn get(
    ctx: Context,
    State(state): State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(read(&state, &ctx).await?),
    ))
}

/// Download the authenticated user's FPA data as JSON.
#[utoipa::path(
    tag = "Personal data", get, path = "/api/me/export", operation_id = "exportPersonalData",
    responses(
        (status = OK, description = "JSON download.", body = PersonalData),
        (status = UNAUTHORIZED, description = "Authentication required.", body = ErrorResponse)
    ),
    security(("fpa-security" = []))
)]
pub async fn export(
    ctx: Context,
    State(state): State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    Ok((
        [
            (header::CACHE_CONTROL, "no-store"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"fpa-personal-data.json\"",
            ),
        ],
        Json(read(&state, &ctx).await?),
    ))
}

/// Correct the FPA profile. Credentials and the Keycloak profile are managed separately.
#[utoipa::path(
    tag = "Personal data", put, path = "/api/me", operation_id = "correctPersonalData",
    request_body = Correction,
    responses(
        (status = OK, description = "Corrected FPA profile.", body = users::Model),
        (status = UNAUTHORIZED, description = "Authentication required.", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Invalid profile.", body = ErrorResponse)
    ),
    security(("fpa-security" = []))
)]
pub async fn update(
    ctx: Context,
    State(state): State<Arc<AppState>>,
    Json(input): Json<Correction>,
) -> Result<impl IntoResponse, Error> {
    let input = input.validate()?;
    let db = state.connection(ctx.tenant()).await?;
    let current = users::Entity::find_by_id(*ctx.id())
        .filter(users::Column::Tenant.eq(*ctx.tenant()))
        .lock_exclusive()
        .one(&db)
        .await?
        .ok_or(Error::NotFound)?;
    let mut profile: users::ActiveModel = current.into();
    profile.name = Set(input.name);
    profile.email = Set(input.email);
    let saved = profile.update(&db).await?;
    db.commit().await?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(saved)))
}

/// Register a deletion request for review. Retries return the existing receipt.
#[utoipa::path(
    tag = "Personal data", post, path = "/api/me/deletion-request", operation_id = "requestPersonalDataDeletion",
    responses(
        (status = ACCEPTED, description = "Pending request receipt.", body = deletion_requests::Model),
        (status = UNAUTHORIZED, description = "Authentication required.", body = ErrorResponse)
    ),
    security(("fpa-security" = []))
)]
pub async fn request_deletion(
    ctx: Context,
    State(state): State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    let db = state.connection(ctx.tenant()).await?;
    deletion_requests::Entity::insert(deletion_requests::ActiveModel {
        user: Set(*ctx.id()),
        tenant: Set(*ctx.tenant()),
        request_id: Set(Uuid::now_v7()),
        ..Default::default()
    })
    .on_conflict_do_nothing()
    .exec_without_returning(&db)
    .await?;
    let receipt = pending_request(&db, &ctx).await?.ok_or(Error::NotFound)?;
    db.commit().await?;
    Ok((
        StatusCode::ACCEPTED,
        [(header::CACHE_CONTROL, "no-store")],
        Json(receipt),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn corrections_only_accept_valid_contact_fields() {
        let correction = |name: &str, email: &str| {
            Correction {
                name: name.into(),
                email: email.into(),
            }
            .validate()
        };
        let valid = correction("  José da Silva  ", " user+fpa@example.org ").unwrap();
        assert_eq!(valid.name, "José da Silva");
        assert_eq!(valid.email, "user+fpa@example.org");
        for name in [" ", "A\nB", &"a".repeat(256)] {
            assert!(correction(name, "user@example.org").is_err());
        }
        for email in [
            "",
            "name",
            "@example.org",
            "user@other@org",
            "user@.org",
            "a b@example.org",
        ] {
            assert!(correction("Example", email).is_err());
        }
        assert!(serde_json::from_value::<Correction>(json!({
            "name": "Example", "email": "user@example.org", "user": Uuid::now_v7()
        }))
        .is_err());
    }
}
