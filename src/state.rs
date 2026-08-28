use redis::aio::ConnectionManager;
use sqlx::{PgPool, postgres::PgPoolOptions};

/// Shared application state: database pool and Redis connection manager.
#[derive(Clone)]
pub struct AppState {
    pub redis: ConnectionManager,
    pub db: PgPool,
}

/// Opens a Redis connection manager for `connection_url`.
pub async fn create_redis_client(connection_url: &str) -> redis::RedisResult<ConnectionManager> {
    let client = redis::Client::open(connection_url)?;
    let manager = client.get_connection_manager().await?;
    Ok(manager)
}

/// Opens a Postgres connection pool (max 5 connections) for `connection_url`.
pub async fn create_pg_client(connection_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(connection_url)
        .await
}
