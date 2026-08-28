use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Todo {
    pub id: i32,
    pub title: String,
    pub description: Option<String>,
    pub done: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct UpdateTodo {
    pub title: String,
    pub description: Option<String>,
    pub done: Option<bool>,
}
