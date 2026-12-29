mod shared;

use anyhow::Result;
use reqwest::StatusCode;
use sea_orm::prelude::TimeDateTimeWithTimeZone;
use serde::{Deserialize, Serialize};
use serde_json::json;
use shared::{
    tokens::{self, Tenant},
    PASSWORD, URL, USERNAME,
};
use uuid::Uuid;

const PROJECT_NAME: &str = "Running-Test";
const PROJECT_DESCRIPTION: &str = "Long project description for test";

#[derive(Debug, Deserialize, Serialize)]
struct Data {
    project: Uuid,
    name: String,
    description: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    time: TimeDateTimeWithTimeZone,
    user: Uuid,
}

impl PartialEq for Data {
    fn eq(&self, other: &Self) -> bool {
        self.project == other.project
            && self.name == other.name
            && self.time == other.time
            && self.user == other.user
    }
}

async fn list(token: &String) -> Result<()> {
    let response = reqwest::Client::new()
        .get(URL)
        .bearer_auth(token)
        .send()
        .await?;
    assert_eq!(response.status(), StatusCode::OK);

    let json = response.json::<serde_json::Value>().await?;
    assert_eq!(json["pages"], json!(10));
    assert_eq!(json["index"], json!(1));
    assert_eq!(json["size"], json!(10));
    assert_eq!(json["records"], json!(100));
    assert!(json["items"].is_array());
    assert_eq!(json["items"].as_array().unwrap().len(), 10);
    Ok(())
}

async fn create(token: &String) -> Result<Data> {
    let body = json!({
        "name": PROJECT_NAME,
        "description": PROJECT_DESCRIPTION,
    });
    let response = reqwest::Client::new()
        .post(URL)
        .bearer_auth(token)
        .json(&body)
        .send()
        .await?;
    assert!(response.status() == StatusCode::CREATED);
    assert!(response.headers().get("location").is_some());

    let data = response.json::<Data>().await?;
    assert!(!data.project.is_nil());
    assert_eq!(data.name, PROJECT_NAME);
    assert_eq!(data.description, Some(String::from(PROJECT_DESCRIPTION)));
    assert!(!data.user.is_nil());

    Ok(data)
}

async fn create_duplicated(token: &String) -> Result<()> {
    let body = json!({
        "name": PROJECT_NAME,
        "description": PROJECT_DESCRIPTION,
    });
    let response = reqwest::Client::new()
        .post(URL)
        .bearer_auth(token)
        .json(&body)
        .send()
        .await?;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    Ok(())
}

async fn find_by_id(token: &String, data: &Data) -> Result<()> {
    let response = reqwest::Client::new()
        .get(format!("{}/{}", URL, data.project))
        .bearer_auth(token)
        .send()
        .await?;
    assert_eq!(response.status(), StatusCode::OK);

    let other = response.json::<Data>().await?;
    assert_eq!(*data, other);

    Ok(())
}

async fn find_by_name(token: &String, data: &Data) -> Result<()> {
    let response = reqwest::Client::new()
        .get(format!("{}?name={}", URL, PROJECT_NAME.to_lowercase()))
        .bearer_auth(token)
        .send()
        .await?;
    assert_eq!(response.status(), StatusCode::OK);

    let json = response.json::<serde_json::Value>().await?;
    assert_eq!(json["pages"], json!(1));
    assert_eq!(json["index"], json!(1));
    assert_eq!(json["size"], json!(1));
    assert_eq!(json["records"], json!(1));
    assert!(json["items"].is_array());
    assert_eq!(json["items"].as_array().unwrap().len(), 1);

    let value = &json["items"][0];
    assert_eq!(value["can_manage"], true);
    let other: Data = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(*data, other);

    Ok(())
}

#[tokio::test]
async fn project_write_permissions_are_tenant_scoped() -> Result<()> {
    let admin = tokens::request_token("admin", PASSWORD, Tenant::TENANT_01).await?;
    let member = tokens::request_token(USERNAME, PASSWORD, Tenant::TENANT_01).await?;
    let outsider = tokens::request_token("admin", PASSWORD, Tenant::TENANT_02).await?;
    let client = reqwest::Client::new();
    let name = format!("Permissions-{}", Uuid::now_v7());
    let data = client
        .post(URL)
        .bearer_auth(&admin)
        .json(&json!({"name": name}))
        .send()
        .await?
        .error_for_status()?
        .json::<Data>()
        .await?;
    let url = format!("{URL}/{}", data.project);
    let page = client
        .get(format!("{URL}?name={name}"))
        .bearer_auth(&member)
        .send()
        .await?
        .error_for_status()?
        .json::<serde_json::Value>()
        .await?;
    assert_eq!(page["can_manage"], false);
    assert_eq!(page["items"][0]["can_manage"], false);
    let empty = client
        .get(format!("{URL}?name={}", Uuid::new_v4()))
        .bearer_auth(&admin)
        .send()
        .await?
        .json::<serde_json::Value>()
        .await?;
    assert_eq!(empty["can_manage"], true);
    assert_eq!(empty["items"], json!([]));

    let denied = client
        .post(URL)
        .bearer_auth(&member)
        .json(&json!({"name": Uuid::new_v4()}))
        .send()
        .await?;
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    let edited = client
        .put(&url)
        .bearer_auth(&member)
        .json(&json!({"name": name, "description": "Edited by a member"}))
        .send()
        .await?
        .error_for_status()?
        .json::<Data>()
        .await?;
    assert_eq!(edited.user, data.user);
    assert_eq!(edited.description.as_deref(), Some("Edited by a member"));
    let update = client
        .put(&url)
        .bearer_auth(&outsider)
        .json(&json!({"name": "Unauthorized change"}))
        .send()
        .await?;
    assert_eq!(update.status(), StatusCode::NOT_FOUND);
    for (token, expected) in [
        (&member, StatusCode::FORBIDDEN),
        (&outsider, StatusCode::NOT_FOUND),
    ] {
        let deletion = client.delete(&url).bearer_auth(token).send().await?;
        assert_eq!(deletion.status(), expected);
    }
    find_by_id(&member, &edited).await?;
    remove(&admin, &edited).await?;
    Ok(())
}

async fn update(token: &String, data: &Data) -> Result<Data> {
    let body = json!({
        "name": "Nome Alterado",
        "description": "Descrição alterada...",
    });
    let response = reqwest::Client::new()
        .put(format!("{}/{}", URL, data.project))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await?;
    assert_eq!(response.status(), StatusCode::OK);

    let other = response.json::<Data>().await?;
    assert_eq!(other.project, data.project);
    assert_eq!(other.name, body["name"].as_str().unwrap());
    assert_eq!(
        other.description.clone().unwrap().as_str(),
        body["description"].as_str().unwrap()
    );
    assert_eq!(other.time, data.time);
    assert_eq!(other.user, data.user);

    Ok(other)
}

async fn update_duplicated(token: &String, data: &Data) -> Result<()> {
    let body = json!({
        "name": "Project 001",
        "description": "Descrição alterada...",
    });
    let response = reqwest::Client::new()
        .put(format!("{}/{}", URL, data.project))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await?;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    Ok(())
}

async fn remove(token: &String, data: &Data) -> Result<()> {
    let response = reqwest::Client::new()
        .delete(format!("{}/{}", URL, data.project))
        .bearer_auth(token)
        .send()
        .await?;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    Ok(())
}

async fn not_found(token: &String, data: &Data) -> Result<()> {
    let response = reqwest::Client::new()
        .get(format!("{}/{}", URL, data.project))
        .bearer_auth(token)
        .send()
        .await?;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn execute() -> Result<()> {
    let token = tokens::request_token("admin", PASSWORD, Tenant::TENANT_DEFAULT).await?;
    assert!(!token.is_empty());

    list(&token).await?;

    let data = create(&token).await?;
    create_duplicated(&token).await?;

    find_by_id(&token, &data).await?;
    find_by_name(&token, &data).await?;

    let data = update(&token, &data).await?;
    update_duplicated(&token, &data).await?;

    remove(&token, &data).await?;

    not_found(&token, &data).await?;

    Ok(())
}
