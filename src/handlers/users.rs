use axum::{Json, extract::State};
use chrono::Duration;

use crate::{
    auth::create_jwt,
    error::ApiError,
    models::user::{LoginRequest, RegisterRequest, TokenResponse, User, UserResponse},
    password::{hash_password, verify_password},
    state::AppState,
};

pub async fn register(
    State(pool): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<UserResponse>, ApiError> {
    let hash = hash_password(&payload.password)?;

    let user = sqlx::query_as!(
        User,
        "INSERT INTO users (email, password_hash) VALUES ($1, $2) RETURNING id, email, created_at, password_hash",
        &payload.email,
        &hash
    )
    .fetch_one(&pool.db)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(db_err) if db_err.is_unique_violation() => {
            ApiError::Validation("email already registered".into())
        }
        other => ApiError::Database(other),
    })?;

    Ok(Json(user.into()))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<TokenResponse>, ApiError> {
    let user = sqlx::query_as!(User, "SELECT * FROM users WHERE email = $1", payload.email)
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::Unauthorized)?;

    if !verify_password(&payload.password, &user.password_hash)? {
        tracing::warn!("Wrong password");
        return Err(ApiError::Unauthorized);
    }

    let access_token = create_jwt(&user.id.to_string(), Duration::minutes(15))?;
    let refresh_token = create_jwt(&user.id.to_string(), Duration::days(30))?;

    Ok(Json(TokenResponse {
        access_token,
        refresh_token,
    }))
}
