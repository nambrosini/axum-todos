use axum::Router;
use axum_tutorial::{
    config::Config,
    state::{AppState, create_redis_client},
};
use sqlx::PgPool;

pub async fn test_app(pool: PgPool) -> Router {
    let config = Config::default();
    let redis = create_redis_client(&config.redis_url)
        .await
        .expect("failed to connect to redis - is `docker-compose up -d` running?");
    axum_tutorial::routes::app(AppState { db: pool, redis })
}
