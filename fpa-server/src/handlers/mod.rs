pub(crate) mod count_results;
pub mod counts;
pub mod empiricals;
pub mod factors;
pub mod frontiers;
pub mod functions;
pub mod legal_documents;
pub mod personal_data;
pub mod privacy_policy;
pub mod projects;
mod reconciliation;
pub mod service_terms;
pub mod users;

use std::{sync::Arc, time::Duration};

use axum::{
    extract::State,
    http::{header, Method, StatusCode},
    middleware,
    response::IntoResponse,
    routing::get,
    Router,
};
use log::trace;
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use tower_http::cors::CorsLayer;

use crate::{
    auth, configuration::Configuration, ctx::Context, error::Error, mapper::response_mapper,
    state::AppState,
};

async fn prepare_connection(config: &Configuration) -> Result<DatabaseConnection, Error> {
    let dburl = format!(
        "{}://{}:{}@{}:{}/{}",
        &config.database.engine,
        &config.database.username,
        &config.database.password,
        &config.database.server,
        &config.database.port,
        &config.database.name,
    );
    let mut options = ConnectOptions::new(dburl);
    options
        .sqlx_logging(false)
        .max_connections(config.database.connections_max)
        .min_connections(config.database.connections_min)
        .connect_timeout(Duration::from_secs(config.database.timeout_connect))
        .acquire_timeout(Duration::from_secs(config.database.timeout_acquire))
        .idle_timeout(Duration::from_secs(config.database.timeout_idle))
        .max_lifetime(Duration::from_secs(config.database.lifetime));
    let conn = Database::connect(options.clone()).await;
    conn.map_err(|error| {
        log::error!("Database connection failed: {error}");
        Error::DatabaseConnection
    })
}

pub async fn router(config: Configuration) -> Result<Router, Error> {
    trace!("Preparing database connection...");
    let connection = prepare_connection(&config).await?;
    let cors = CorsLayer::new()
        .allow_origin(config.cors_origins.clone())
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .expose_headers([header::LOCATION]);
    trace!("Preparing application state...");
    let state = Arc::new(AppState::new(config, connection)?);
    trace!("Creating router...");
    Ok(Router::new().nest(
        "/api",
        Router::new()
            .to_owned()
            .route("/projects", get(projects::list).post(projects::create))
            .route("/users", get(users::list))
            .route(
                "/users/{user}/group",
                axum::routing::put(users::change_group),
            )
            .route(
                "/projects/{project}",
                get(projects::by_id)
                    .delete(projects::remove)
                    .put(projects::update),
            )
            .route(
                "/projects/{project}/frontiers",
                get(frontiers::list).post(frontiers::create),
            )
            .route(
                "/projects/{project}/frontiers/{frontier}",
                get(frontiers::by_id)
                    .put(frontiers::update)
                    .delete(frontiers::remove),
            )
            .route(
                "/projects/{project}/frontiers/{frontier}/counts",
                get(counts::list).post(counts::create),
            )
            .route(
                "/projects/{project}/frontiers/{frontier}/counts/{count}",
                get(counts::by_id).put(counts::update),
            )
            .route(
                "/projects/{project}/frontiers/{frontier}/counts/{count}/finalize",
                axum::routing::post(counts::finalize),
            )
            .route(
                "/projects/{project}/frontiers/{frontier}/counts/{count}/application",
                axum::routing::post(counts::application),
            )
            .route(
                "/projects/{project}/frontiers/{frontier}/counts/{count}/reconcile",
                axum::routing::post(counts::reconcile),
            )
            .route(
                "/projects/{project}/frontiers/{frontier}/factors",
                get(factors::list).put(factors::update),
            )
            .route(
                "/projects/{project}/frontiers/{frontier}/empiricals",
                get(empiricals::list).put(empiricals::update),
            )
            .route(
                "/projects/{project}/frontiers/{frontier}/functions",
                get(functions::list).post(functions::create),
            )
            .route(
                "/projects/{project}/frontiers/{frontier}/functions/{function}",
                get(functions::by_id)
                    .put(functions::update)
                    .delete(functions::remove),
            )
            .route_layer(middleware::from_fn_with_state(
                state.clone(),
                legal_documents::require,
            ))
            .route("/health", get(health))
            .route("/me/privacy-policy", get(privacy_policy::current))
            .route("/me/legal-documents", get(service_terms::current))
            .route(
                "/me/legal-events",
                axum::routing::post(legal_documents::record),
            )
            .route("/me", get(personal_data::get).put(personal_data::update))
            .route(
                "/me/password",
                axum::routing::put(personal_data::change_password),
            )
            .route("/me/export", get(personal_data::export))
            .route(
                "/me/deletion-request",
                axum::routing::post(personal_data::request_deletion),
            )
            .layer(middleware::map_response(response_mapper))
            .route_layer(middleware::from_fn_with_state(
                state.clone(),
                auth::user_register,
            ))
            .route_layer(middleware::from_fn_with_state(state.clone(), auth::require))
            .route("/privacy-policy", get(privacy_policy::public))
            .layer(cors)
            .with_state(state),
    ))
}

/// Checks system health.
#[utoipa::path(
    tag = "Status",
    get,
    path = "/api/health",
    operation_id = "checkHealth",
    responses(
        (status = NO_CONTENT, description = "FPA Management service available."),
        (status = UNAUTHORIZED, description = "User not authorized."),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable."),
    ),
    security(("fpa-security" = []))
)]
pub async fn health(context: Option<Context>, state: State<Arc<AppState>>) -> impl IntoResponse {
    trace!("Verifying system health...");
    let _ = match state.connection(context.unwrap().tenant()).await {
        Ok(_) => return StatusCode::NO_CONTENT,
        Err(_) => return StatusCode::SERVICE_UNAVAILABLE,
    };
}
