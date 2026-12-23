use anyhow::Result;
use reqwest::{header, Client};
use serde_json::Value;

const SERVER: &str = "http://localhost:5000";

#[tokio::test]
async fn documentation_is_public_and_self_contained() -> Result<()> {
    let client = Client::new();
    let response = client.get(SERVER).send().await?.error_for_status()?;
    assert!(response.headers()[header::CONTENT_TYPE]
        .to_str()?
        .contains("text/html"));
    let html = response.text().await?;
    assert!(html.contains("type=\"module\""));
    assert!(html.contains("/assets/redoc/redoc.standalone.js"));
    assert!(html.contains("/doc/openapi.json"));
    assert!(html.contains("/doc/swagger/"));
    assert!(!html.contains("cdn.redoc.ly/redoc/latest"));

    let bundle = client
        .get(format!("{SERVER}/assets/redoc/redoc.standalone.js"))
        .send()
        .await?
        .error_for_status()?;
    assert!(bundle.headers()[header::CONTENT_TYPE]
        .to_str()?
        .contains("javascript"));
    assert!(bundle.text().await?.starts_with("/**"));

    let logo = client
        .get(format!("{SERVER}/assets/logo.png"))
        .send()
        .await?
        .error_for_status()?;
    assert!(logo.bytes().await?.starts_with(b"\x89PNG\r\n\x1a\n"));

    let openapi: Value = client
        .get(format!("{SERVER}/doc/openapi.json"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    assert!(openapi["openapi"].as_str().unwrap().starts_with("3."));
    assert!(openapi["paths"]["/api/projects"].is_object());

    client
        .get(format!("{SERVER}/doc/swagger/"))
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}
