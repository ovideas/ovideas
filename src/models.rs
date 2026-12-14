use serde::Serialize;
use sqlx::FromRow;

/// Summary of a published post rendered on the blog/news section and category archives.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct PostSummary {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub published_at: Option<String>,
    pub category_name: Option<String>,
    pub category_slug: Option<String>,
    pub author_name: String,
}

/// Full post or page detail rendered on `/post/:slug` or `/page/:slug`.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct PostDetail {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub seo_description: String,
    pub content: String,
    pub post_type: String,
    pub published_at: Option<String>,
    pub category_name: Option<String>,
    pub category_slug: Option<String>,
    pub author_name: String,
}

/// Row rendered in the admin dashboard table.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct AdminPostRow {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub status: String,
    pub post_type: String,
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
    pub seo_description: String,
    pub content: String,
    pub status: String,
    pub post_type: String,
    pub category_id: Option<i64>,
}

/// Category record for dropdowns, navigation, and admin management.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct CategoryItem {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub description: String,
}

/// Navigation link for static pages (`post_type = 'page'`).
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct PageLink {
    pub title: String,
    pub slug: String,
}

/// Tag item associated with a post.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct TagItem {
    pub id: i64,
    pub name: String,
    pub slug: String,
}

/// Minimal item used for `sitemap.xml` and `search.json`.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct SitemapEntry {
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub post_type: String,
    pub updated_at: String,
}

/// Theme/template record stored in SQLite.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct ThemeItem {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub category: String,
    pub summary: String,
    pub features: String,
    pub is_free: i64,
    pub price_label: String,
    pub version: String,
}

impl ThemeItem {
    pub fn feature_list(&self) -> Vec<&str> {
        self.features
            .split('|')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect()
    }
}

/// Plugin/module record stored in SQLite.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct PluginItem {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub category: String,
    pub summary: String,
    pub version: String,
    pub is_free: i64,
    pub price_label: String,
    pub doc_url: String,
    pub is_enabled: i64,
}
