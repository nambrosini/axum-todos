use serde::{Deserialize, Serialize};

/// A todo item as stored in Postgres and served over the API.
#[derive(Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Todo {
    pub id: Option<i32>,
    pub title: String,
    pub description: Option<String>,
    pub done: Option<bool>,
}
