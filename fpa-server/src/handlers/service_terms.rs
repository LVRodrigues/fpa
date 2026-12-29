use std::sync::Arc;

use axum::{
    extract::{Query, State},
    http::header,
    response::IntoResponse,
    Json,
};
use sea_orm::{DatabaseTransaction, FromQueryResult};
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::legal_documents::{statement, Language, REQUIRED_DECISIONS};
use crate::{ctx::Context, error::Error, state::AppState};

#[derive(Serialize, ToSchema, FromQueryResult)]
pub struct ServiceTerms {
    text_id: Uuid,
    version: String,
    locale: String,
    body: String,
    sha256: String,
    #[serde(with = "time::serde::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    effective_at: OffsetDateTime,
    acceptance_required: bool,
    privacy_acknowledgment_required: bool,
}

#[derive(Serialize, ToSchema, FromQueryResult)]
pub struct Acceptance {
    text_id: Uuid,
    version: String,
    locale: String,
    body: String,
    sha256: String,
    issuer: String,
    #[serde(with = "time::serde::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    accepted_at: OffsetDateTime,
}

/// Get Code Solver's current terms and this user's pending decisions.
#[utoipa::path(
    tag = "Service terms", get, path = "/api/me/legal-documents",
    params(("locale" = super::legal_documents::Locale, Query, description = "Language of the displayed text")),
    responses((status = OK, description = "Current terms and pending decisions for the terms and privacy notice.", body = ServiceTerms)),
    security(("fpa-security" = []))
)]
pub async fn current(
    ctx: Context,
    State(state): State<Arc<AppState>>,
    Query(language): Query<Language>,
) -> Result<impl IntoResponse, Error> {
    let locale = language.locale();
    let db = state.connection(ctx.tenant()).await?;
    let document = ServiceTerms::find_by_statement(statement(
        &ctx,
        &format!(
            "SELECT t.*,
                    {REQUIRED_DECISIONS}
             FROM legal.current_service_terms t WHERE t.locale = $4"
        ),
        [locale.into()],
    ))
    .one(&db)
    .await?
    .ok_or(Error::NotFound)?;
    db.commit().await?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(document)))
}

pub async fn history(db: &DatabaseTransaction, ctx: &Context) -> Result<Vec<Acceptance>, Error> {
    Ok(Acceptance::find_by_statement(statement(
        ctx,
        "
        SELECT coalesce(a.original_text_id, a.text_id) AS text_id,
               a.version, t.locale, t.body, t.sha256, a.issuer, a.accepted_at
        FROM service_terms_acceptances a JOIN legal.service_terms_texts t USING (version, text_id)
        WHERE a.tenant = $1 AND a.\"user\" = $2 AND a.issuer = $3
        ORDER BY a.accepted_at DESC",
        [],
    ))
    .all(db)
    .await?)
}
