use std::{error::Error, path::Path};

use config::{Config, File};

#[derive(Debug, Clone)]
pub struct ConfigurationDatabase {
    pub engine: String,
    pub server: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub name: String,
    pub connections_max: u32,
    pub connections_min: u32,
    pub timeout_connect: u64,
    pub timeout_acquire: u64,
    pub timeout_idle: u64,
    pub lifetime: u64,
}

#[derive(Debug, Clone)]
pub struct Configuration {
    pub database: ConfigurationDatabase,
}

pub fn prepare() -> Result<Configuration, Box<dyn Error + Send + Sync>> {
    let settings = Config::builder()
        .add_source(File::from(Path::new("config.yaml")))
        .build()?;

    let configuration = Configuration {
        database: ConfigurationDatabase {
            engine: settings.get("database.engine")?,
            server: settings.get("database.server")?,
            port: settings.get("database.port")?,
            username: settings.get("database.username")?,
            password: settings.get("database.password")?,
            name: settings.get("database.name")?,
            connections_max: settings.get("database.connections_max")?,
            connections_min: settings.get("database.connections_min")?,
            timeout_connect: settings.get("database.timeout_connect")?,
            timeout_acquire: settings.get("database.timeout_acquire")?,
            timeout_idle: settings.get("database.timeout_idle")?,
            lifetime: settings.get("database.lifetime")?,
        },
    };
    Ok(configuration)
}
