use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub enum DatabaseMode {
    Local,      // SQLite embedded
    Cloud,      // PostgreSQL cloud
}

#[derive(Debug, Clone)]
pub struct Config {
    pub database_mode: DatabaseMode,
    // PostgreSQL (cloud) settings
    pub database_host: String,
    pub database_port: u16,
    pub database_name: String,
    pub database_user: String,
    pub database_password: String,
    pub database_ssl_mode: String,
    // SQLite (local) settings
    pub sqlite_path: String,
    // Server settings
    pub server_host: String,
    pub server_port: u16,
    pub cors_origin: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        // Determine database mode (default: Local for offline-first)
        let database_mode = match std::env::var("DATABASE_MODE").as_deref() {
            Ok("cloud") => DatabaseMode::Cloud,
            _ => DatabaseMode::Local,
        };

        Ok(Self {
            database_mode,
            database_host: std::env::var("DATABASE_HOST")
                .unwrap_or_else(|_| "localhost".to_string()),
            database_port: std::env::var("DATABASE_PORT")
                .unwrap_or_else(|_| "5432".to_string())
                .parse()
                .unwrap_or(5432),
            database_name: std::env::var("DATABASE_NAME")
                .unwrap_or_else(|_| "motivation_db".to_string()),
            database_user: std::env::var("DATABASE_USER")
                .unwrap_or_else(|_| "postgres".to_string()),
            database_password: std::env::var("DATABASE_PASSWORD")
                .unwrap_or_else(|_| "".to_string()),
            database_ssl_mode: std::env::var("DATABASE_SSL_MODE")
                .unwrap_or_else(|_| "prefer".to_string()),
            sqlite_path: std::env::var("SQLITE_PATH")
                .unwrap_or_else(|_| "./data/motivation.db".to_string()),
            server_host: std::env::var("SERVER_HOST")
                .unwrap_or_else(|_| "127.0.0.1".to_string()),
            server_port: std::env::var("SERVER_PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .unwrap_or(3000),
            cors_origin: std::env::var("CORS_ORIGIN")
                .unwrap_or_else(|_| "http://localhost:5173".to_string()),
        })
    }

    pub fn database_url(&self) -> String {
        match self.database_mode {
            DatabaseMode::Local => {
                format!("sqlite://{}", self.sqlite_path)
            }
            DatabaseMode::Cloud => {
                format!(
                    "postgresql://{}:{}@{}:{}/{}?sslmode={}",
                    self.database_user,
                    self.database_password,
                    self.database_host,
                    self.database_port,
                    self.database_name,
                    self.database_ssl_mode
                )
            }
        }
    }
}
