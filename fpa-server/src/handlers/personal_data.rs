use std::sync::Arc;

use axum::{
    extract::{rejection::JsonRejection, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use sea_orm::{
    ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    ctx::Context,
    error::{Error, ErrorResponse},
    handlers::{privacy_policy, service_terms},
    keycloak::{Account, AccountService},
    model::{deletion_requests, projects, tenants, users},
    state::AppState,
};

#[derive(Serialize, ToSchema)]
pub struct PersonalData {
    pub user: Uuid,
    pub tenant: Uuid,
    pub organization: String,
    #[serde(flatten)]
    pub contact: ContactDetails,
    #[schema(value_type = String, format = DateTime)]
    #[serde(with = "time::serde::rfc3339")]
    pub registered_at: OffsetDateTime,
    pub projects: Vec<ProjectReference>,
    pub privacy_policy_acknowledgments: Vec<privacy_policy::Acknowledgment>,
    pub service_terms_acceptances: Vec<service_terms::Acceptance>,
    pub deletion_request: Option<deletion_requests::Model>,
}

#[derive(Serialize, ToSchema)]
pub struct ProjectReference {
    pub project: Uuid,
    pub name: String,
}

#[derive(Serialize, ToSchema)]
pub struct ContactDetails {
    pub name: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub email_verified: bool,
}

impl From<Account> for ContactDetails {
    fn from(account: Account) -> Self {
        Self {
            name: format!("{} {}", account.first_name, account.last_name)
                .trim()
                .to_owned(),
            first_name: account.first_name,
            last_name: account.last_name,
            email: account.email,
            email_verified: account.email_verified,
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Correction {
    #[schema(min_length = 1, max_length = 255)]
    pub first_name: String,
    #[schema(min_length = 1, max_length = 255)]
    pub last_name: String,
    #[schema(format = Email, max_length = 254)]
    pub email: String,
}

impl Correction {
    fn validate(self) -> Result<Self, Error> {
        let first_name = self.first_name.trim();
        let last_name = self.last_name.trim();
        let email = self.email.trim();
        if [first_name, last_name].iter().any(|name| {
            name.is_empty() || name.chars().count() > 255 || name.chars().any(char::is_control)
        }) || !valid_email(email)
        {
            return Err(Error::PersonalDataInvalid);
        }
        Ok(Self {
            first_name: first_name.to_owned(),
            last_name: last_name.to_owned(),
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

async fn read(state: &AppState, ctx: &Context, headers: &HeaderMap) -> Result<PersonalData, Error> {
    let contact = AccountService::new(state, ctx, headers)?
        .read()
        .await?
        .into();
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
        contact,
        registered_at: profile.time,
        projects,
        privacy_policy_acknowledgments: privacy_policy::history(&db, ctx).await?,
        service_terms_acceptances: service_terms::history(&db, ctx).await?,
        deletion_request: pending_request(&db, ctx).await?,
    })
}

/// Read the user's profile, FPA project links and pending deletion request.
#[utoipa::path(
    tag = "Personal data", get, path = "/api/me", operation_id = "getPersonalData",
    responses(
        (status = OK, description = "Personal data.", body = PersonalData),
        (status = UNAUTHORIZED, description = "Authentication required.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Profile access denied.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Profile service unavailable.", body = ErrorResponse)
    ),
    security(("fpa-security" = []))
)]
pub async fn get(
    ctx: Context,
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, Error> {
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(read(&state, &ctx, &headers).await?),
    ))
}

/// Download the authenticated user's FPA data as JSON.
#[utoipa::path(
    tag = "Personal data", get, path = "/api/me/export", operation_id = "exportPersonalData",
    responses(
        (status = OK, description = "JSON download.", body = PersonalData),
        (status = UNAUTHORIZED, description = "Authentication required.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Profile access denied.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Profile service unavailable.", body = ErrorResponse)
    ),
    security(("fpa-security" = []))
)]
pub async fn export(
    ctx: Context,
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, Error> {
    Ok((
        [
            (header::CACHE_CONTROL, "no-store"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"fpa-personal-data.json\"",
            ),
        ],
        Json(read(&state, &ctx, &headers).await?),
    ))
}

/// Update the authenticated user's contact details.
#[utoipa::path(
    tag = "Personal data", put, path = "/api/me", operation_id = "correctPersonalData",
    request_body = Correction,
    responses(
        (status = OK, description = "Current profile.", body = ContactDetails),
        (status = UNAUTHORIZED, description = "Authentication required.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Profile access denied.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Profile service unavailable.", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Invalid profile.", body = ErrorResponse)
    ),
    security(("fpa-security" = []))
)]
pub async fn update(
    ctx: Context,
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(input): Json<Correction>,
) -> Result<impl IntoResponse, Error> {
    let input = input.validate()?;
    let account = AccountService::new(&state, &ctx, &headers)?
        .update(&input.first_name, &input.last_name, &input.email)
        .await?;
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(ContactDetails::from(account)),
    ))
}

#[derive(Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PasswordChange {
    #[schema(format = Password, min_length = 1, write_only)]
    current_password: String,
    #[schema(format = Password, min_length = 1, write_only)]
    new_password: String,
}

/// Change the password of the authenticated account.
#[utoipa::path(
    tag = "Personal data", put, path = "/api/me/password", operation_id = "changePassword",
    request_body = PasswordChange,
    responses(
        (status = NO_CONTENT, description = "Password changed."),
        (status = BAD_REQUEST, description = "Incorrect current password.", body = ErrorResponse),
        (status = UNAUTHORIZED, description = "Authentication required.", body = ErrorResponse),
        (status = FORBIDDEN, description = "Password change unavailable for this account.", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Invalid input or rejected new password.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "Password service unavailable.", body = ErrorResponse)
    ),
    security(("fpa-security" = []))
)]
pub async fn change_password(
    ctx: Context,
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    input: Result<Json<PasswordChange>, JsonRejection>,
) -> Result<impl IntoResponse, Error> {
    // Never echo a deserialization error containing a submitted value.
    let Json(input) = input.map_err(|_| Error::PasswordInvalid)?;
    if input.current_password.is_empty()
        || input.new_password.trim().is_empty()
        || input.current_password == input.new_password
    {
        return Err(Error::PasswordInvalid);
    }
    AccountService::new(&state, &ctx, &headers)?
        .change_password(&input)
        .await?;
    Ok((
        StatusCode::NO_CONTENT,
        [(header::CACHE_CONTROL, "no-store")],
    ))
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
                first_name: name.into(),
                last_name: "Silva".into(),
                email: email.into(),
            }
            .validate()
        };
        let valid = correction("  José da  ", " user+fpa@example.org ").unwrap();
        assert_eq!(valid.first_name, "José da");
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
            "first_name": "Example", "last_name": "User", "email": "user@example.org", "user": Uuid::now_v7()
        }))
        .is_err());
    }
}
