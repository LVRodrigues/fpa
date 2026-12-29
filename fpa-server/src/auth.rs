use std::sync::Arc;

use crate::{
    ctx::Context,
    error::Error,
    jwks,
    keycloak::AccountService,
    model::{prelude::Users, users},
    state::AppState,
};

use axum::{
    body::Body,
    extract::State,
    http::{header, Request},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, decode_header, DecodingKey, Validation};
use log::{debug, info};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, Set, TryInsertResult};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

const BEARER: &str = "Bearer ";
const AUDIENCE: &str = "account";

/**
 * Claims is used to extract information from the Token.
 */
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    tenant: Uuid,
    iss: String,
    #[serde(default)]
    realm_access: RealmAccess,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct RealmAccess {
    #[serde(default)]
    roles: Vec<String>,
}

impl Claims {
    fn to_context(&self) -> Context {
        Context::new(
            self.sub,
            self.tenant,
            self.iss.clone(),
            self.realm_access
                .roles
                .iter()
                .any(|role| role == "administrator"),
        )
    }
}

pub async fn require(
    State(state): State<Arc<AppState>>,
    mut request: Request<Body>,
    next: Next,
) -> Result<Response, Error> {
    debug!("Validating the user token.");

    if !jwks::is_prepared() {
        return Err(Error::JWKSNotFound);
    }

    let token = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|header| header.to_str().ok())
        .and_then(|value| {
            if value.starts_with(BEARER) {
                Some(value[BEARER.len()..].to_owned())
            } else {
                None
            }
        });
    let token = match token {
        Some(v) => v,
        None => return Err(Error::Unauthorized),
    };

    let header = decode_header(&token)?;

    let kid = header.kid.ok_or(Error::TokenInvalid)?;
    let unverified_issuer = token
        .split('.')
        .nth(1)
        .and_then(|payload| {
            use base64::Engine;
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(payload)
                .ok()
        })
        .and_then(|payload| serde_json::from_slice::<serde_json::Value>(&payload).ok())
        .and_then(|claims| claims.get("iss")?.as_str().map(str::to_owned))
        .ok_or(Error::TokenInvalid)?;
    if !jwks::issuers(state.configuration())
        .iter()
        .any(|issuer| issuer == &unverified_issuer)
    {
        return Err(Error::TokenInvalid);
    }
    let key = jwks::key(&unverified_issuer, &kid).await?;
    let key = DecodingKey::from_jwk(&key).map_err(|_| Error::TokenInvalid)?;

    let mut validation = Validation::new(header.alg);
    validation.set_audience(&[AUDIENCE]);
    validation.set_issuer(&[unverified_issuer.as_str()]);
    validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);

    let claims = decode::<Claims>(&token, &key, &validation)?.claims;
    let mut ctx = claims.to_context();
    // A demoted administrator may still have an unexpired access token.
    if ctx.is_administrator()
        && !AccountService::new(&state, &ctx, request.headers())?
            .is_administrator()
            .await?
    {
        ctx.revoke_administration();
    }
    request.extensions_mut().insert(ctx);

    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_the_administrator_realm_role_grants_administration() {
        let mut claims = json!({
            "sub": Uuid::now_v7(),
            "tenant": Uuid::now_v7(),
            "iss": "https://example.org",
            "resource_access": {"account": {"roles": ["administrator"]}}
        });
        let context = |value| {
            serde_json::from_value::<Claims>(value)
                .unwrap()
                .to_context()
        };
        assert!(!context(claims.clone()).is_administrator());
        claims["realm_access"] = json!({"roles": ["user", "realm-admin"]});
        assert!(!context(claims.clone()).is_administrator());
        claims["realm_access"] = json!({"roles": ["user", "administrator"]});
        assert!(context(claims).is_administrator());
    }
}

pub async fn user_register(
    context: Option<Context>,
    State(state): State<Arc<AppState>>,
    request: Request<Body>,
    next: Next,
) -> Result<Response, Error> {
    debug!("Registering the new user.");

    let ctx = context.ok_or(Error::ContextInvalid)?;

    let db = state.connection(ctx.tenant()).await?;
    let user = match Users::find_by_id(*ctx.id())
        .filter(users::Column::Tenant.eq(*ctx.tenant()))
        .one(&db)
        .await
    {
        Ok(u) => u,
        Err(_) => return Err(Error::DatabaseConnection),
    };
    if user.is_none() {
        let u = users::ActiveModel {
            user: Set(ctx.id().clone()),
            tenant: Set(ctx.tenant().clone()),
            time: Set(OffsetDateTime::now_utc()),
        };
        let result = Users::insert(u)
            .on_conflict_do_nothing()
            .exec_without_returning(&db)
            .await
            .map_err(|_| Error::RegisterUser)?;
        match db.commit().await {
            Ok(it) => it,
            Err(_) => return Err(Error::DatabaseTransaction),
        };
        if matches!(result, TryInsertResult::Inserted(_)) {
            info!("New user registered: {}", ctx.id());
        }
    }

    Ok(next.run(request).await)
}
