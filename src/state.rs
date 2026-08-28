use redis::aio::ConnectionManager;
use sqlx::{PgPool, postgres::PgPoolOptions};

#[derive(Clone)]
pub struct AppState {
    pub redis: ConnectionManager,
    pub db: PgPool,
}

pub async fn create_redis_client(connection_url: &str) -> redis::RedisResult<ConnectionManager> {
    let client = redis::Client::open(connection_url)?;
    let manager = client.get_connection_manager().await?;
    Ok(manager)
}

pub async fn create_pg_client(connection_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(connection_url)
        .await
}
