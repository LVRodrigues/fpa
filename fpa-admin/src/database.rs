use std::{error::Error, time::Duration};

use sea_orm::{
    ColumnTrait, ConnectOptions, ConnectionTrait, Database, DatabaseConnection, DbBackend, DbErr,
    EntityTrait, QueryFilter, QueryOrder, QuerySelect, QueryTrait, Statement,
};
use time::OffsetDateTime;

use crate::configuration;
use crate::model::prelude::{
    PrivacyPolicyTexts, PrivacyPolicyVersions, ServiceTermsTexts, ServiceTermsVersions,
};
use crate::model::{
    privacy_policy_texts, privacy_policy_versions, service_terms_texts, service_terms_versions,
};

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

pub struct Version {
    pub version: String,
    pub effective_at: OffsetDateTime,
    pub requires_acceptance: Option<bool>,
}

pub struct Publication {
    pub version: String,
    pub effective_at: Option<OffsetDateTime>,
    pub requires_acceptance: Option<bool>,
    pub portuguese: String,
    pub english: String,
}

pub async fn publish(db: &impl ConnectionTrait, publication: Publication) -> Result<(), DbErr> {
    let mut values = vec![publication.version.into(), publication.effective_at.into()];
    let sql = match publication.requires_acceptance {
        Some(required) => {
            values.push(required.into());
            "SELECT legal.publish_service_terms(
                $1, COALESCE($2::timestamptz, statement_timestamp()), $3, $4, $5
            )"
        }
        None => {
            "SELECT legal.publish_privacy_policy(
                $1, COALESCE($2::timestamptz, statement_timestamp()), $3, $4
            )"
        }
    };
    values.extend([publication.english.into(), publication.portuguese.into()]);
    db.execute_raw(Statement::from_sql_and_values(
        DbBackend::Postgres,
        sql,
        values,
    ))
    .await?;
    Ok(())
}

pub async fn service_terms_versions(db: &DatabaseConnection) -> Result<Vec<Version>, DbErr> {
    let versions = ServiceTermsVersions::find()
        .order_by_desc(service_terms_versions::Column::EffectiveAt)
        .all(db)
        .await?;
    Ok(versions
        .into_iter()
        .map(|row| Version {
            version: row.version,
            effective_at: row.effective_at,
            requires_acceptance: Some(row.requires_acceptance),
        })
        .collect())
}

pub async fn privacy_policy_versions(db: &DatabaseConnection) -> Result<Vec<Version>, DbErr> {
    let versions = PrivacyPolicyVersions::find()
        .order_by_desc(privacy_policy_versions::Column::EffectiveAt)
        .all(db)
        .await?;
    Ok(versions
        .into_iter()
        .map(|row| Version {
            version: row.version,
            effective_at: row.effective_at,
            requires_acceptance: None,
        })
        .collect())
}

pub async fn service_terms_texts(
    db: &DatabaseConnection,
    version: Option<&str>,
) -> Result<Vec<(String, String)>, DbErr> {
    use service_terms_texts::Column;
    use service_terms_versions::Column as VersionColumn;

    let filter = match version {
        Some(version) => Column::Version.eq(version),
        None => Column::Version.in_subquery(
            ServiceTermsVersions::find()
                .select_only()
                .column(VersionColumn::Version)
                .order_by_desc(VersionColumn::EffectiveAt)
                .limit(1)
                .into_query(),
        ),
    };
    ServiceTermsTexts::find()
        .filter(filter)
        .select_only()
        .columns([Column::Locale, Column::Body])
        .into_tuple()
        .all(db)
        .await
}

pub async fn privacy_policy_texts(
    db: &DatabaseConnection,
    version: Option<&str>,
) -> Result<Vec<(String, String)>, DbErr> {
    use privacy_policy_texts::Column;
    use privacy_policy_versions::Column as VersionColumn;

    let filter = match version {
        Some(version) => Column::Version.eq(version),
        None => Column::Version.in_subquery(
            PrivacyPolicyVersions::find()
                .select_only()
                .column(VersionColumn::Version)
                .order_by_desc(VersionColumn::EffectiveAt)
                .limit(1)
                .into_query(),
        ),
    };
    PrivacyPolicyTexts::find()
        .filter(filter)
        .select_only()
        .columns([Column::Locale, Column::Body])
        .into_tuple()
        .all(db)
        .await
}
