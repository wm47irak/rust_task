use anyhow::{Context, Result};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::time::Duration;

use crate::config::Config;

pub async fn create_pool(config: &Config) -> Result<PgPool> {
    let database_url = config.database_url();
    
    tracing::info!("Connecting to PostgreSQL at {}:{}", config.database_host, config.database_port);
    tracing::debug!("Database URL: postgresql://{}:***@{}:{}/{}?sslmode={}", 
        config.database_user, config.database_host, config.database_port, 
        config.database_name, config.database_ssl_mode);

    let pool = PgPoolOptions::new()
        .max_connections(50)
        .min_connections(5)
        .acquire_timeout(Duration::from_secs(30))  // Increased from 3 to 30 seconds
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

    Ok(pool)
}
