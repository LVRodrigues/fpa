use std::{error::Error, time::Duration};

use sea_orm::{ConnectOptions, Database, DatabaseConnection};

use crate::configuration;

pub async fn connect() -> Result<DatabaseConnection, Box<dyn Error + Send + Sync>> {
    let config = configuration::prepare()?;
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
    Ok(Database::connect(options).await?)
}
