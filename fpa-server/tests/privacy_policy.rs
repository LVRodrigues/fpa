mod shared;

use anyhow::Result;
use reqwest::{Client, StatusCode};
use serde_json::{json, Value};
use shared::{
    tokens::{accept_terms, raw_token, Tenant},
    PASSWORD, USERNAME,
};

const API: &str = "http://localhost:5000/api";

#[tokio::test]
async fn public_notice_and_private_acknowledgment_history() -> Result<()> {
    let client = Client::new();
    let public: Value = client
        .get(format!("{API}/privacy-policy?locale=pt"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    assert_eq!(public["locale"], "pt");
    assert!(public["acknowledged_at"].is_null());

    let token = raw_token(USERNAME, PASSWORD, Tenant::TENANT_01).await?;
    let terms = accept_terms(&client, &token).await?;
    let member = raw_token("admin", PASSWORD, Tenant::TENANT_01).await?;
    let foreign = raw_token(USERNAME, PASSWORD, Tenant::TENANT_02).await?;
    let current = |token: &str, locale: &str| {
        client
            .get(format!("{API}/me/privacy-policy?locale={locale}"))
            .bearer_auth(token)
            .send()
    };
    let before: Value = current(&token, "pt")
        .await?
        .error_for_status()?
        .json()
        .await?;
    assert_eq!(before["text_id"], public["text_id"]);
    assert_eq!(
        terms["privacy_acknowledgment_required"],
        before["acknowledged_at"].is_null()
    );
    if before["acknowledged_at"].is_null() {
        for path in ["projects", "users"] {
            let blocked = client
                .get(format!("{API}/{path}"))
                .bearer_auth(&token)
                .send()
                .await?;
            assert_eq!(blocked.status(), StatusCode::FORBIDDEN);
            assert_eq!(
                blocked.json::<Value>().await?["error"],
                "PRIVACY_ACKNOWLEDGMENT_REQUIRED"
            );
        }
        for path in ["me", "me/export"] {
            client
                .get(format!("{API}/{path}"))
                .bearer_auth(&token)
                .send()
                .await?
                .error_for_status()?;
        }
    }
    let other = current(&member, "pt")
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;
    let outsider = current(&foreign, "pt")
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;

    let decide = |id: &Value, action: &str| {
        client
            .post(format!("{API}/me/legal-events"))
            .bearer_auth(&token)
            .json(&json!({"text_id": id, "action": action}))
            .send()
    };
    assert_eq!(
        decide(&public["text_id"], "accept").await?.status(),
        StatusCode::CONFLICT
    );
    let stale = decide(&json!(uuid::Uuid::new_v4()), "acknowledge").await?;
    assert_eq!(stale.status(), StatusCode::CONFLICT);
    assert_eq!(
        stale.json::<Value>().await?["error"],
        "PRIVACY_POLICY_CHANGED"
    );
    let (first, retry) = tokio::try_join!(
        decide(&public["text_id"], "acknowledge"),
        decide(&public["text_id"], "acknowledge")
    )?;
    assert_eq!(first.status(), StatusCode::NO_CONTENT);
    assert_eq!(retry.status(), StatusCode::NO_CONTENT);

    client
        .get(format!("{API}/projects"))
        .bearer_auth(&token)
        .send()
        .await?
        .error_for_status()?;
    let decisions = accept_terms(&client, &token).await?;
    assert_eq!(decisions["acceptance_required"], false);
    assert_eq!(decisions["privacy_acknowledgment_required"], false);
    let en: Value = current(&token, "en")
        .await?
        .error_for_status()?
        .json()
        .await?;
    assert_eq!(en["version"], public["version"]);
    assert_ne!(en["sha256"], public["sha256"]);
    assert!(en["acknowledged_at"].is_string());
    assert_eq!(current(&member, "pt").await?.json::<Value>().await?, other);
    assert_eq!(
        current(&foreign, "pt").await?.json::<Value>().await?,
        outsider
    );
    let export: Value = client
        .get(format!("{API}/me/export"))
        .bearer_auth(&token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let entries: Vec<_> = export["privacy_policy_acknowledgments"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["version"] == public["version"])
        .collect();
    assert_eq!(entries.len(), 1);
    let event = entries[0];
    let original = if event["locale"] == "pt" {
        &public
    } else {
        &en
    };
    assert_eq!(event["text_id"], original["text_id"]);
    assert_eq!(event["body"], original["body"]);
    assert_eq!(event["sha256"], original["sha256"]);
    assert_eq!(event["acknowledged_at"], en["acknowledged_at"]);
    Ok(())
}
