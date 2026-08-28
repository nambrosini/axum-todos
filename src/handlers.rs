use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use redis::AsyncCommands;

use crate::{config::EXPIRATION, error::ApiError, models::Todo, state::AppState};

pub async fn cache_test(State(mut state): State<AppState>) -> Result<String, ApiError> {
    let value: Option<String> = state.redis.get("mykey").await?;

    Ok(format!("value: {:?}", value))
}

pub async fn hello_world() -> &'static str {
    "Hello world!"
}

pub async fn get_todo(
    State(mut state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<Todo>, ApiError> {
    let value: Option<String> = state.redis.get(format!("todo:{id}")).await?;

    if let Some(todo) = value.and_then(|v| serde_json::from_str(&v).ok()) {
        return Ok(Json(todo));
    }

    let todo = sqlx::query_as!(
        Todo,
        "SELECT id, title, description, done FROM todos WHERE id = $1",
        id
    )
    .fetch_optional(&state.db)
    .await?
    .ok_or(ApiError::NotFound)?;

    if let Ok(json_str) = serde_json::to_string(&todo) {
        state
            .redis
            .set_ex::<_, _, ()>(format!("todo:{id}"), json_str, EXPIRATION)
            .await?;
    }

    Ok(Json(todo))
}

pub async fn create_todo(
    State(state): State<AppState>,
    Json(payload): Json<Todo>,
) -> Result<Json<Todo>, ApiError> {
    if payload.title.trim().is_empty() {
        return Err(ApiError::Validation("title is required".to_string()));
    }

    let todo = sqlx::query_as!(
        Todo,
        "INSERT INTO todos (title, description, done) VALUES ($1, $2, $3) RETURNING id, title, description, done",
        payload.title,
        payload.description,
        payload.done.unwrap_or_default(),
    )
    .fetch_optional(&state.db)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(Json(todo))
}

pub async fn update_todo(
    Path(id): Path<i32>,
    State(mut state): State<AppState>,
    Json(payload): Json<Todo>,
) -> Result<Json<Todo>, ApiError> {
    if payload.title.trim().is_empty() {
        return Err(ApiError::Validation("title is required".to_string()));
    }

    let todo = sqlx::query_as!(
        Todo,
        "UPDATE todos SET title = $1, description = $2, done = $3 WHERE id = $4 RETURNING id, title, description, done",
        payload.title,
        payload.description,
        payload.done,
        id
    )
    .fetch_optional(&state.db)
    .await?
    .ok_or(ApiError::NotFound)?;

    state.redis.del::<_, ()>(format!("todo:{id}")).await?;

    Ok(Json(todo))
}

pub async fn delete_todo(
    Path(id): Path<i32>,
    State(mut state): State<AppState>,
) -> Result<Json<Todo>, ApiError> {
    let todo = sqlx::query_as!(
        Todo,
        "DELETE FROM todos WHERE id = $1 RETURNING id, title, description, done",
        id
    )
    .fetch_optional(&state.db)
    .await?
    .ok_or(ApiError::NotFound)?;

    state.redis.del::<_, ()>(format!("todo:{id}")).await?;
    Ok(Json(todo))
}

pub async fn done_todo(
    Path(id): Path<i32>,
    State(mut state): State<AppState>,
) -> Result<StatusCode, ApiError> {
    let res = sqlx::query!("UPDATE todos SET done = true WHERE id = $1", id)
        .execute(&state.db)
        .await?;

    if res.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }

    state.redis.del::<_, ()>(format!("todo:{id}")).await?;

    Ok(StatusCode::OK)
}

pub async fn list_all_todos(State(state): State<AppState>) -> Result<Json<Vec<Todo>>, ApiError> {
    let res: Vec<Todo> = sqlx::query_as!(Todo, "SELECT id, title, description, done FROM todos")
        .fetch_all(&state.db)
        .await
        .map_err(ApiError::Database)?;

    Ok(Json(res))
}
