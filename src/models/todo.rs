use serde::{Deserialize, Serialize};

/// A todo item as stored in Postgres and served over the API.
#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow, PartialEq, PartialOrd, Eq, Hash)]
pub struct Todo {
    pub id: i32,
    pub title: String,
    pub description: Option<String>,
    pub done: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TodoRequest {
    pub title: String,
    pub description: Option<String>,
    pub done: Option<bool>,
}
