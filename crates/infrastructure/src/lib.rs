//! Database, storage, and session adapters.

pub mod repositories;
pub mod storage;

use sqlx::{PgPool, postgres::PgPoolOptions};

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

#[derive(Debug, thiserror::Error)]
pub enum InfrastructureError {
    #[error("DATABASE_URL tidak dikonfigurasi")]
    MissingDatabaseUrl,
    #[error("gagal membuat pool database: {0}")]
    Database(#[from] sqlx::Error),
    #[error("gagal menjalankan migrasi: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
}

pub fn database_url() -> Result<String, InfrastructureError> {
    std::env::var("DATABASE_URL").map_err(|_| InfrastructureError::MissingDatabaseUrl)
}

pub fn connect_pool(url: &str) -> Result<PgPool, InfrastructureError> {
    PgPoolOptions::new()
        .max_connections(10)
        .connect_lazy(url)
        .map_err(InfrastructureError::Database)
}

pub async fn run_migrations(pool: &PgPool) -> Result<(), InfrastructureError> {
    MIGRATOR
        .run(pool)
        .await
        .map_err(InfrastructureError::Migration)
}
