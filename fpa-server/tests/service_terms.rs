mod shared;

use anyhow::Result;
use reqwest::{Client, StatusCode};
use serde_json::{json, Value};
use shared::{
    tokens::{raw_token, Tenant},
    PASSWORD, URL, USERNAME,
};

const ME: &str = "http://localhost:5000/api/me";

#[tokio::test]
async fn acceptance_is_scoped_to_the_user_and_tenant_and_preserves_the_displayed_text() -> Result<()>
{
    let client = Client::new();
    let token = raw_token(USERNAME, PASSWORD, Tenant::TENANT_02).await?;
    let other = raw_token(USERNAME, PASSWORD, Tenant::TENANT_01).await?;
    let current = |token: &str, locale: &str| {
        client
            .get(format!("{ME}/legal-documents?locale={locale}"))
            .bearer_auth(token)
            .send()
    };
    let terms: Value = current(&token, "pt")
        .await?
        .error_for_status()?
        .json()
        .await?;
    let foreign: Value = current(&other, "pt")
        .await?
        .error_for_status()?
        .json()
        .await?;
    for field in [
        "version",
        "text_id",
        "locale",
        "body",
        "sha256",
        "effective_at",
    ] {
        assert_eq!(terms[field], foreign[field]);
    }
    let accept = |text_id: &Value| {
        client
            .post(format!("{ME}/legal-events"))
            .bearer_auth(&token)
            .json(&json!({"text_id": text_id, "action": "accept"}))
            .send()
    };
    if terms["acceptance_required"] == true {
        let blocked = client.get(URL).bearer_auth(&token).send().await?;
        assert_eq!(blocked.status(), StatusCode::FORBIDDEN);
        assert_eq!(
            blocked.json::<Value>().await?["error"],
            "TERMS_ACCEPTANCE_REQUIRED"
        );
    }
    let stale = accept(&json!(uuid::Uuid::new_v4())).await?;
    assert_eq!(stale.status(), StatusCode::CONFLICT);
    assert_eq!(stale.json::<Value>().await?["error"], "TERMS_CHANGED");
    let (first, retry) = tokio::try_join!(accept(&terms["text_id"]), accept(&terms["text_id"]))?;
    assert_eq!(first.status(), StatusCode::NO_CONTENT);
    assert_eq!(retry.status(), StatusCode::NO_CONTENT);
    assert_eq!(current(&other, "pt").await?.json::<Value>().await?, foreign);
    let english: Value = current(&token, "en")
        .await?
        .error_for_status()?
        .json()
        .await?;
    assert_eq!(english["acceptance_required"], false);
    assert_eq!(english["version"], terms["version"]);
    assert_ne!(english["sha256"], terms["sha256"]);
    let exported: Value = client
        .get(format!("{ME}/export"))
        .bearer_auth(&token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let events = exported["service_terms_acceptances"].as_array().unwrap();
    let entries: Vec<_> = events
        .iter()
        .filter(|event| event["version"] == terms["version"])
        .collect();
    assert_eq!(entries.len(), 1);
    let event = entries[0];
    let original = if event["locale"] == "pt" {
        &terms
    } else {
        &english
    };
    assert_eq!(event["text_id"], original["text_id"]);
    assert_eq!(event["body"], original["body"]);
    assert_eq!(event["sha256"], original["sha256"]);
    assert!(event["accepted_at"].is_string());
    Ok(())
}
