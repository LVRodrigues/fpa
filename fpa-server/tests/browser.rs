mod shared;

use anyhow::Result;
use reqwest::{header, Client, Method, StatusCode};
use serde_json::Value;
use shared::{PASSWORD, USERNAME};

const API: &str = "http://localhost:5000/api";

#[tokio::test]
async fn preflight_and_authenticated_requests_from_browser_origins() -> Result<()> {
    let client = Client::new();
    let body = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs([
            ("grant_type", "password"),
            ("client_id", "fpa-client"),
            ("username", USERNAME),
            ("password", PASSWORD),
        ])
        .finish();
    let token: Value = client
        .post(format!(
            "{}/realms/default/protocol/openid-connect/token",
            shared::tokens::keycloak()
        ))
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let token = token["access_token"].as_str().expect("access token");

    shared::tokens::complete_legal_documents(token).await?;

    for origin in ["http://localhost", "http://localhost:4200"] {
        let preflight = client
            .request(Method::OPTIONS, format!("{API}/projects"))
            .header(header::ORIGIN, origin)
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
            .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "authorization")
            .send()
            .await?;
        assert!(preflight.status().is_success());
        assert_eq!(
            preflight.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
            origin
        );
        assert!(preflight.headers()[header::ACCESS_CONTROL_ALLOW_HEADERS]
            .to_str()?
            .contains("authorization"));

        let unauthorized = client
            .get(format!("{API}/health"))
            .header(header::ORIGIN, origin)
            .send()
            .await?;
        assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            unauthorized.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
            origin
        );

        let projects = client
            .get(format!("{API}/projects?page=1&size=10"))
            .header(header::ORIGIN, origin)
            .bearer_auth(token)
            .send()
            .await?;
        assert_eq!(projects.status(), StatusCode::OK);
        assert_eq!(
            projects.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
            origin
        );
        let page: Value = projects.json().await?;
        assert_eq!(page["index"], 1);
        assert!(page["items"].is_array());
    }

    let untrusted = client
        .request(Method::OPTIONS, format!("{API}/projects"))
        .header(header::ORIGIN, "https://untrusted.example")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
        .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "authorization")
        .send()
        .await?;
    assert!(!untrusted
        .headers()
        .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN));
    Ok(())
}
