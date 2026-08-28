use axum::Router;
use axum_tutorial::{
    config::Config,
    state::{AppState, create_redis_client},
};
use redis::aio::ConnectionManager;
use sqlx::PgPool;
use std::sync::atomic::{AtomicU8, Ordering};

// ponytail: 15 logical Redis DBs cap concurrent tests; raise REDIS_DB_COUNT or
// add real per-test key prefixing if the suite ever runs more than 15 at once.
static NEXT_REDIS_DB: AtomicU8 = AtomicU8::new(1);
const REDIS_DB_COUNT: u8 = 15;

/// Builds a test app with its own Redis logical DB, so concurrent `#[sqlx::test]`
/// runs (each with its own Postgres DB, so `id`s restart from 1) never collide
/// on the shared `todo:{id}` cache keys. Returns the same connection the app
/// uses, so callers can assert on cache state without recomputing the DB index.
pub async fn test_app(pool: PgPool) -> (Router, ConnectionManager) {
    let config = Config::from_env().unwrap();
    let db = 1 + (NEXT_REDIS_DB.fetch_add(1, Ordering::Relaxed) - 1) % REDIS_DB_COUNT;
    let redis_url = format!("{}{db}", config.redis_url);
    let redis = create_redis_client(&redis_url)
        .await
        .expect("failed to connect to redis - is `docker-compose up -d` running?");
    let app = axum_tutorial::routes::app(AppState {
        db: pool,
        redis: redis.clone(),
    });
    (app, redis)
}
