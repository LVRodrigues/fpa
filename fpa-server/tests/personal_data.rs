mod shared;

use anyhow::Result;
use reqwest::{header, Client, StatusCode};
use serde_json::{json, Value};
use shared::{
    tokens::{self, Tenant},
    PASSWORD, URL, USERNAME,
};
use uuid::Uuid;

const ME: &str = "http://localhost:5000/api/me";

#[tokio::test]
async fn password_change_requires_the_current_password_and_uses_only_the_authenticated_account(
) -> Result<()> {
    let client = Client::new();
    let token = tokens::request_token(USERNAME, PASSWORD, Tenant::TENANT_02).await?;
    let url = format!("{ME}/password");
    let new_password = format!("Test-{}!", Uuid::new_v4());
    let change = |current: &str, new: &str| {
        client.put(&url).bearer_auth(&token).json(&json!({
            "current_password": current,
            "new_password": new,
        }))
    };
    let invalid = client
        .put(&url)
        .bearer_auth(&token)
        .json(&json!({
            "user": Uuid::new_v4(),
            "current_password": PASSWORD,
            "new_password": new_password,
        }))
        .send()
        .await?;
    assert_eq!(invalid.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let incorrect = change("incorrect", &new_password).send().await?;
    assert_eq!(incorrect.status(), StatusCode::BAD_REQUEST);
    assert!(!incorrect.text().await?.contains(&new_password));
    let updated = change(PASSWORD, &new_password).send().await?;
    assert_eq!(updated.status(), StatusCode::NO_CONTENT);
    let login = tokens::request_token(USERNAME, &new_password, Tenant::TENANT_02).await;
    let restored = change(&new_password, PASSWORD).send().await?;
    assert_eq!(restored.status(), StatusCode::NO_CONTENT);
    login?;
    tokens::request_token(USERNAME, PASSWORD, Tenant::TENANT_02).await?;
    Ok(())
}

async fn profile(client: &Client, token: &str) -> Result<Value> {
    let response = client
        .get(ME)
        .bearer_auth(token)
        .send()
        .await?
        .error_for_status()?;
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    Ok(response.json().await?)
}

#[tokio::test]
async fn manage_only_the_authenticated_users_data() -> Result<()> {
    let client = Client::new();
    let token = tokens::request_token("admin", PASSWORD, Tenant::TENANT_01).await?;
    let member = tokens::request_token(USERNAME, PASSWORD, Tenant::TENANT_01).await?;
    let outsider = tokens::request_token(USERNAME, PASSWORD, Tenant::TENANT_02).await?;
    let initial = profile(&client, &token).await?;
    let other = profile(&client, &member).await?;
    let foreign = profile(&client, &outsider).await?;
    assert_ne!(initial["user"], other["user"]);
    assert_eq!(initial["tenant"], other["tenant"]);
    assert_ne!(initial["tenant"], foreign["tenant"]);

    for invalid in [
        json!({"first_name": "Example", "last_name": "User", "email": "invalid"}),
        json!({"first_name": "Example", "last_name": "User", "email": "user@example.org", "user": other["user"]}),
        json!({"first_name": "Example", "last_name": "User", "email": "user@example.org", "tenant": foreign["tenant"]}),
    ] {
        let response = client
            .put(ME)
            .bearer_auth(&token)
            .json(&invalid)
            .send()
            .await?;
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
    let corrected = json!({
        "first_name": "Correção de teste",
        "last_name": "Silva",
        "email": initial["email"]
    });
    client
        .put(ME)
        .bearer_auth(&token)
        .json(&corrected)
        .send()
        .await?
        .error_for_status()?;
    let refreshed = tokens::request_token("admin", PASSWORD, Tenant::TENANT_01).await?;
    let updated = profile(&client, &refreshed).await?;
    assert_eq!(updated["first_name"], corrected["first_name"]);
    assert_eq!(updated["last_name"], corrected["last_name"]);
    assert_eq!(updated["name"], "Correção de teste Silva");
    assert_eq!(updated["email"], corrected["email"]);
    assert_eq!(updated["registered_at"], initial["registered_at"]);

    // Restore the test account in Keycloak and verify that even the original
    // token reads the current profile rather than the claims at sign-in.
    client
        .put(ME)
        .bearer_auth(&token)
        .json(&json!({
            "first_name": initial["first_name"],
            "last_name": initial["last_name"],
            "email": initial["email"]
        }))
        .send()
        .await?
        .error_for_status()?;
    assert_eq!(profile(&client, &refreshed).await?, initial);

    let project = client
        .post(URL)
        .bearer_auth(&token)
        .json(&json!({"name": format!("Profile-{}", Uuid::now_v7()), "description": "Internal"}))
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;

    let request = || {
        client
            .post(format!("{ME}/deletion-request"))
            .bearer_auth(&token)
            .send()
    };
    let (first, retry) = tokio::try_join!(request(), request())?;
    assert_eq!(first.status(), StatusCode::ACCEPTED);
    assert_eq!(retry.status(), StatusCode::ACCEPTED);
    let receipt = first.json::<Value>().await?;
    assert_eq!(receipt, retry.json::<Value>().await?);
    assert!(receipt["request_id"].is_string());
    assert!(receipt["requested_at"].is_string());

    let export = client
        .get(format!("{ME}/export"))
        .bearer_auth(&token)
        .send()
        .await?
        .error_for_status()?;
    assert_eq!(export.headers()[header::CACHE_CONTROL], "no-store");
    assert!(export.headers()[header::CONTENT_DISPOSITION]
        .to_str()?
        .starts_with("attachment;"));
    let exported = export.json::<Value>().await?;
    assert_eq!(exported["deletion_request"], receipt);
    assert!(exported["projects"].as_array().unwrap().contains(&json!({
        "project": project["project"], "name": project["name"]
    })));
    assert_eq!(exported, profile(&client, &token).await?);
    assert_eq!(profile(&client, &member).await?, other);
    assert_eq!(profile(&client, &outsider).await?, foreign);
    client
        .delete(format!("{URL}/{}", project["project"].as_str().unwrap()))
        .bearer_auth(&token)
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}
