use axum::http::{Method, Uri};
use log::info;
use serde::Serialize;

use serde_json::json;
use serde_with::skip_serializing_none;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::ctx::Context;

#[skip_serializing_none]
#[derive(Serialize)]
pub struct LogRequest {
    id: Uuid,
    #[serde(with = "time::serde::rfc3339")]
    time: OffsetDateTime,
    user: Option<Uuid>,

    request_path: String,
    request_method: String,
}

impl LogRequest {
    fn new(uuid: Uuid, method: Method, uri: Uri, context: Option<Context>) -> Self {
        Self {
            id: uuid,
            time: OffsetDateTime::now_utc(),
            user: context.map(|c| *c.id()),
            request_path: uri.path().to_owned(),
            request_method: method.to_string(),
        }
    }
}

pub async fn log_request(uuid: Uuid, method: Method, uri: Uri, context: Option<Context>) {
    let line = LogRequest::new(uuid, method, uri, context);
    info!("{}", json!(line));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_log_keeps_only_user_id_and_path_without_query() {
        let user = Uuid::now_v7();
        let context = Context::new(
            user,
            Uuid::now_v7(),
            "Example User".into(),
            "user@example.org".into(),
            false,
        );
        let uri = "/projects?name=Example%20User&email=user%40example.org&page=2"
            .parse()
            .unwrap();
        let log = json!(LogRequest::new(
            Uuid::now_v7(),
            Method::GET,
            uri,
            Some(context)
        ));

        assert_eq!(log["request_path"], "/projects");
        assert_eq!(log["request_method"], "GET");
        assert_eq!(log["user"], user.to_string());
        assert!(log.get("name").is_none());
        assert!(log.get("email").is_none());
    }
}
