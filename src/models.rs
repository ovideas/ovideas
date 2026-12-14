use serde::Serialize;
use sqlx::FromRow;

/// Summary of a published post rendered on the home page.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct PostSummary {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub published_at: Option<String>,
    pub category_name: Option<String>,
    pub author_name: String,
}

/// Full post detail rendered on `/post/:slug`.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct PostDetail {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub content: String,
    pub published_at: Option<String>,
    pub category_name: Option<String>,
    pub author_name: String,
}
