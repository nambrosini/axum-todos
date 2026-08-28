use axum::{
    Router,
    routing::{get, post},
};
use tower_http::trace::TraceLayer;

use crate::{
    config::Config,
    handlers::{cache_test, create_todo, delete_todo, get_todo, hello_world, update_todo},
    state::{AppState, create_pg_client, create_redis_client},
};

/// Builds the router, wiring each route to its handler and attaching `state`.
pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(hello_world))
        .route("/cache-test", get(cache_test))
        .route(
            "/todo/{id}",
            get(get_todo).put(update_todo).delete(delete_todo),
        )
        .route("/todo/", post(create_todo))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// Connects to Postgres and Redis, then builds the router. Panics if either connection fails.
pub async fn init_router(config: Config) -> Router {
    let (redis, postgres) = tokio::join!(
        create_redis_client(&config.redis_url),
        create_pg_client(&config.db_url)
    );
    let state = AppState {
        redis: redis.expect("failed to connect to redis"),
        db: postgres.expect("failed to connect to postgres"),
    };
    app(state)
}
