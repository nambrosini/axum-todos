mod common;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use axum_tutorial::auth::create_jwt;
use chrono::Duration;
use http_body_util::BodyExt;
use sqlx::PgPool;
use tower::ServiceExt;

#[sqlx::test]
async fn hello_world_returns_200_and_greeting(pool: PgPool) {
    let (app, _redis) = common::test_app(pool).await;

    let response = app
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"Hello world!");
}

#[sqlx::test]
async fn cache_test_returns_200(pool: PgPool) {
    let (app, _redis) = common::test_app(pool).await;

    let token = create_jwt("test-user", Duration::minutes(15)).unwrap();
    let response = app
        .oneshot(
            Request::get("/cache-test")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}
