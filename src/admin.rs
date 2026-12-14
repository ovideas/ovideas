use askama::Template;
use axum::{
    extract::{Form, Multipart, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
};
use serde::Deserialize;
use sqlx::{Row, SqlitePool};
use std::{fs, path::Path as FsPath};

use crate::{
    exporter,
    models::{AdminPostRow, CategoryItem, EditablePost, PageLink, PluginItem, ThemeItem},
    routes::{load_nav_pages, load_plugins, load_themes, AppError, AppState},
    themes,
};

const SESSION_COOKIE_NAME: &str = "ovideas_session";

#[derive(Template)]
#[template(path = "admin_login.html")]
struct LoginTemplate {
    site_name: &'static str,
    meta_description: String,
    pages: Vec<PageLink>,
    is_static: bool,
    error: Option<String>,
}

#[derive(Template)]
#[template(path = "admin_dashboard.html")]
struct DashboardTemplate {
    site_name: &'static str,
    meta_description: String,
    pages: Vec<PageLink>,
    is_static: bool,
    posts: Vec<AdminPostRow>,
    notice: Option<String>,
}

#[derive(Template)]
#[template(path = "admin_post_form.html")]
struct PostFormTemplate {
    site_name: &'static str,
    meta_description: String,
    pages: Vec<PageLink>,
    is_static: bool,
    form_title: &'static str,
    action_url: String,
    post: EditablePost,
    tags_csv: String,
    categories: Vec<CategoryItem>,
    error: Option<String>,
}

#[derive(Template)]
#[template(path = "admin_categories.html")]
struct CategoriesTemplate {
    site_name: &'static str,
    meta_description: String,
    pages: Vec<PageLink>,
    is_static: bool,
    categories: Vec<CategoryItem>,
    error: Option<String>,
}

#[derive(Template)]
#[template(path = "admin_themes.html")]
struct AdminThemesTemplate {
    site_name: &'static str,
    meta_description: String,
    pages: Vec<PageLink>,
    is_static: bool,
    themes: Vec<ThemeItem>,
    active_theme: String,
    notice: Option<String>,
    error: Option<String>,
}

#[derive(Template)]
#[template(path = "admin_plugins.html")]
struct AdminPluginsTemplate {
    site_name: &'static str,
    meta_description: String,
    pages: Vec<PageLink>,
    is_static: bool,
    plugins: Vec<PluginItem>,
    notice: Option<String>,
    error: Option<String>,
}

#[derive(Deserialize)]
pub struct LoginForm {
    pub password: String,
}

#[derive(Deserialize)]
pub struct DashboardQuery {
    pub exported: Option<String>,
}

#[derive(Deserialize)]
pub struct PostForm {
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub seo_description: String,
    pub content: String,
    pub status: String,
    pub post_type: String,
    pub category_id: Option<String>,
    pub tags: String,
}

#[derive(Deserialize)]
pub struct CategoryForm {
    pub name: String,
    pub slug: String,
    pub description: String,
}

impl PostFormTemplate {
    fn is_selected(&self, category_id: &i64) -> bool {
        self.post.category_id == Some(*category_id)
    }
}

fn is_authenticated(headers: &HeaderMap, expected_token: &str) -> bool {
    let Some(cookie_header) = headers.get(header::COOKIE).and_then(|v| v.to_str().ok()) else {
        return false;
    };

    cookie_header.split(';').any(|pair| {
        let mut parts = pair.trim().splitn(2, '=');
        matches!(
            (parts.next(), parts.next()),
            (Some(name), Some(val)) if name == SESSION_COOKIE_NAME && val == expected_token
        )
    })
}

pub fn slugify(raw: &str) -> String {
    let mut slug = String::with_capacity(raw.len());
    let mut prev_dash = false;

    for ch in raw.chars().flat_map(|c| c.to_lowercase()) {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }

    while slug.ends_with('-') {
        slug.pop();
    }

    if slug.is_empty() {
        "untitled".to_string()
    } else {
        slug
    }
}

fn parse_category_id(raw: &Option<String>) -> Option<i64> {
    raw.as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse::<i64>().ok())
}

fn normalize_status(raw: &str) -> &'static str {
    match raw.trim() {
        "published" => "published",
        "scheduled" => "scheduled",
        "trash" => "trash",
        _ => "draft",
    }
}

fn normalize_post_type(raw: &str) -> &'static str {
    match raw.trim() {
        "page" => "page",
        _ => "post",
    }
}

async fn sync_post_tags(pool: &SqlitePool, post_id: i64, tags_csv: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM post_tags WHERE post_id = ?")
        .bind(post_id)
        .execute(pool)
        .await?;

    for raw_tag in tags_csv.split(',') {
        let name = raw_tag.trim();
        if name.is_empty() {
            continue;
        }
        let tag_slug = slugify(name);

        sqlx::query("INSERT OR IGNORE INTO tags (name, slug) VALUES (?, ?)")
            .bind(name)
            .bind(&tag_slug)
            .execute(pool)
            .await?;

        let row = sqlx::query("SELECT id FROM tags WHERE slug = ? LIMIT 1")
            .bind(&tag_slug)
            .fetch_one(pool)
            .await?;
        let tag_id: i64 = row.get("id");

        sqlx::query("INSERT OR IGNORE INTO post_tags (post_id, tag_id) VALUES (?, ?)")
            .bind(post_id)
            .bind(tag_id)
            .execute(pool)
            .await?;
    }

    Ok(())
}

/// Renders the admin login page.
pub async fn login_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin").into_response());
    }

    let pages = load_nav_pages(&state.pool).await?;
    Ok(LoginTemplate {
        site_name: "Ovideas",
        meta_description: "Admin login Ovideas".to_string(),
        pages,
        is_static: false,
        error: None,
    }
    .into_response())
}

/// Validates the admin password and sets an HttpOnly session cookie.
pub async fn login_submit(
    State(state): State<AppState>,
    Form(form): Form<LoginForm>,
) -> Result<Response, AppError> {
    if form.password != state.admin_password {
        let pages = load_nav_pages(&state.pool).await?;
        return Ok((
            StatusCode::UNAUTHORIZED,
            LoginTemplate {
                site_name: "Ovideas",
                meta_description: "Admin login Ovideas".to_string(),
                pages,
                is_static: false,
                error: Some("Password admin salah.".to_string()),
            },
        )
            .into_response());
    }

    let cookie = format!(
        "{}={}; HttpOnly; SameSite=Lax; Path=/",
        SESSION_COOKIE_NAME, state.session_token
    );

    Ok(([(header::SET_COOKIE, cookie)], Redirect::to("/admin")).into_response())
}

/// Clears the admin session cookie.
pub async fn logout() -> Response {
    let cookie = format!(
        "{}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0",
        SESSION_COOKIE_NAME
    );
    ([(header::SET_COOKIE, cookie)], Redirect::to("/")).into_response()
}

/// Renders the admin dashboard listing all posts and pages.
pub async fn dashboard(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<DashboardQuery>,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let pages = load_nav_pages(&state.pool).await?;
    let posts = sqlx::query_as::<_, AdminPostRow>(
        r#"
        SELECT
            p.id,
            p.title,
            p.slug,
            p.status,
            p.post_type,
            c.name AS category_name,
            p.updated_at
        FROM posts p
        LEFT JOIN categories c ON c.id = p.category_id
        ORDER BY p.updated_at DESC, p.id DESC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    let notice = query.exported.map(|count| {
        format!(
            "Situs statis berhasil diekspor ke folder ./dist ({} file). Siap di-push ke ovideas.github.io!",
            count
        )
    });

    Ok(DashboardTemplate {
        site_name: "Ovideas",
        meta_description: "Dashboard Admin Ovideas".to_string(),
        pages,
        is_static: false,
        posts,
        notice,
    }
    .into_response())
}

/// Triggers static site export to `./dist` for GitHub Pages (`ovideas.github.io`).
pub async fn export_static(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let count = exporter::export_site(&state.pool, &state.site_url, "dist")
        .await
        .map_err(|e| {
            tracing::error!("Static export failed: {:?}", e);
            sqlx::Error::Protocol(format!("Static export failed: {}", e))
        })?;

    Ok(Redirect::to(&format!("/admin?exported={}", count)).into_response())
}

/// Renders the form to create a new post or page.
pub async fn new_post_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let pages = load_nav_pages(&state.pool).await?;
    let categories = sqlx::query_as::<_, CategoryItem>(
        "SELECT id, name, slug, description FROM categories ORDER BY name ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(PostFormTemplate {
        site_name: "Ovideas",
        meta_description: "Tulis Artikel Baru".to_string(),
        pages,
        is_static: false,
        form_title: "Tulis Konten Baru",
        action_url: "/admin/posts/new".to_string(),
        post: EditablePost {
            id: 0,
            title: String::new(),
            slug: String::new(),
            excerpt: String::new(),
            seo_description: String::new(),
            content: String::new(),
            status: "draft".to_string(),
            post_type: "post".to_string(),
            category_id: Some(1),
        },
        tags_csv: String::new(),
        categories,
        error: None,
    }
    .into_response())
}

/// Creates a new post or page in SQLite.
pub async fn create_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<PostForm>,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let title = form.title.trim().to_string();
    let slug = if form.slug.trim().is_empty() {
        slugify(&title)
    } else {
        slugify(&form.slug)
    };
    let status = normalize_status(&form.status);
    let post_type = normalize_post_type(&form.post_type);
    let category_id = if post_type == "page" {
        None
    } else {
        parse_category_id(&form.category_id)
    };

    let published_at_expr = if status == "published" {
        Some("now")
    } else {
        None
    };

    let result = sqlx::query(
        r#"
        INSERT INTO posts (title, slug, excerpt, seo_description, content, status, post_type, author_id, category_id, published_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, 1, ?, CASE WHEN ? IS NOT NULL THEN datetime('now') ELSE NULL END, datetime('now'))
        "#,
    )
    .bind(&title)
    .bind(&slug)
    .bind(form.excerpt.trim())
    .bind(form.seo_description.trim())
    .bind(form.content.trim())
    .bind(status)
    .bind(post_type)
    .bind(category_id)
    .bind(published_at_expr)
    .execute(&state.pool)
    .await;

    match result {
        Ok(res) => {
            let post_id = res.last_insert_rowid();
            sync_post_tags(&state.pool, post_id, &form.tags).await?;
            Ok(Redirect::to("/admin").into_response())
        }
        Err(sqlx::Error::Database(db_err)) if db_err.is_unique_violation() => {
            let pages = load_nav_pages(&state.pool).await?;
            let categories = sqlx::query_as::<_, CategoryItem>(
                "SELECT id, name, slug, description FROM categories ORDER BY name ASC",
            )
            .fetch_all(&state.pool)
            .await?;

            Ok((
                StatusCode::BAD_REQUEST,
                PostFormTemplate {
                    site_name: "Ovideas",
                    meta_description: "Tulis Konten Baru".to_string(),
                    pages,
                    is_static: false,
                    form_title: "Tulis Konten Baru",
                    action_url: "/admin/posts/new".to_string(),
                    post: EditablePost {
                        id: 0,
                        title,
                        slug,
                        excerpt: form.excerpt,
                        seo_description: form.seo_description,
                        content: form.content,
                        status: status.to_string(),
                        post_type: post_type.to_string(),
                        category_id,
                    },
                    tags_csv: form.tags,
                    categories,
                    error: Some("Slug sudah dipakai konten lain. Gunakan slug berbeda.".to_string()),
                },
            )
                .into_response())
        }
        Err(e) => Err(e.into()),
    }
}

/// Renders the form to edit an existing post or page.
pub async fn edit_post_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let post = sqlx::query_as::<_, EditablePost>(
        "SELECT id, title, slug, excerpt, seo_description, content, status, post_type, category_id FROM posts WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?;

    let Some(post) = post else {
        return Ok(Redirect::to("/admin").into_response());
    };

    let tag_rows = sqlx::query(
        r#"
        SELECT t.name
        FROM tags t
        JOIN post_tags pt ON pt.tag_id = t.id
        WHERE pt.post_id = ?
        ORDER BY t.name ASC
        "#,
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;

    let tags_csv = tag_rows
        .iter()
        .filter_map(|r| r.try_get::<String, _>("name").ok())
        .collect::<Vec<_>>()
        .join(", ");

    let pages = load_nav_pages(&state.pool).await?;
    let categories = sqlx::query_as::<_, CategoryItem>(
        "SELECT id, name, slug, description FROM categories ORDER BY name ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(PostFormTemplate {
        site_name: "Ovideas",
        meta_description: "Edit Konten".to_string(),
        pages,
        is_static: false,
        form_title: "Edit Konten",
        action_url: format!("/admin/posts/{}/edit", id),
        post,
        tags_csv,
        categories,
        error: None,
    }
    .into_response())
}

/// Updates an existing post or page in SQLite.
pub async fn update_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Form(form): Form<PostForm>,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let title = form.title.trim().to_string();
    let slug = if form.slug.trim().is_empty() {
        slugify(&title)
    } else {
        slugify(&form.slug)
    };
    let status = normalize_status(&form.status);
    let post_type = normalize_post_type(&form.post_type);
    let category_id = if post_type == "page" {
        None
    } else {
        parse_category_id(&form.category_id)
    };

    sqlx::query(
        r#"
        UPDATE posts
        SET
            title = ?,
            slug = ?,
            excerpt = ?,
            seo_description = ?,
            content = ?,
            status = ?,
            post_type = ?,
            category_id = ?,
            published_at = CASE
                WHEN ? = 'published' AND published_at IS NULL THEN datetime('now')
                ELSE published_at
            END,
            updated_at = datetime('now')
        WHERE id = ?
        "#,
    )
    .bind(&title)
    .bind(&slug)
    .bind(form.excerpt.trim())
    .bind(form.seo_description.trim())
    .bind(form.content.trim())
    .bind(status)
    .bind(post_type)
    .bind(category_id)
    .bind(status)
    .bind(id)
    .execute(&state.pool)
    .await?;

    sync_post_tags(&state.pool, id, &form.tags).await?;

    Ok(Redirect::to("/admin").into_response())
}

/// Deletes a post by ID.
pub async fn delete_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    sqlx::query("DELETE FROM posts WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?;

    Ok(Redirect::to("/admin").into_response())
}

/// Lists and manages categories in `/admin/categories`.
pub async fn categories_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let pages = load_nav_pages(&state.pool).await?;
    let categories = sqlx::query_as::<_, CategoryItem>(
        "SELECT id, name, slug, description FROM categories ORDER BY name ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(CategoriesTemplate {
        site_name: "Ovideas",
        meta_description: "Kelola Kategori Ovideas".to_string(),
        pages,
        is_static: false,
        categories,
        error: None,
    }
    .into_response())
}

/// Creates a new category.
pub async fn create_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<CategoryForm>,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let name = form.name.trim().to_string();
    let slug = if form.slug.trim().is_empty() {
        slugify(&name)
    } else {
        slugify(&form.slug)
    };

    let res = sqlx::query("INSERT INTO categories (name, slug, description) VALUES (?, ?, ?)")
        .bind(&name)
        .bind(&slug)
        .bind(form.description.trim())
        .execute(&state.pool)
        .await;

    match res {
        Ok(_) => Ok(Redirect::to("/admin/categories").into_response()),
        Err(sqlx::Error::Database(db_err)) if db_err.is_unique_violation() => {
            let pages = load_nav_pages(&state.pool).await?;
            let categories = sqlx::query_as::<_, CategoryItem>(
                "SELECT id, name, slug, description FROM categories ORDER BY name ASC",
            )
            .fetch_all(&state.pool)
            .await?;

            Ok((
                StatusCode::BAD_REQUEST,
                CategoriesTemplate {
                    site_name: "Ovideas",
                    meta_description: "Kelola Kategori Ovideas".to_string(),
                    pages,
                    is_static: false,
                    categories,
                    error: Some("Nama atau slug kategori sudah ada.".to_string()),
                },
            )
                .into_response())
        }
        Err(e) => Err(e.into()),
    }
}

/// Deletes a category by ID.
pub async fn delete_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    sqlx::query("DELETE FROM categories WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?;

    Ok(Redirect::to("/admin/categories").into_response())
}

/// Renders the Appearance -> Themes manager in `/admin/themes`.
pub async fn themes_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let pages = load_nav_pages(&state.pool).await?;
    let themes = load_themes(&state.pool).await?;
    let active_row = sqlx::query("SELECT value FROM settings WHERE key = 'active_theme' LIMIT 1")
        .fetch_optional(&state.pool)
        .await?;
    let active_theme = active_row
        .and_then(|r| r.try_get::<String, _>("value").ok())
        .unwrap_or_else(|| "default".to_string());

    Ok(AdminThemesTemplate {
        site_name: "Ovideas",
        meta_description: "Kelola Tema Ovideas".to_string(),
        pages,
        is_static: false,
        themes,
        active_theme,
        notice: None,
        error: None,
    }
    .into_response())
}

/// Imports a `.zip` theme package into `installed_themes/` and registers it in SQLite.
pub async fn import_theme(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let mut pkg_name = String::new();
    let mut pkg_category = "Custom".to_string();
    let mut zip_bytes: Option<Vec<u8>> = None;
    let mut filename_stem = String::new();

    while let Ok(Some(field)) = multipart.next_field().await {
        match field.name() {
            Some("name") => {
                pkg_name = field.text().await.unwrap_or_default().trim().to_string();
            }
            Some("category") => {
                let c = field.text().await.unwrap_or_default().trim().to_string();
                if !c.is_empty() {
                    pkg_category = c;
                }
            }
            Some("package") => {
                if let Some(fname) = field.file_name() {
                    filename_stem = fname.trim_end_matches(".zip").to_string();
                }
                if let Ok(bytes) = field.bytes().await {
                    zip_bytes = Some(bytes.to_vec());
                }
            }
            _ => {}
        }
    }

    let Some(bytes) = zip_bytes.filter(|b| themes::is_valid_zip(b)) else {
        let pages = load_nav_pages(&state.pool).await?;
        let themes = load_themes(&state.pool).await?;
        let active_theme = "default".to_string();
        return Ok((
            StatusCode::BAD_REQUEST,
            AdminThemesTemplate {
                site_name: "Ovideas",
                meta_description: "Kelola Tema Ovideas".to_string(),
                pages,
                is_static: false,
                themes,
                active_theme,
                notice: None,
                error: Some("File tidak valid. Unggah arsip .zip template yang sah.".to_string()),
            },
        )
            .into_response());
    };

    if pkg_name.is_empty() {
        pkg_name = if filename_stem.is_empty() {
            "Imported Theme".to_string()
        } else {
            filename_stem.clone()
        };
    }
    let slug = slugify(&pkg_name);

    let _ = fs::create_dir_all("installed_themes");
    let dest = FsPath::new("installed_themes").join(format!("{}.zip", slug));
    let _ = fs::write(dest, &bytes);

    sqlx::query(
        r#"
        INSERT OR IGNORE INTO themes (name, slug, category, summary, features, is_free, price_label, version)
        VALUES (?, ?, ?, 'Template hasil import (.zip) oleh administrator.', 'Diimport dari paket .zip|Siap diaktifkan', 1, 'Imported', '1.0.0')
        "#,
    )
    .bind(&pkg_name)
    .bind(&slug)
    .bind(&pkg_category)
    .execute(&state.pool)
    .await?;

    Ok(Redirect::to("/admin/themes").into_response())
}

/// Renders the Plugins manager (`/admin/plugins`).
pub async fn plugins_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let pages = load_nav_pages(&state.pool).await?;
    let plugins = load_plugins(&state.pool).await?;

    Ok(AdminPluginsTemplate {
        site_name: "Ovideas",
        meta_description: "Kelola & Import Plugin Ovideas".to_string(),
        pages,
        is_static: false,
        plugins,
        notice: None,
        error: None,
    }
    .into_response())
}

/// Imports a `.zip` plugin package into `installed_plugins/` and registers it in SQLite.
pub async fn import_plugin(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let mut pkg_name = String::new();
    let mut pkg_category = "Extension".to_string();
    let mut zip_bytes: Option<Vec<u8>> = None;
    let mut filename_stem = String::new();

    while let Ok(Some(field)) = multipart.next_field().await {
        match field.name() {
            Some("name") => {
                pkg_name = field.text().await.unwrap_or_default().trim().to_string();
            }
            Some("category") => {
                let c = field.text().await.unwrap_or_default().trim().to_string();
                if !c.is_empty() {
                    pkg_category = c;
                }
            }
            Some("package") => {
                if let Some(fname) = field.file_name() {
                    filename_stem = fname.trim_end_matches(".zip").to_string();
                }
                if let Ok(bytes) = field.bytes().await {
                    zip_bytes = Some(bytes.to_vec());
                }
            }
            _ => {}
        }
    }

    let Some(bytes) = zip_bytes.filter(|b| themes::is_valid_zip(b)) else {
        let pages = load_nav_pages(&state.pool).await?;
        let plugins = load_plugins(&state.pool).await?;
        return Ok((
            StatusCode::BAD_REQUEST,
            AdminPluginsTemplate {
                site_name: "Ovideas",
                meta_description: "Kelola & Import Plugin Ovideas".to_string(),
                pages,
                is_static: false,
                plugins,
                notice: None,
                error: Some("File tidak valid. Unggah arsip .zip plugin yang sah.".to_string()),
            },
        )
            .into_response());
    };

    if pkg_name.is_empty() {
        pkg_name = if filename_stem.is_empty() {
            "Imported Plugin".to_string()
        } else {
            filename_stem.clone()
        };
    }
    let slug = slugify(&pkg_name);

    let _ = fs::create_dir_all("installed_plugins");
    let dest = FsPath::new("installed_plugins").join(format!("{}.zip", slug));
    let _ = fs::write(dest, &bytes);

    sqlx::query(
        r#"
        INSERT OR IGNORE INTO plugins (name, slug, category, summary, version, is_free, price_label, doc_url, is_enabled)
        VALUES (?, ?, ?, 'Plugin hasil import (.zip) oleh administrator.', '1.0.0', 1, 'Imported', '/plugins', 1)
        "#,
    )
    .bind(&pkg_name)
    .bind(&slug)
    .bind(&pkg_category)
    .execute(&state.pool)
    .await?;

    Ok(Redirect::to("/admin/plugins").into_response())
}

/// Toggles a plugin's active status (`is_enabled`).
pub async fn toggle_plugin(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    sqlx::query("UPDATE plugins SET is_enabled = CASE WHEN is_enabled = 1 THEN 0 ELSE 1 END WHERE slug = ?")
        .bind(&slug)
        .execute(&state.pool)
        .await?;

    Ok(Redirect::to("/admin/plugins").into_response())
}

/// Activates a theme in SQLite `settings`.
pub async fn activate_theme(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    sqlx::query("INSERT OR REPLACE INTO settings (key, value) VALUES ('active_theme', ?)")
        .bind(&slug)
        .execute(&state.pool)
        .await?;

    Ok(Redirect::to("/admin/themes").into_response())
}
