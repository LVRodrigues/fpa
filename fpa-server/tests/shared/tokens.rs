#![allow(unused)]

use axum::Json;
use reqwest::StatusCode;
use std::{collections::HashMap, error::Error};
use url::form_urlencoded;

use anyhow::Result;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize)]
struct AccessTokenResponse {
    access_token: String,
    expires_in: u64,
    refresh_expires_in: u64,
    refresh_token: String,
    token_type: String,
    #[serde(rename = "not-before-policy")]
    not_before_policy: u64,
    session_state: String,
    scope: String,
}

#[allow(non_camel_case_types)]
pub enum Tenant {
    TENANT_DEFAULT,
    TENANT_01,
    TENANT_02,
}

pub async fn request_token(user: &str, password: &str, tenant: Tenant) -> Result<String> {
    let token = raw_token(user, password, tenant).await?;
    complete_legal_documents(&token).await?;
    Ok(token)
}

pub fn keycloak() -> String {
    std::env::var("FPA_TEST_KEYCLOAK_URL").unwrap_or_else(|_| "http://oauth-2:8080".into())
}

pub async fn raw_token(user: &str, password: &str, tenant: Tenant) -> Result<String> {
    let (realm, secret) = match tenant {
        Tenant::TENANT_DEFAULT => ("default", "ogIzFgW9nY8kbptdREn5cw2rrn0Cihpv"),
        Tenant::TENANT_01 => ("tenant-01", "jKQO0Pxb1gFrSz64iUgqlgsoANs86d31"),
        Tenant::TENANT_02 => ("tenant-02", "mUyu1Jd9VKIWCxrHkl00NauuAxzO7KCP"),
    };
    let mut params = HashMap::new();
    params.insert("grant_type", "password");
    params.insert("client_id", "fpa-server");
    params.insert("client_secret", secret);
    params.insert("username", user);
    params.insert("password", password);
    let body = form_urlencoded::Serializer::new(String::new())
        .extend_pairs(params.iter())
        .finish();
    let response: AccessTokenResponse = reqwest::Client::new()
        .post(format!(
            "{}/realms/{realm}/protocol/openid-connect/token",
            keycloak()
        ))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await?
        .json()
        .await?;

    Ok(response.access_token)
}

pub async fn complete_legal_documents(token: &str) -> Result<()> {
    let client = reqwest::Client::new();
    let terms = accept_terms(&client, token).await?;
    if terms["privacy_acknowledgment_required"] == true {
        let policy: Value = client
            .get("http://localhost:5000/api/me/privacy-policy?locale=en")
            .bearer_auth(token)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        record(&client, token, &policy["text_id"], "acknowledge").await?;
    }
    Ok(())
}

pub async fn accept_terms(client: &reqwest::Client, token: &str) -> Result<Value> {
    let current: Value = client
        .get("http://localhost:5000/api/me/legal-documents?locale=en")
        .bearer_auth(token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    if current["acceptance_required"] == true {
        record(client, token, &current["text_id"], "accept").await?;
    }
    Ok(current)
}

async fn record(
    client: &reqwest::Client,
    token: &str,
    text_id: &Value,
    action: &str,
) -> Result<()> {
    client
        .post("http://localhost:5000/api/me/legal-events")
        .bearer_auth(token)
        .json(&serde_json::json!({"text_id": text_id, "action": action}))
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}
