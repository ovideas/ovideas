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

/// Row rendered in the admin dashboard table.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct AdminPostRow {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub status: String,
    pub category_name: Option<String>,
    pub updated_at: String,
}

/// Editable post fields loaded into the admin post form.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct EditablePost {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub content: String,
    pub status: String,
    pub category_id: Option<i64>,
}

/// Category option for dropdowns in the admin post form.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct CategoryOption {
    pub id: i64,
    pub name: String,
}
