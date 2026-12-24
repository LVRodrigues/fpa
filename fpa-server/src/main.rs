use std::{env, error::Error};

use log::info;
use tracing_subscriber::{fmt::time::UtcTime, EnvFilter};

const DEFAULT_LOG_FILTER: &str = "info,sqlx=error,axum=error,sea_orm=error,tracing=off";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let filter = env::var("RUST_LOG").unwrap_or_else(|_| DEFAULT_LOG_FILTER.to_owned());
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_new(filter)?)
        .with_timer(UtcTime::rfc_3339())
        .try_init()?;
    info!("Starting fpa-server...");

    fpa_server::start().await?;

    Ok(())
}
