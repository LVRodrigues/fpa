use serde_json::json;
use utoipa::{
    openapi::{
        extensions::Extensions,
        response::{ResponseBuilder, ResponseExt},
        security::{Flow, OAuth2, Password, Scopes, SecurityScheme},
        Components, Content,
    },
    Modify, OpenApi, PartialSchema,
};

#[derive(OpenApi)]
#[openapi(
    tags(
        [name = "Status", description = "Check service health."],
        [name = "Privacy policy", description = "Read the privacy notice and check its acknowledgment status."],
        [name = "Legal documents", description = "Record explicit decisions about the displayed text."],
        [name = "Service terms", description = "Read and accept the current terms of service."],
        [name = "Personal data", description = "Manage the authenticated user's FPA data."],
        [name = "Users", description = "Manage group membership within the authenticated organization."],
        [name = "Projects", description = "FPA Projects management."],
        [name = "Frontiers", description = "Application boundaries."],
        [name = "Counts", description = "Independent counts, finalized measurements and application baseline history."],
        [name = "Empiricals", description = "Empiricals Adjustments Factors."],
        [name = "Factors", description = "Adjustments Factors."],
        [name = "Functions", description = "Function management for analysis."],
    ),
    paths(
        crate::handlers::health,
        crate::handlers::service_terms::current,
        crate::handlers::legal_documents::record,
        crate::handlers::privacy_policy::public,
        crate::handlers::privacy_policy::current,
        crate::handlers::personal_data::get,
        crate::handlers::personal_data::update,
        crate::handlers::personal_data::change_password,
        crate::handlers::personal_data::export,
        crate::handlers::personal_data::request_deletion,
        crate::handlers::users::list,
        crate::handlers::users::change_group,
        crate::handlers::projects::list,
        crate::handlers::projects::by_id,
        crate::handlers::projects::create,
        crate::handlers::projects::update,
        crate::handlers::projects::remove,
        crate::handlers::empiricals::list,
        crate::handlers::empiricals::update,
        crate::handlers::factors::list,
        crate::handlers::factors::update,
        crate::handlers::frontiers::list,
        crate::handlers::frontiers::by_id,
        crate::handlers::frontiers::create,
        crate::handlers::frontiers::update,
        crate::handlers::frontiers::remove,
        crate::handlers::counts::list,
        crate::handlers::counts::by_id,
        crate::handlers::counts::create,
        crate::handlers::counts::update,
        crate::handlers::counts::finalize,
        crate::handlers::counts::application,
        crate::handlers::counts::reconcile,
        crate::handlers::functions::list,
        crate::handlers::functions::by_id,
        crate::handlers::functions::create,
        crate::handlers::functions::update,
        crate::handlers::functions::remove,
    ),
    components(
        schemas(
            crate::model::sea_orm_active_enums::EmpiricalType,
            crate::model::sea_orm_active_enums::FactorType,
            crate::model::sea_orm_active_enums::InfluenceType,
            crate::model::sea_orm_active_enums::FunctionType,
            crate::model::deletion_requests::Model,
            crate::handlers::privacy_policy::PrivacyPolicy,
            crate::handlers::privacy_policy::Acknowledgment,
            crate::handlers::service_terms::ServiceTerms,
            crate::handlers::service_terms::Acceptance,
            crate::handlers::legal_documents::Decision,
            crate::handlers::legal_documents::Action,
            crate::handlers::legal_documents::Locale,
            crate::handlers::personal_data::PersonalData,
            crate::handlers::personal_data::ContactDetails,
            crate::handlers::personal_data::ProjectReference,
            crate::handlers::personal_data::Correction,
            crate::handlers::personal_data::PasswordChange,
            crate::handlers::users::Member,
            crate::handlers::users::GroupChange,
            crate::handlers::users::Group,
            crate::model::projects::Model,
            crate::model::empiricals::Model,
            crate::model::factors::Model,
            crate::model::frontiers::Model,
            crate::model::frontier_counts::Model,
            crate::handlers::counts::CountInput,
            crate::handlers::count_results::CountResult,
            crate::model::versions::Model,
            crate::error::ErrorResponse,
            crate::handlers::projects::ProjectParam,
            crate::handlers::projects::ProjectListItem,
            crate::handlers::projects::ProjectPage,
            crate::handlers::empiricals::EmpiricalParam,
            crate::handlers::factors::FactorParam,
            crate::handlers::frontiers::FrontierParam,
            crate::handlers::functions::FunctionALI,
            crate::handlers::functions::FunctionALIParam,
            crate::handlers::functions::FunctionAIE,
            crate::handlers::functions::FunctionAIEParam,
            crate::handlers::functions::FunctionEE,
            crate::handlers::functions::FunctionEEParam,
            crate::handlers::functions::FunctionCE,
            crate::handlers::functions::FunctionCEParam,
            crate::handlers::functions::FunctionSE,
            crate::handlers::functions::FunctionSEParam,
            crate::handlers::functions::FunctionData,
            crate::handlers::functions::Function,
            crate::handlers::functions::FunctionParam,
        ),
    ),
    modifiers(&SecuritySchemas, &InfoModifier, &CommonResponses),
)]
pub struct ApiDoc;

struct InfoModifier;
impl Modify for InfoModifier {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let value = json!({
            "url": "/assets/logo.png",
            "backgroundColor": "transparent"
        });
        openapi.info.extensions = Some(Extensions::builder().add("x-logo", value).build());

        let desc = r#"
# Introduction

Project Management using Function Points Analysis.

# Cross-Origin Resource Sharing

Cross-Origin Resource Sharing (CORS) permits browser requests from the origins
configured in `cors_origins`. Preflight requests require no access token.
Actual API requests continue to require a valid access token.

# Authentication

Obtain an OAuth 2.0 access token from a configured authentication realm and send it
in the `Authorization: Bearer <access_token>` header. The API validates the token's
issuer, audience and tenant. Swagger UI exposes the default realm's OAuth 2.0 flow.

# Required decisions

Before using project or user management routes, read `GET /api/me/legal-documents`.
If `acceptance_required` is true, submit the displayed terms' text ID with
`action: accept` to `POST /api/me/legal-events`. If `privacy_acknowledgment_required`
is true, read `GET /api/me/privacy-policy` and submit that text ID with
`action: acknowledge`. Both reads require a locale. Protected routes return
`403` with `TERMS_ACCEPTANCE_REQUIRED` or `PRIVACY_ACKNOWLEDGMENT_REQUIRED`
when the corresponding decision is pending. The API checks the current versions
on every protected request.

# Count lifecycle

Each frontier starts with an initial count. Finalizing development or enhancement
creates a read-only application baseline linked to that count. New enhancements
require a finalized application count from the same frontier. For existing
applications without history, finalize a manual application count first.

Use the optional `count` query parameter when reading or modifying functions and
factors to select the intended measurement. Finalized counts are read-only. The
result distinguishes measured points from the before and after application sizes.
        "#;
        openapi.info.description = Some(desc.to_owned());
    }
}

/// Axum rejects malformed extractors before invoking a handler. Document the shared
/// plain-text client errors and the API's standard internal error response.
struct CommonResponses;
impl Modify for CommonResponses {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        for path in openapi.paths.paths.values_mut() {
            for operation in [
                &mut path.get,
                &mut path.post,
                &mut path.put,
                &mut path.delete,
            ]
            .into_iter()
            .flatten()
            {
                let has_body = operation.request_body.is_some();
                let has_parameters = operation
                    .parameters
                    .as_ref()
                    .is_some_and(|params| !params.is_empty());
                let responses = &mut operation.responses.responses;
                let text_response = |description: &str| {
                    ResponseBuilder::new()
                        .description(description)
                        .content("text/plain", Content::new(Some(String::schema())))
                        .build()
                        .into()
                };
                if has_parameters || has_body {
                    responses.entry("400".into()).or_insert_with(|| {
                        text_response("Malformed path, query parameters or JSON.")
                    });
                }
                if has_body {
                    responses.entry("415".into()).or_insert_with(|| {
                        text_response("Request content type must be application/json.")
                    });
                    responses.entry("422".into()).or_insert_with(|| {
                        text_response("JSON does not match the request schema.")
                    });
                }
                responses.entry("500".into()).or_insert_with(|| {
                    ResponseBuilder::new()
                        .description("Internal service error.")
                        .json_schema_ref("Error")
                        .build()
                        .into()
                });
            }
        }
    }
}

struct SecuritySchemas;
impl Modify for SecuritySchemas {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = match openapi.components.as_mut() {
            Some(c) => c,
            None => {
                openapi.components = Some(Components::new());
                openapi.components.as_mut().unwrap()
            }
        };
        let flows = [Flow::Password(Password::new(
            "http://localhost:8080/realms/default/protocol/openid-connect/token",
            Scopes::default(),
        ))];
        let oauth2 = OAuth2::new(flows);
        let scheme = SecurityScheme::OAuth2(oauth2);
        components.add_security_scheme("fpa-security", scheme);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn published_spec_covers_api_routes_and_count_contracts() {
        let spec = serde_json::to_value(ApiDoc::openapi()).unwrap();
        assert_eq!(spec["info"]["x-logo"]["backgroundColor"], "transparent");
        let paths = spec["paths"].as_object().unwrap();
        let frontier = "/api/projects/{project}/frontiers/{frontier}";
        let counts = format!("{frontier}/counts");
        let functions = format!("{frontier}/functions");
        let expected = [
            ("/api/health".to_string(), vec!["get"]),
            ("/api/me".to_string(), vec!["get", "put"]),
            ("/api/me/privacy-policy".to_string(), vec!["get"]),
            ("/api/me/legal-documents".to_string(), vec!["get"]),
            ("/api/me/legal-events".to_string(), vec!["post"]),
            ("/api/me/password".to_string(), vec!["put"]),
            ("/api/me/export".to_string(), vec!["get"]),
            ("/api/me/deletion-request".to_string(), vec!["post"]),
            ("/api/users".to_string(), vec!["get"]),
            ("/api/users/{user}/group".to_string(), vec!["put"]),
            ("/api/projects".to_string(), vec!["get", "post"]),
            (
                "/api/projects/{project}".to_string(),
                vec!["get", "put", "delete"],
            ),
            (
                "/api/projects/{project}/frontiers".to_string(),
                vec!["get", "post"],
            ),
            (frontier.to_string(), vec!["get", "put", "delete"]),
            (counts.clone(), vec!["get", "post"]),
            (format!("{counts}/{{count}}"), vec!["get", "put"]),
            (format!("{counts}/{{count}}/finalize"), vec!["post"]),
            (format!("{counts}/{{count}}/application"), vec!["post"]),
            (format!("{counts}/{{count}}/reconcile"), vec!["post"]),
            (format!("{frontier}/factors"), vec!["get", "put"]),
            (format!("{frontier}/empiricals"), vec!["get", "put"]),
            (functions.clone(), vec!["get", "post"]),
            (
                format!("{functions}/{{function}}"),
                vec!["get", "put", "delete"],
            ),
        ];
        let public = &paths["/api/privacy-policy"]["get"];
        assert!(public["security"].is_null());
        assert!(public["responses"]["200"].is_object());
        assert_eq!(paths.len(), expected.len() + 1);
        let mut ids = HashSet::from([public["operationId"].as_str().unwrap()]);
        for (path, methods) in expected {
            let item = paths.get(&path).expect(&path);
            for method in methods {
                let op = &item[method];
                assert!(op.is_object(), "{method} {path}");
                assert!(
                    ids.insert(op["operationId"].as_str().unwrap()),
                    "duplicate operation ID"
                );
                assert!(
                    op["security"].is_array(),
                    "{method} {path} has no authentication declaration"
                );
                assert!(op["responses"]["500"].is_object());
            }
        }
        assert_eq!(ids.len(), 38);
        for (path, methods) in [
            (format!("{frontier}/factors"), vec!["get", "put"]),
            (format!("{frontier}/empiricals"), vec!["get", "put"]),
            (functions.clone(), vec!["get", "post"]),
            (
                format!("{functions}/{{function}}"),
                vec!["get", "put", "delete"],
            ),
        ] {
            for method in methods {
                let parameters = paths[&path][method]["parameters"].as_array().unwrap();
                assert!(
                    parameters
                        .iter()
                        .any(|p| p["name"] == "count" && p["in"] == "query"),
                    "{method} {path} missing count query"
                );
            }
        }
        for (resource, schema) in [("factors", "Page_Factor"), ("empiricals", "Page_Empirical")] {
            assert_eq!(
                paths[&format!("{frontier}/{resource}")]["get"]["responses"]["200"]["content"]
                    ["application/json"]["schema"]["$ref"],
                format!("#/components/schemas/{schema}")
            );
        }
        let schemas = &spec["components"]["schemas"];
        let count = &schemas["FrontierCount"]["properties"];
        for field in [
            "count_id",
            "frontier",
            "count_type",
            "source_count",
            "generated_application",
            "closed_at",
            "result",
            "original_result",
            "reconciled_at",
        ] {
            assert!(count[field].is_object(), "missing count field {field}");
        }
        for field in ["tenant", "frozen_functions", "original_frozen_functions"] {
            assert!(
                count[field].is_null(),
                "internal field {field} exposed in schema"
            );
        }
        assert!(count["result"].to_string().contains("CountResult"));
        for field in [
            "functions",
            "breakdown",
            "incomplete",
            "countedPoints",
            "unadjusted",
            "adjusted",
            "multiplier",
            "effort",
        ] {
            assert!(
                schemas["CountResult"]["properties"][field].is_object(),
                "missing result field {field}"
            );
        }
        assert!(paths[&counts]["post"]["requestBody"].is_object());
        assert!(paths[&counts]["post"]["responses"]["406"].is_object());
        assert!(paths[&format!("{counts}/{{count}}")]["put"]["responses"]["409"].is_object());
    }
}
