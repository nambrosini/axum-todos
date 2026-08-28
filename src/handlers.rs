use axum::{
    Json,
    extract::{Path, State},
};
use redis::AsyncCommands;

use crate::{
    config::EXPIRATION,
    error::{ApiError, JSON_ERROR, REDIS_ERROR},
    models::Todo,
    state::AppState,
};

pub async fn cache_test(State(mut state): State<AppState>) -> Result<String, ApiError> {
    let value: Option<String> = state.redis.get("mykey").await.map_err(REDIS_ERROR)?;

    Ok(format!("value: {:?}", value))
}

pub async fn hello_world() -> &'static str {
    "Hello world!"
}

pub async fn get_todo(
    State(mut state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<Todo>, ApiError> {
    let value: Option<String> = state
        .redis
        .get(format!("todo:{id}"))
        .await
        .map_err(REDIS_ERROR)?;

    if let Some(v) = value {
        let todo: Todo = serde_json::from_str(&v).map_err(JSON_ERROR)?;
        return Ok(Json(todo));
    }

    let todo = sqlx::query_as!(
        Todo,
        "SELECT id, title, description, done FROM todos WHERE id = $1",
        id
    )
    .fetch_optional(&state.db)
    .await
    .map_err(|e| ApiError::internal(e.to_string()))?;

    if let Some(todo) = todo {
        let json_str = serde_json::to_string(&todo).map_err(JSON_ERROR)?;

        state
            .redis
            .set_ex::<_, _, ()>(format!("todo:{id}"), json_str, EXPIRATION)
            .await
            .map_err(REDIS_ERROR)?;

        return Ok(Json(todo));
    }

    Err(ApiError::not_found(format!("Todo with id {id} not found.")))
}

pub async fn create_todo(
    State(state): State<AppState>,
    Json(payload): Json<Todo>,
) -> Result<Json<Todo>, ApiError> {
    if payload.title.trim().is_empty() {
        return Err(ApiError::bad_request("title is required"));
    }

    let todo = sqlx::query_as!(
        Todo,
        "INSERT INTO todos (title, description, done) VALUES ($1, $2, $3) RETURNING id, title, description, done",
        payload.title,
        payload.description,
        payload.done.unwrap_or_default(),
    )
    .fetch_one(&state.db)
    .await
    .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(todo))
}

pub async fn update_todo(
    Path(id): Path<i32>,
    State(mut state): State<AppState>,
    Json(payload): Json<Todo>,
) -> Result<Json<Todo>, ApiError> {
    if payload.title.trim().is_empty() {
        return Err(ApiError::bad_request("title is required"));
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
    .await
    .map_err(|e| ApiError::internal(e.to_string()))?;

    if let Some(todo) = todo {
        if let Err(e) = state.redis.del::<_, ()>(format!("todo:{id}")).await {
            tracing::warn!(error = %e, todo_id = id, "failed to invalidate cache");
        }

        return Ok(Json(todo));
    }

    Err(ApiError::not_found(format!("Todo with id {id} not found.")))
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
    .await
    .map_err(|e| ApiError::internal(e.to_string()))?;

    if let Some(todo) = todo {
        if let Err(e) = state.redis.del::<_, ()>(format!("todo:{id}")).await {
            tracing::warn!(error = %e, todo_id = id, "failed to invalidate cache");
        }
        return Ok(Json(todo));
    }

    Err(ApiError::not_found(format!("Todo with id {id} not found")))
}
