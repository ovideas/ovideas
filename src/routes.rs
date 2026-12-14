use askama::Template;
use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::{
    models::{CategoryItem, PageLink, PluginItem, PostDetail, PostSummary, SitemapEntry, TagItem, ThemeItem},
    themes,
};

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub admin_password: String,
    pub session_token: String,
    pub site_url: String,
}

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate {
    pub site_name: &'static str,
    pub meta_description: String,
    pub pages: Vec<PageLink>,
    pub categories: Vec<CategoryItem>,
    pub themes: Vec<ThemeItem>,
    pub plugins: Vec<PluginItem>,
    pub posts: Vec<PostSummary>,
    pub query: String,
    pub is_static: bool,
}

#[derive(Template)]
#[template(path = "themes_catalog.html")]
pub struct ThemesTemplate {
    pub site_name: &'static str,
    pub meta_description: String,
    pub pages: Vec<PageLink>,
    pub themes: Vec<ThemeItem>,
    pub active_cat: String,
    pub is_static: bool,
}

#[derive(Template)]
#[template(path = "plugins_catalog.html")]
pub struct PluginsTemplate {
    pub site_name: &'static str,
    pub meta_description: String,
    pub pages: Vec<PageLink>,
    pub plugins: Vec<PluginItem>,
    pub is_static: bool,
}

#[derive(Template)]
#[template(path = "download.html")]
pub struct DownloadTemplate {
    pub site_name: &'static str,
    pub meta_description: String,
    pub pages: Vec<PageLink>,
    pub is_static: bool,
}

#[derive(Template)]
#[template(path = "license.html")]
pub struct LicenseTemplate {
    pub site_name: &'static str,
    pub meta_description: String,
    pub pages: Vec<PageLink>,
    pub theme: ThemeItem,
    pub is_static: bool,
}

#[derive(Template)]
#[template(path = "plugin_license.html")]
pub struct PluginLicenseTemplate {
    pub site_name: &'static str,
    pub meta_description: String,
    pub pages: Vec<PageLink>,
    pub plugin: PluginItem,
    pub is_static: bool,
}

#[derive(Template)]
#[template(path = "post.html")]
pub struct PostTemplate {
    pub site_name: &'static str,
    pub meta_description: String,
    pub pages: Vec<PageLink>,
    pub post: PostDetail,
    pub tags: Vec<TagItem>,
    pub is_static: bool,
}

#[derive(Template)]
#[template(path = "category.html")]
pub struct CategoryTemplate {
    pub site_name: &'static str,
    pub meta_description: String,
    pub pages: Vec<PageLink>,
    pub categories: Vec<CategoryItem>,
    pub category: CategoryItem,
    pub posts: Vec<PostSummary>,
    pub is_static: bool,
}

#[derive(Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
}

#[derive(Deserialize)]
pub struct ThemeFilterQuery {
    pub cat: Option<String>,
}

#[derive(Serialize)]
pub struct HealthResponse {
    status: &'static str,
    service: &'static str,
}

/// Health check endpoint for uptime monitoring and container probes.
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "ovideas",
    })
}

pub async fn load_nav_pages(pool: &SqlitePool) -> Result<Vec<PageLink>, sqlx::Error> {
    sqlx::query_as::<_, PageLink>(
        r#"
        SELECT title, slug
        FROM posts
        WHERE status = 'published' AND post_type = 'page'
        ORDER BY id ASC
        LIMIT 8
        "#,
    )
    .fetch_all(pool)
    .await
}

pub async fn load_categories(pool: &SqlitePool) -> Result<Vec<CategoryItem>, sqlx::Error> {
    sqlx::query_as::<_, CategoryItem>(
        "SELECT id, name, slug, description FROM categories ORDER BY name ASC",
    )
    .fetch_all(pool)
    .await
}

pub async fn load_themes(pool: &SqlitePool) -> Result<Vec<ThemeItem>, sqlx::Error> {
    sqlx::query_as::<_, ThemeItem>(
        "SELECT id, name, slug, category, summary, features, is_free, price_label, version FROM themes ORDER BY id ASC",
    )
    .fetch_all(pool)
    .await
}

pub async fn load_plugins(pool: &SqlitePool) -> Result<Vec<PluginItem>, sqlx::Error> {
    sqlx::query_as::<_, PluginItem>(
        "SELECT id, name, slug, category, summary, version, is_free, price_label, doc_url, is_enabled FROM plugins ORDER BY id ASC",
    )
    .fetch_all(pool)
    .await
}

/// Renders the flagship Ovideas portal home page.
pub async fn index(
    State(state): State<AppState>,
    Query(search): Query<SearchQuery>,
) -> Result<impl IntoResponse, AppError> {
    let query_text = search.q.unwrap_or_default().trim().to_string();
    let pages = load_nav_pages(&state.pool).await?;
    let categories = load_categories(&state.pool).await?;
    let themes = load_themes(&state.pool).await?;
    let plugins = load_plugins(&state.pool).await?;

    let posts = if query_text.is_empty() {
        sqlx::query_as::<_, PostSummary>(
            r#"
            SELECT
                p.id,
                p.title,
                p.slug,
                p.excerpt,
                p.published_at,
                c.name AS category_name,
                c.slug AS category_slug,
                u.username AS author_name
            FROM posts p
            JOIN users u ON u.id = p.author_id
            LEFT JOIN categories c ON c.id = p.category_id
            WHERE p.status = 'published' AND p.post_type = 'post'
            ORDER BY p.published_at DESC, p.id DESC
            LIMIT 12
            "#,
        )
        .fetch_all(&state.pool)
        .await?
    } else {
        let like_pattern = format!("%{}%", query_text);
        sqlx::query_as::<_, PostSummary>(
            r#"
            SELECT
                p.id,
                p.title,
                p.slug,
                p.excerpt,
                p.published_at,
                c.name AS category_name,
                c.slug AS category_slug,
                u.username AS author_name
            FROM posts p
            JOIN users u ON u.id = p.author_id
            LEFT JOIN categories c ON c.id = p.category_id
            WHERE p.status = 'published'
              AND p.post_type = 'post'
              AND (p.title LIKE ? OR p.excerpt LIKE ? OR p.content LIKE ?)
            ORDER BY p.published_at DESC, p.id DESC
            LIMIT 20
            "#,
        )
        .bind(&like_pattern)
        .bind(&like_pattern)
        .bind(&like_pattern)
        .fetch_all(&state.pool)
        .await?
    };

    Ok(IndexTemplate {
        site_name: "Ovideas",
        meta_description: "Ovideas — Platform CMS modern untuk portal berita, universitas, jurnal ilmiah, dan toko online. Unduh gratis untuk server Anda.".to_string(),
        pages,
        categories,
        themes,
        plugins,
        posts,
        query: query_text,
        is_static: false,
    })
}

/// Renders the templates marketplace directory (`/templates`).
pub async fn templates_catalog(
    State(state): State<AppState>,
    Query(filter): Query<ThemeFilterQuery>,
) -> Result<impl IntoResponse, AppError> {
    let pages = load_nav_pages(&state.pool).await?;
    let active_cat = filter.cat.unwrap_or_default().trim().to_string();
    let all_themes = load_themes(&state.pool).await?;

    let themes = if active_cat.is_empty() {
        all_themes
    } else {
        all_themes
            .into_iter()
            .filter(|t| t.category.eq_ignore_ascii_case(&active_cat))
            .collect()
    };

    Ok(ThemesTemplate {
        site_name: "Ovideas",
        meta_description: "Direktori template resmi Ovideas: University, News, OJS Jurnal Ilmiah, dan E-Commerce (Gratis & Pro).".to_string(),
        pages,
        themes,
        active_cat,
        is_static: false,
    })
}

/// Renders a live, database-driven preview of any theme (`/templates/preview/:slug`).
pub async fn template_preview(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    let categories = load_categories(&state.pool).await?;
    let posts = sqlx::query_as::<_, PostSummary>(
        r#"
        SELECT
            p.id,
            p.title,
            p.slug,
            p.excerpt,
            p.published_at,
            c.name AS category_name,
            c.slug AS category_slug,
            u.username AS author_name
        FROM posts p
        JOIN users u ON u.id = p.author_id
        LEFT JOIN categories c ON c.id = p.category_id
        WHERE p.status = 'published' AND p.post_type = 'post'
        ORDER BY p.published_at DESC, p.id DESC
        LIMIT 12
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    match themes::render_theme_preview(&slug, &posts, &categories) {
        Some(html) => Ok(Html(html).into_response()),
        None => Ok((
            StatusCode::NOT_FOUND,
            Html("<h1>404 - Template tidak ditemukan</h1>"),
        )
            .into_response()),
    }
}

/// Downloads a free theme as a real `.zip` archive or redirects to license page for Pro themes.
pub async fn template_download(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    let theme = sqlx::query_as::<_, ThemeItem>(
        "SELECT id, name, slug, category, summary, features, is_free, price_label, version FROM themes WHERE slug = ? LIMIT 1",
    )
    .bind(&slug)
    .fetch_optional(&state.pool)
    .await?;

    let Some(theme) = theme else {
        return Ok((
            StatusCode::NOT_FOUND,
            Html("<h1>404 - Template tidak ditemukan</h1>"),
        )
            .into_response());
    };

    if theme.is_free == 0 {
        return Ok(Redirect::to(&format!("/templates/license/{}", theme.slug)).into_response());
    }

    let Some(zip_bytes) = themes::build_theme_zip(&theme.slug) else {
        return Ok((
            StatusCode::NOT_FOUND,
            Html("<h1>404 - Paket template tidak tersedia</h1>"),
        )
            .into_response());
    };

    let disposition = format!("attachment; filename=\"ovideas-{}.zip\"", theme.slug);
    Ok((
        [
            (header::CONTENT_TYPE, "application/zip".to_string()),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        zip_bytes,
    )
        .into_response())
}

/// Renders the Pro theme license & purchase detail page (`/templates/license/:slug`).
pub async fn template_license(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    let pages = load_nav_pages(&state.pool).await?;
    let theme = sqlx::query_as::<_, ThemeItem>(
        "SELECT id, name, slug, category, summary, features, is_free, price_label, version FROM themes WHERE slug = ? LIMIT 1",
    )
    .bind(&slug)
    .fetch_optional(&state.pool)
    .await?;

    let Some(theme) = theme else {
        return Ok((
            StatusCode::NOT_FOUND,
            Html("<h1>404 - Template tidak ditemukan</h1>"),
        )
            .into_response());
    };

    Ok(LicenseTemplate {
        site_name: "Ovideas",
        meta_description: format!("Lisensi Resmi {}", theme.name),
        pages,
        theme,
        is_static: false,
    }
    .into_response())
}

/// Renders the official plugins directory (`/plugins`).
pub async fn plugins_catalog(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let pages = load_nav_pages(&state.pool).await?;
    let plugins = load_plugins(&state.pool).await?;

    Ok(PluginsTemplate {
        site_name: "Ovideas",
        meta_description: "Direktori plugin dan modul resmi Ovideas CMS.".to_string(),
        pages,
        plugins,
        is_static: false,
    })
}

/// Downloads a free plugin as a `.zip` package or redirects to the Pro license page.
pub async fn plugin_download(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    let plugin = sqlx::query_as::<_, PluginItem>(
        "SELECT id, name, slug, category, summary, version, is_free, price_label, doc_url, is_enabled FROM plugins WHERE slug = ? LIMIT 1",
    )
    .bind(&slug)
    .fetch_optional(&state.pool)
    .await?;

    let Some(plugin) = plugin else {
        return Ok((
            StatusCode::NOT_FOUND,
            Html("<h1>404 - Plugin tidak ditemukan</h1>"),
        )
            .into_response());
    };

    if plugin.is_free == 0 {
        return Ok(Redirect::to(&format!("/plugins/license/{}", plugin.slug)).into_response());
    }

    let zip_bytes = themes::build_plugin_zip(&plugin);
    let disposition = format!("attachment; filename=\"ovideas-plugin-{}.zip\"", plugin.slug);
    Ok((
        [
            (header::CONTENT_TYPE, "application/zip".to_string()),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        zip_bytes,
    )
        .into_response())
}

/// Renders the Pro plugin license & purchase detail page (`/plugins/license/:slug`).
pub async fn plugin_license(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    let pages = load_nav_pages(&state.pool).await?;
    let plugin = sqlx::query_as::<_, PluginItem>(
        "SELECT id, name, slug, category, summary, version, is_free, price_label, doc_url, is_enabled FROM plugins WHERE slug = ? LIMIT 1",
    )
    .bind(&slug)
    .fetch_optional(&state.pool)
    .await?;

    let Some(plugin) = plugin else {
        return Ok((
            StatusCode::NOT_FOUND,
            Html("<h1>404 - Plugin tidak ditemukan</h1>"),
        )
            .into_response());
    };

    Ok(PluginLicenseTemplate {
        site_name: "Ovideas",
        meta_description: format!("Lisensi Resmi {}", plugin.name),
        pages,
        plugin,
        is_static: false,
    }
    .into_response())
}

/// Renders the self-hosted Ovideas download & installation page (`/download`).
pub async fn download_page(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let pages = load_nav_pages(&state.pool).await?;

    Ok(DownloadTemplate {
        site_name: "Ovideas",
        meta_description: "Unduh Ovideas CMS (Rust + SQLite) dan instal di server Anda sendiri dalam hitungan menit.".to_string(),
        pages,
        is_static: false,
    })
}

/// Renders an individual published post by its URL slug.
pub async fn post_detail(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    render_entry(&state.pool, &slug, "post").await
}

/// Renders an individual published static page by its URL slug.
pub async fn page_detail(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    render_entry(&state.pool, &slug, "page").await
}

async fn render_entry(
    pool: &SqlitePool,
    slug: &str,
    expected_type: &str,
) -> Result<Response, AppError> {
    let pages = load_nav_pages(pool).await?;
    let post = sqlx::query_as::<_, PostDetail>(
        r#"
        SELECT
            p.id,
            p.title,
            p.slug,
            p.excerpt,
            p.seo_description,
            p.content,
            p.post_type,
            p.published_at,
            c.name AS category_name,
            c.slug AS category_slug,
            u.username AS author_name
        FROM posts p
        JOIN users u ON u.id = p.author_id
        LEFT JOIN categories c ON c.id = p.category_id
        WHERE p.slug = ? AND p.status = 'published' AND p.post_type = ?
        LIMIT 1
        "#,
    )
    .bind(slug)
    .bind(expected_type)
    .fetch_optional(pool)
    .await?;

    match post {
        Some(post) => {
            let tags = sqlx::query_as::<_, TagItem>(
                r#"
                SELECT t.id, t.name, t.slug
                FROM tags t
                JOIN post_tags pt ON pt.tag_id = t.id
                WHERE pt.post_id = ?
                ORDER BY t.name ASC
                "#,
            )
            .bind(post.id)
            .fetch_all(pool)
            .await?;

            let meta_description = if !post.seo_description.is_empty() {
                post.seo_description.clone()
            } else {
                post.excerpt.clone()
            };

            Ok(PostTemplate {
                site_name: "Ovideas",
                meta_description,
                pages,
                post,
                tags,
                is_static: false,
            }
            .into_response())
        }
        None => Ok((
            StatusCode::NOT_FOUND,
            Html("<h1>404 - Halaman tidak ditemukan</h1>"),
        )
            .into_response()),
    }
}

/// Renders published posts filtered by category slug.
pub async fn category_archive(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    let pages = load_nav_pages(&state.pool).await?;
    let categories = load_categories(&state.pool).await?;
    let category = sqlx::query_as::<_, CategoryItem>(
        "SELECT id, name, slug, description FROM categories WHERE slug = ? LIMIT 1",
    )
    .bind(&slug)
    .fetch_optional(&state.pool)
    .await?;

    let Some(category) = category else {
        return Ok((
            StatusCode::NOT_FOUND,
            Html("<h1>404 - Kategori tidak ditemukan</h1>"),
        )
            .into_response());
    };

    let posts = sqlx::query_as::<_, PostSummary>(
        r#"
        SELECT
            p.id,
            p.title,
            p.slug,
            p.excerpt,
            p.published_at,
            c.name AS category_name,
            c.slug AS category_slug,
            u.username AS author_name
        FROM posts p
        JOIN users u ON u.id = p.author_id
        LEFT JOIN categories c ON c.id = p.category_id
        WHERE p.status = 'published' AND p.post_type = 'post' AND c.id = ?
        ORDER BY p.published_at DESC, p.id DESC
        "#,
    )
    .bind(category.id)
    .fetch_all(&state.pool)
    .await?;

    let meta_description = if category.description.is_empty() {
        format!("Arsip artikel kategori {}", category.name)
    } else {
        category.description.clone()
    };

    Ok(CategoryTemplate {
        site_name: "Ovideas",
        meta_description,
        pages,
        categories,
        category,
        posts,
        is_static: false,
    }
    .into_response())
}

/// Builds XML sitemap string (shared by live route and static exporter).
pub fn build_sitemap_xml(site_url: &str, entries: &[SitemapEntry], categories: &[CategoryItem]) -> String {
    let base = site_url.trim_end_matches('/');
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    xml.push_str(&format!("  <url><loc>{}/</loc></url>\n", base));
    xml.push_str(&format!("  <url><loc>{}/templates</loc></url>\n", base));
    xml.push_str(&format!("  <url><loc>{}/plugins</loc></url>\n", base));
    xml.push_str(&format!("  <url><loc>{}/download</loc></url>\n", base));

    for cat in categories {
        xml.push_str(&format!("  <url><loc>{}/category/{}</loc></url>\n", base, cat.slug));
    }

    for item in entries {
        let prefix = if item.post_type == "page" { "page" } else { "post" };
        xml.push_str(&format!(
            "  <url><loc>{}/{}/{}</loc><lastmod>{}</lastmod></url>\n",
            base,
            prefix,
            item.slug,
            item.updated_at.replace(' ', "T")
        ));
    }

    xml.push_str("</urlset>\n");
    xml
}

/// Builds RSS 2.0 feed XML string (shared by live route and static exporter).
pub fn build_rss_xml(site_url: &str, entries: &[SitemapEntry]) -> String {
    let base = site_url.trim_end_matches('/');
    let mut rss = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    rss.push_str("<rss version=\"2.0\">\n<channel>\n");
    rss.push_str("  <title>Ovideas</title>\n");
    rss.push_str(&format!("  <link>{}/</link>\n", base));
    rss.push_str("  <description>Portal CMS cepat dan ringan berbasis Rust dan SQLite.</description>\n");

    for item in entries.iter().filter(|e| e.post_type == "post") {
        let link = format!("{}/post/{}", base, item.slug);
        rss.push_str("  <item>\n");
        rss.push_str(&format!("    <title>{}</title>\n", escape_xml(&item.title)));
        rss.push_str(&format!("    <link>{}</link>\n", link));
        rss.push_str(&format!("    <guid>{}</guid>\n", link));
        rss.push_str(&format!("    <description>{}</description>\n", escape_xml(&item.excerpt)));
        rss.push_str("  </item>\n");
    }

    rss.push_str("</channel>\n</rss>\n");
    rss
}

fn escape_xml(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Serves `/sitemap.xml` dynamically.
pub async fn sitemap_xml(State(state): State<AppState>) -> Result<Response, AppError> {
    let entries = load_sitemap_entries(&state.pool).await?;
    let categories = load_categories(&state.pool).await?;
    let body = build_sitemap_xml(&state.site_url, &entries, &categories);
    Ok(([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], body).into_response())
}

/// Serves `/feed.xml` RSS 2.0 feed dynamically.
pub async fn feed_xml(State(state): State<AppState>) -> Result<Response, AppError> {
    let entries = load_sitemap_entries(&state.pool).await?;
    let body = build_rss_xml(&state.site_url, &entries);
    Ok(([(header::CONTENT_TYPE, "application/rss+xml; charset=utf-8")], body).into_response())
}

pub async fn load_sitemap_entries(pool: &SqlitePool) -> Result<Vec<SitemapEntry>, sqlx::Error> {
    sqlx::query_as::<_, SitemapEntry>(
        r#"
        SELECT title, slug, excerpt, post_type, updated_at
        FROM posts
        WHERE status = 'published'
        ORDER BY published_at DESC, id DESC
        "#,
    )
    .fetch_all(pool)
    .await
}

/// Unified error type converting database failures into HTTP 500 responses.
pub struct AppError(sqlx::Error);

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        Self(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        tracing::error!("Database error: {:?}", self.0);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Html("<h1>500 - Terjadi kesalahan pada server</h1>"),
        )
            .into_response()
    }
}
