use crate::error::Result;
use migration::Migrator;
use migration::MigratorTrait;
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use std::time::Duration;
use tracing::{info, instrument};

#[instrument(skip_all, name = "database", err, level = "debug")]
pub async fn connect(
    connection_url: &str,
    sqlx_level: log::LevelFilter,
) -> Result<DatabaseConnection> {
    let options = ConnectOptions::new(connection_url)
        .sqlx_logging(sqlx_level >= log::LevelFilter::Debug)
        .sqlx_logging_level(sqlx_level)
        .connect_timeout(Duration::from_secs(10))
        .acquire_timeout(Duration::from_secs(10))
        .to_owned(); // Method chaining returns a &self
    info!("Connecting database");
    Ok(Database::connect(options).await?)
}

#[instrument(skip_all, name = "migrations", err)]
pub async fn apply_migrations(db: &DatabaseConnection) -> Result<()> {
    info!("Applying migrations");
    Migrator::up(db, None).await?;
    info!("Migrations applied");
    Ok(())
}
