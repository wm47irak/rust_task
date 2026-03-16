use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct Config {
    pub database_host: String,
    pub database_port: u16,
    pub database_name: String,
    pub database_user: String,
    pub database_password: String,
    pub database_ssl_mode: String,
    pub server_host: String,
    pub server_port: u16,
    pub cors_origin: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        Ok(Self {
            database_host: std::env::var("DATABASE_HOST")
                .context("DATABASE_HOST must be set")?,
            database_port: std::env::var("DATABASE_PORT")
                .context("DATABASE_PORT must be set")?
                .parse()
                .context("DATABASE_PORT must be a valid port number")?,
            database_name: std::env::var("DATABASE_NAME")
                .context("DATABASE_NAME must be set")?,
            database_user: std::env::var("DATABASE_USER")
                .context("DATABASE_USER must be set")?,
            database_password: std::env::var("DATABASE_PASSWORD")
                .context("DATABASE_PASSWORD must be set")?,
            database_ssl_mode: std::env::var("DATABASE_SSL_MODE")
                .unwrap_or_else(|_| "require".to_string()),
            server_host: std::env::var("SERVER_HOST")
                .unwrap_or_else(|_| "0.0.0.0".to_string()),
            server_port: std::env::var("SERVER_PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .context("SERVER_PORT must be a valid port number")?,
            cors_origin: std::env::var("CORS_ORIGIN")
                .unwrap_or_else(|_| "http://localhost:5173".to_string()),
        })
    }

    pub fn database_url(&self) -> String {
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
