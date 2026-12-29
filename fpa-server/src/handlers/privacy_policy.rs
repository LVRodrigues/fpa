use std::sync::Arc;

use axum::{
    extract::{Query, State},
    http::header,
    response::IntoResponse,
    Json,
};
use sea_orm::{DatabaseTransaction, DbBackend, FromQueryResult, Statement};
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::legal_documents::{statement, Language};
use crate::{ctx::Context, error::Error, state::AppState};

#[derive(Serialize, ToSchema, FromQueryResult)]
pub struct PrivacyPolicy {
    text_id: Uuid,
    version: String,
    locale: String,
    body: String,
    sha256: String,
    #[serde(with = "time::serde::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    effective_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    #[schema(value_type = Option<String>, format = DateTime)]
    acknowledged_at: Option<OffsetDateTime>,
}

#[derive(Serialize, ToSchema, FromQueryResult)]
pub struct Acknowledgment {
    text_id: Uuid,
    version: String,
    locale: String,
    body: String,
    sha256: String,
    issuer: String,
    #[serde(with = "time::serde::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    acknowledged_at: OffsetDateTime,
}

/// Read the public notice without creating an account or a record of acknowledgment.
#[utoipa::path(
    tag = "Privacy policy", get, path = "/api/privacy-policy", operation_id = "getPublicPrivacyPolicy",
    params(("locale" = super::legal_documents::Locale, Query, description = "Language of the notice")),
    responses((status = OK, description = "Current privacy notice.", body = PrivacyPolicy))
)]
pub async fn public(
    State(state): State<Arc<AppState>>,
    Query(language): Query<Language>,
) -> Result<impl IntoResponse, Error> {
    let policy = PrivacyPolicy::find_by_statement(Statement::from_sql_and_values(
        DbBackend::Postgres,
        "SELECT p.*, NULL::timestamptz AS acknowledged_at
         FROM legal.current_privacy_policy p WHERE p.locale = $1",
        [language.locale().into()],
    ))
    .one(state.public_connection())
    .await?
    .ok_or(Error::NotFound)?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(policy)))
}

/// Read the current notice and the signed-in user's acknowledgment date for this version.
#[utoipa::path(
    tag = "Privacy policy", get, path = "/api/me/privacy-policy", operation_id = "getUserPrivacyPolicy",
    params(("locale" = super::legal_documents::Locale, Query, description = "Language of the notice")),
    responses((status = OK, description = "Current privacy notice and acknowledgment status.", body = PrivacyPolicy)),
    security(("fpa-security" = []))
)]
pub async fn current(
    ctx: Context,
    State(state): State<Arc<AppState>>,
    Query(language): Query<Language>,
) -> Result<impl IntoResponse, Error> {
    let db = state.connection(ctx.tenant()).await?;
    let policy = PrivacyPolicy::find_by_statement(statement(
        &ctx,
        "SELECT p.*, a.acknowledged_at
         FROM legal.current_privacy_policy p
         LEFT JOIN privacy_policy_acknowledgments a
           ON a.version = p.version AND a.tenant = $1 AND a.\"user\" = $2 AND a.issuer = $3
         WHERE p.locale = $4",
        [language.locale().into()],
    ))
    .one(&db)
    .await?
    .ok_or(Error::NotFound)?;
    db.commit().await?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(policy)))
}

pub async fn history(
    db: &DatabaseTransaction,
    ctx: &Context,
) -> Result<Vec<Acknowledgment>, Error> {
    Ok(Acknowledgment::find_by_statement(statement(
        ctx,
        "SELECT a.text_id, a.version, t.locale, t.body, t.sha256, a.issuer, a.acknowledged_at
         FROM privacy_policy_acknowledgments a JOIN legal.privacy_policy_texts t USING (version, text_id)
         WHERE a.tenant = $1 AND a.\"user\" = $2 AND a.issuer = $3
         ORDER BY a.acknowledged_at DESC",
        [],
    ))
    .all(db)
    .await?)
}
