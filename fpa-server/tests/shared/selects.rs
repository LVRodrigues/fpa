#![allow(unused)]

use uuid::Uuid;

use anyhow::Result;
use reqwest::StatusCode;

use crate::shared::URL;

pub async fn project(token: &String) -> Result<Uuid> {
    let response = reqwest::Client::new()
        .get(URL)
        .bearer_auth(token)
        .send()
        .await?;
    assert_eq!(response.status(), StatusCode::OK);

    let json = response.json::<serde_json::Value>().await?;
    let result = json["items"].as_array().unwrap()[0].clone();
    let result = Uuid::parse_str(result["project"].as_str().unwrap()).unwrap();

    Ok(result)
}

pub async fn frontier(token: &String, project: &Uuid) -> Result<Uuid> {
    let response = reqwest::Client::new()
        .get(format!("{URL}/{project}/frontiers?name=Test"))
        .bearer_auth(token)
        .send()
        .await?;
    assert_eq!(response.status(), StatusCode::OK);

    let json = response.json::<serde_json::Value>().await?;
    // Only the seeded frontier has the editable count and functions from 999-desenv.sql.
    let seeded = json["items"]
        .as_array()
        .and_then(|items| items.iter().find(|item| item["name"] == "Test"))
        .ok_or_else(|| anyhow::anyhow!("Missing seeded frontier 'Test' in project {project}"))?;
    Ok(serde_json::from_value(seeded["frontier"].clone())?)
}
