use anyhow::{Context, Result};
use sqlx::{
    postgres::PgPoolOptions, 
    sqlite::SqlitePoolOptions,
    PgPool, 
    SqlitePool,
    Pool,
    Any,
    any::AnyPoolOptions,
};
use std::time::Duration;

use crate::config::{Config, DatabaseMode};

pub enum DbPool {
    Postgres(PgPool),
    Sqlite(SqlitePool),
}

pub async fn create_pool(config: &Config) -> Result<DbPool> {
    match config.database_mode {
        DatabaseMode::Local => create_sqlite_pool(config).await,
        DatabaseMode::Cloud => create_postgres_pool(config).await,
    }
}

async fn create_sqlite_pool(config: &Config) -> Result<DbPool> {
    let database_url = config.database_url();
    
    tracing::info!("Connecting to SQLite at {}", config.sqlite_path);

    // Create data directory if it doesn't exist
    if let Some(parent) = std::path::Path::new(&config.sqlite_path).parent() {
        std::fs::create_dir_all(parent)
            .context("Failed to create data directory")?;
    }

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&database_url)
        .await
        .context("Failed to connect to SQLite")?;

    tracing::info!("Testing SQLite connection...");
    
    // Test connection
    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .context("Failed to execute test query")?;

    tracing::info!("SQLite connection test successful");

    Ok(DbPool::Sqlite(pool))
}

async fn create_postgres_pool(config: &Config) -> Result<DbPool> {
    let database_url = config.database_url();
    
    tracing::info!("Connecting to PostgreSQL at {}:{}", config.database_host, config.database_port);
    tracing::debug!("Database URL: postgresql://{}:***@{}:{}/{}?sslmode={}", 
        config.database_user, config.database_host, config.database_port, 
        config.database_name, config.database_ssl_mode);

    let pool = PgPoolOptions::new()
        .max_connections(50)
        .min_connections(5)
        .acquire_timeout(Duration::from_secs(30))
        .idle_timeout(Duration::from_secs(600))
        .connect(&database_url)
        .await
        .context("Failed to connect to PostgreSQL")?;

    tracing::info!("Testing database connection...");
    
    // Test connection
    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .context("Failed to execute test query")?;

    tracing::info!("Database connection test successful");

    Ok(DbPool::Postgres(pool))
}
