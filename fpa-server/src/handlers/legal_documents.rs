use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
    Json,
};
use sea_orm::{ConnectionTrait, DbBackend, Statement, Value};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{ctx::Context, error::Error, state::AppState};

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    En,
    Pt,
}

#[derive(Deserialize)]
pub struct Language {
    locale: Locale,
}

impl Language {
    pub fn locale(&self) -> &'static str {
        match self.locale {
            Locale::En => "en",
            Locale::Pt => "pt",
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Accept,
    Acknowledge,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    text_id: Uuid,
    action: Action,
}

pub fn statement(ctx: &Context, sql: &str, extra: impl IntoIterator<Item = Value>) -> Statement {
    let identity = [
        (*ctx.tenant()).into(),
        (*ctx.id()).into(),
        ctx.issuer().into(),
    ];
    Statement::from_sql_and_values(DbBackend::Postgres, sql, identity.into_iter().chain(extra))
}

// Both the navigation check and protected requests use the same version rules.
// Acknowledging either translation covers the version, regardless of the UI language.
pub const REQUIRED_DECISIONS: &str = r#"
    service_terms_pending($1, $2, $3) AS acceptance_required,
    NOT EXISTS (
        SELECT 1 FROM current_privacy_policy p
        JOIN privacy_policy_acknowledgments a USING (version)
        WHERE a.tenant = $1 AND a."user" = $2 AND a.issuer = $3
    ) AS privacy_acknowledgment_required
"#;

pub async fn require(
    ctx: Context,
    State(state): State<Arc<AppState>>,
    request: Request,
    next: Next,
) -> Result<Response, Error> {
    let db = state.connection(ctx.tenant()).await?;
    let row = db
        .query_one_raw(statement(&ctx, &format!("SELECT {REQUIRED_DECISIONS}"), []))
        .await?
        .ok_or(Error::DatabaseTransaction)?;
    db.commit().await?;
    if row.try_get::<bool>("", "acceptance_required")? {
        return Err(Error::TermsAcceptanceRequired);
    }
    if row.try_get::<bool>("", "privacy_acknowledgment_required")? {
        return Err(Error::PrivacyAcknowledgmentRequired);
    }
    Ok(next.run(request).await)
}

/// Accept the terms of service or acknowledge the privacy notice using the displayed text ID.
#[utoipa::path(
    tag = "Legal documents", post, path = "/api/me/legal-events", request_body = Decision,
    responses(
        (status = NO_CONTENT, description = "Decision recorded or already present."),
        (status = CONFLICT, description = "The displayed text is no longer current.", body = crate::error::ErrorResponse)
    ),
    security(("fpa-security" = []))
)]
pub async fn record(
    ctx: Context,
    State(state): State<Arc<AppState>>,
    Json(decision): Json<Decision>,
) -> Result<StatusCode, Error> {
    let (lock, sql, conflict) = match decision.action {
        Action::Accept => (
            Statement::from_sql_and_values(
                DbBackend::Postgres,
                "SELECT pg_advisory_xact_lock_shared(hashtextextended('service_terms:' || $1::uuid, 0))",
                [(*ctx.tenant()).into()],
            ),
            r#"WITH current_version AS (
                SELECT version FROM service_terms_versions
                WHERE tenant = $1 AND effective_at <= statement_timestamp()
                ORDER BY effective_at DESC LIMIT 1
            ), selected AS (
                SELECT t.version, t.text_id FROM service_terms_texts t JOIN current_version USING (version)
                WHERE t.tenant = $1 AND t.text_id = $4
            ), inserted AS (
                INSERT INTO service_terms_acceptances (tenant, "user", issuer, version, text_id)
                SELECT $1, $2, $3, version, text_id FROM selected
                ON CONFLICT (tenant, "user", issuer, version) DO NOTHING
            )
            SELECT EXISTS (SELECT 1 FROM selected) AS valid"#,
            Error::TermsChanged,
        ),
        Action::Acknowledge => (
            Statement::from_string(
                DbBackend::Postgres,
                "SELECT pg_advisory_xact_lock_shared(hashtextextended('privacy_policy', 0))",
            ),
            r#"WITH selected AS (
                SELECT version, text_id FROM current_privacy_policy WHERE text_id = $4
            ), inserted AS (
                INSERT INTO privacy_policy_acknowledgments (tenant, "user", issuer, version, text_id)
                SELECT $1, $2, $3, version, text_id FROM selected
                ON CONFLICT (tenant, "user", issuer, version) DO NOTHING
            )
            SELECT EXISTS (SELECT 1 FROM selected) AS valid"#,
            Error::PrivacyPolicyChanged,
        ),
    };
    let db = state.connection(ctx.tenant()).await?;
    db.execute_raw(lock).await?;
    let result = db
        .query_one_raw(statement(&ctx, sql, [decision.text_id.into()]))
        .await?
        .ok_or(Error::DatabaseTransaction)?;
    if !result.try_get::<bool>("", "valid")? {
        return Err(conflict);
    }
    db.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
