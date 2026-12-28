use std::sync::Arc;

use axum::{
    extract::{Query, Request, State},
    http::header,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use sea_orm::{ConnectionTrait, DatabaseTransaction, FromQueryResult};
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::legal_documents::{statement, Language};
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

pub async fn require(
    ctx: Context,
    State(state): State<Arc<AppState>>,
    request: Request,
    next: Next,
) -> Result<Response, Error> {
    let db = state.connection(ctx.tenant()).await?;
    let row = db
        .query_one_raw(statement(
            &ctx,
            "SELECT service_terms_pending($1, $2, $3) AS pending",
            [],
        ))
        .await?
        .ok_or(Error::DatabaseTransaction)?;
    db.commit().await?;
    if row.try_get::<bool>("", "pending")? {
        return Err(Error::TermsAcceptanceRequired);
    }
    Ok(next.run(request).await)
}

/// Get the current service terms in the requested language.
#[utoipa::path(
    tag = "Service terms", get, path = "/api/me/legal-documents",
    params(("locale" = super::legal_documents::Locale, Query, description = "Language of the displayed text")),
    responses((status = OK, description = "Current terms and acceptance status.", body = ServiceTerms)),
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
        "
        SELECT t.text_id, t.version, t.locale, t.body, t.sha256, v.effective_at,
               service_terms_pending($1, $2, $3) AS acceptance_required
        FROM service_terms_versions v JOIN service_terms_texts t USING (tenant, version)
        WHERE v.tenant = $1 AND t.locale = $4 AND v.effective_at <= statement_timestamp()
        ORDER BY v.effective_at DESC LIMIT 1",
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
        SELECT a.text_id, a.version, t.locale, t.body, t.sha256, a.issuer, a.accepted_at
        FROM service_terms_acceptances a JOIN service_terms_texts t USING (tenant, version, text_id)
        WHERE a.tenant = $1 AND a.\"user\" = $2 AND a.issuer = $3
        ORDER BY a.accepted_at DESC",
        [],
    ))
    .all(db)
    .await?)
}
