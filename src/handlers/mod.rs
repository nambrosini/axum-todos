use axum::extract::State;
use redis::AsyncCommands;

use crate::{auth::AuthUser, error::ApiError, state::AppState};

pub mod todos;
pub mod users;

pub async fn hello_world() -> &'static str {
    "Hello world!"
}

pub async fn cache_test(
    State(mut state): State<AppState>,
    AuthUser(_): AuthUser,
) -> Result<String, ApiError> {
    let value: Option<String> = state.redis.get("mykey").await?;

    Ok(format!("value: {:?}", value))
}
