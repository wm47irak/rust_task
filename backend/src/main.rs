use anyhow::Result;
// use std::sync::Arc; // Removed - unused
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod db;
mod error;
mod models;
mod routes;
mod crdt;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,backend=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("🚀 Starting Pure Rust Backend with Live Editing + Offline Support");

    // Load configuration
    let config = config::Config::from_env()?;
    tracing::info!("✅ Configuration loaded");

    // Connect to database (SQLite local or PostgreSQL cloud)
    let db_pool = db::create_pool(&config).await?;
    match &db_pool {
        db::DbPool::Sqlite(_) => tracing::info!("✅ Connected to SQLite (Local)"),
        db::DbPool::Postgres(_) => tracing::info!("✅ Connected to PostgreSQL (Cloud)"),
    }

    // Run database migrations based on database type
    match &db_pool {
        db::DbPool::Sqlite(pool) => {
            // SQLite migrations
            sqlx::query(include_str!("../migrations_sqlite/001_create_quotes_table.sql"))
                .execute(pool)
                .await?;
            tracing::info!("✅ SQLite migrations completed");
        }
        db::DbPool::Postgres(pool) => {
            // PostgreSQL migrations
            sqlx::migrate!("./migrations")
                .run(pool)
                .await?;
            tracing::info!("✅ PostgreSQL migrations completed");
        }
    }

    // Create application state (already returns Arc<AppState>)
    let app_state = routes::AppState::new(db_pool);

    // Build router
    let app = routes::create_router(app_state, &config);

    // Start server
    let addr = format!("{}:{}", config.server_host, config.server_port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    
    tracing::info!("🎉 Server listening on http://{}", addr);
    tracing::info!("📡 WebSocket endpoint: ws://{}/ws/:document_id", addr);
    tracing::info!("🏥 Health check: http://{}/health", addr);

    axum::serve(listener, app)
        .await?;

    Ok(())
}
