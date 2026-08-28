use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use redis::RedisError;
use serde::Serialize;

/// Maps a Redis error to a generic `ApiError::internal`.
pub const REDIS_ERROR: fn(RedisError) -> ApiError = |e| ApiError::internal(e.to_string());
/// Maps a JSON (de)serialization error to a generic `ApiError::internal`.
pub const JSON_ERROR: fn(serde_json::Error) -> ApiError = |e| ApiError::internal(e.to_string());

/// A JSON error response paired with the HTTP status code to send it with.
#[derive(Serialize)]
pub struct ApiError {
    #[serde(skip)]
    status: StatusCode,
    error: String,
}

impl ApiError {
    /// 404 response with `msg` as the error body.
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            error: msg.into(),
        }
    }
    /// 400 response with `msg` as the error body.
    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            error: msg.into(),
        }
    }
    /// 500 response with a generic body; logs `err` server-side so details aren't leaked to clients.
    pub fn internal(err: impl std::fmt::Display) -> Self {
        tracing::error!(%err, "internal error");
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            error: "internal server error".to_string(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(self)).into_response()
    }
}
