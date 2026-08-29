mod common;

use std::collections::HashSet;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
    response::Response,
};
use axum_tutorial::{auth::create_jwt, models::todo::Todo};
use chrono::Duration;
use http_body_util::BodyExt;
use redis::AsyncCommands;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

async fn body_json(response: Response) -> Value {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

fn auth_header() -> String {
    format!(
        "Bearer {}",
        create_jwt("test-user", Duration::minutes(15)).unwrap()
    )
}

fn json_request(method: &str, uri: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .header("authorization", auth_header())
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn empty_request(method: &str, uri: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", auth_header())
        .body(Body::empty())
        .unwrap()
}

async fn create(app: &Router, title: &str) -> Todo {
    let response = app
        .clone()
        .oneshot(json_request(
            "POST",
            "/todo/",
            json!({ "title": title, "description": null, "done": false }),
        ))
        .await
        .unwrap();
    serde_json::from_value(body_json(response).await).unwrap()
}

#[sqlx::test]
async fn create_todo_returns_the_created_todo(pool: PgPool) {
    let (app, _redis) = common::test_app(pool).await;

    let response = app
        .oneshot(json_request(
            "POST",
            "/todo/",
            json!({ "title": "write tests", "description": "for all handlers", "done": false }),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let todo: Todo = serde_json::from_value(body_json(response).await).unwrap();
    assert_eq!(todo.title, "write tests");
    assert_eq!(todo.description.as_deref(), Some("for all handlers"));
    assert!(!todo.done);
}

#[sqlx::test]
async fn create_todo_returns_200_only_title_provided(pool: PgPool) {
    let (app, _redis) = common::test_app(pool).await;

    let response = app
        .oneshot(json_request(
            "POST",
            "/todo/",
            json!({ "title": "write tests"}),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let todo: Todo = serde_json::from_value(body_json(response).await).unwrap();
    assert_eq!(todo.title, "write tests");
    assert!(todo.description.is_none());
    assert!(!todo.done);
}

#[sqlx::test]
async fn create_todo_returns_400_when_title_is_blank(pool: PgPool) {
    let (app, _redis) = common::test_app(pool).await;

    let response = app
        .oneshot(json_request(
            "POST",
            "/todo/",
            json!({ "title": "   ", "description": null, "done": false }),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn get_todo_returns_404_when_missing(pool: PgPool) {
    let (app, _redis) = common::test_app(pool).await;

    let response = app
        .oneshot(empty_request("GET", "/todo/999999"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn get_todo_hits_db_then_populates_cache(pool: PgPool) {
    let (app, mut redis) = common::test_app(pool).await;
    let created = create(&app, "cache me").await;

    let response = app
        .clone()
        .oneshot(empty_request("GET", &format!("/todo/{}", created.id)))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let todo: Todo = serde_json::from_value(body_json(response).await).unwrap();
    assert_eq!(todo.id, created.id);

    let key = format!("todo:{}", created.id);
    let cached: Option<String> = redis.get(&key).await.unwrap();
    let _: () = redis.del(&key).await.unwrap();
    assert!(cached.is_some(), "expected get_todo to populate the cache");
}

#[sqlx::test]
async fn update_todo_returns_200_and_invalidates_cache(pool: PgPool) {
    let (app, mut redis) = common::test_app(pool).await;
    let created = create(&app, "before").await;

    // populate the cache first so we can prove the update invalidates it
    let _ = app
        .clone()
        .oneshot(empty_request("GET", &format!("/todo/{}", created.id)))
        .await
        .unwrap();

    let response = app
        .clone()
        .oneshot(json_request(
            "PUT",
            &format!("/todo/{}", created.id),
            json!({ "title": "after", "description": null, "done": true }),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let updated: Todo = serde_json::from_value(body_json(response).await).unwrap();
    assert_eq!(updated.title, "after");
    assert!(updated.done);

    let key = format!("todo:{}", created.id);
    let exists: bool = redis.exists(&key).await.unwrap();
    let _: () = redis.del(&key).await.unwrap();
    assert!(!exists, "expected update_todo to invalidate the cache");
}

#[sqlx::test]
async fn update_todo_returns_404_when_missing(pool: PgPool) {
    let (app, _redis) = common::test_app(pool).await;

    let response = app
        .oneshot(json_request(
            "PUT",
            "/todo/999999",
            json!({ "title": "x", "description": null, "done": false }),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn delete_todo_returns_200_and_removes_row_and_cache(pool: PgPool) {
    let (app, mut redis) = common::test_app(pool).await;
    let created = create(&app, "to delete").await;

    let response = app
        .clone()
        .oneshot(empty_request("DELETE", &format!("/todo/{}", created.id)))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let follow_up = app
        .clone()
        .oneshot(empty_request("GET", &format!("/todo/{}", created.id)))
        .await
        .unwrap();
    assert_eq!(follow_up.status(), StatusCode::NOT_FOUND);

    let key = format!("todo:{}", created.id);
    let exists: bool = redis.exists(&key).await.unwrap();
    let _: () = redis.del(&key).await.unwrap();
    assert!(!exists);
}

#[sqlx::test]
async fn delete_todo_returns_404_when_missing(pool: PgPool) {
    let (app, _redis) = common::test_app(pool).await;

    let response = app
        .oneshot(empty_request("DELETE", "/todo/999999"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn done_todo_returns_200(pool: PgPool) {
    let (app, _redis) = common::test_app(pool).await;
    let todo = create(&app, "to complete").await;
    assert!(!todo.done);

    let response = app
        .clone()
        .oneshot(empty_request("POST", &format!("/todo/{}/done", todo.id)))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let response = app
        .oneshot(empty_request("GET", &format!("/todo/{}", todo.id)))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let todo: Todo = serde_json::from_value(body_json(response).await).unwrap();
    assert!(todo.done);
}

#[sqlx::test]
async fn done_todo_returns_404_not_found_when_missing(pool: PgPool) {
    let (app, _redis) = common::test_app(pool).await;
    let response = app
        .clone()
        .oneshot(empty_request("POST", "/todo/111111/done"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn list_all_todos_returns_200_3_elements(pool: PgPool) {
    let (app, _redis) = common::test_app(pool).await;
    let (t1, t2, t3) = tokio::join!(
        create(&app, "Todo1"),
        create(&app, "Todo2"),
        create(&app, "Todo3"),
    );
    let todos: HashSet<Todo> = [t1, t2, t3].into_iter().collect();

    let response = app.oneshot(empty_request("GET", "/todos/")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let res_todos: HashSet<Todo> = serde_json::from_value(body_json(response).await).unwrap();
    assert_eq!(todos, res_todos);
}

#[sqlx::test]
async fn list_all_todos_returns_200_no_elements(pool: PgPool) {
    let (app, _redis) = common::test_app(pool).await;
    let response = app.oneshot(empty_request("GET", "/todos/")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let res_todos: Vec<Todo> = serde_json::from_value(body_json(response).await).unwrap();
    assert!(res_todos.is_empty());
}
