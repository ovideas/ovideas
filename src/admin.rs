use askama::Template;
use axum::{
    extract::{Form, Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
};
use serde::Deserialize;

use crate::{
    models::{AdminPostRow, CategoryOption, EditablePost},
    routes::{AppError, AppState},
};

const SESSION_COOKIE_NAME: &str = "ovideas_session";

#[derive(Template)]
#[template(path = "admin_login.html")]
struct LoginTemplate {
    site_name: &'static str,
    error: Option<String>,
}

#[derive(Template)]
#[template(path = "admin_dashboard.html")]
struct DashboardTemplate {
    site_name: &'static str,
    posts: Vec<AdminPostRow>,
}

#[derive(Template)]
#[template(path = "admin_post_form.html")]
struct PostFormTemplate {
    site_name: &'static str,
    form_title: &'static str,
    action_url: String,
    post: EditablePost,
    categories: Vec<CategoryOption>,
    error: Option<String>,
}

impl PostFormTemplate {
    fn is_selected(&self, category_id: &i64) -> bool {
        self.post.category_id == Some(*category_id)
    }
}

#[derive(Deserialize)]
pub struct LoginForm {
    pub password: String,
}

#[derive(Deserialize)]
pub struct PostForm {
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub content: String,
    pub status: String,
    pub category_id: Option<String>,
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

fn slugify(raw: &str) -> String {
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

/// Renders the admin login page.
pub async fn login_page(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if is_authenticated(&headers, &state.session_token) {
        return Redirect::to("/admin").into_response();
    }

    LoginTemplate {
        site_name: "Ovideas",
        error: None,
    }
    .into_response()
}

/// Validates the admin password and sets an HttpOnly session cookie.
pub async fn login_submit(
    State(state): State<AppState>,
    Form(form): Form<LoginForm>,
) -> Response {
    if form.password != state.admin_password {
        return (
            StatusCode::UNAUTHORIZED,
            LoginTemplate {
                site_name: "Ovideas",
                error: Some("Password admin salah.".to_string()),
            },
        )
            .into_response();
    }

    let cookie = format!(
        "{}={}; HttpOnly; SameSite=Lax; Path=/",
        SESSION_COOKIE_NAME, state.session_token
    );

    ([(header::SET_COOKIE, cookie)], Redirect::to("/admin")).into_response()
}

/// Clears the admin session cookie.
pub async fn logout() -> Response {
    let cookie = format!(
        "{}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0",
        SESSION_COOKIE_NAME
    );
    ([(header::SET_COOKIE, cookie)], Redirect::to("/")).into_response()
}

/// Renders the admin dashboard listing all posts.
pub async fn dashboard(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let posts = sqlx::query_as::<_, AdminPostRow>(
        r#"
        SELECT
            p.id,
            p.title,
            p.slug,
            p.status,
            c.name AS category_name,
            p.updated_at
        FROM posts p
        LEFT JOIN categories c ON c.id = p.category_id
        ORDER BY p.updated_at DESC, p.id DESC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(DashboardTemplate {
        site_name: "Ovideas",
        posts,
    }
    .into_response())
}

/// Renders the form to create a new post.
pub async fn new_post_page(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let categories = sqlx::query_as::<_, CategoryOption>(
        "SELECT id, name FROM categories ORDER BY name ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(PostFormTemplate {
        site_name: "Ovideas",
        form_title: "Tulis Artikel Baru",
        action_url: "/admin/posts/new".to_string(),
        post: EditablePost {
            id: 0,
            title: String::new(),
            slug: String::new(),
            excerpt: String::new(),
            content: String::new(),
            status: "draft".to_string(),
            category_id: Some(1),
        },
        categories,
        error: None,
    }
    .into_response())
}

/// Creates a new post in SQLite.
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
    let category_id = parse_category_id(&form.category_id);

    let published_at_expr = if status == "published" {
        Some("now")
    } else {
        None
    };

    let result = sqlx::query(
        r#"
        INSERT INTO posts (title, slug, excerpt, content, status, post_type, author_id, category_id, published_at, updated_at)
        VALUES (?, ?, ?, ?, ?, 'post', 1, ?, CASE WHEN ? IS NOT NULL THEN datetime('now') ELSE NULL END, datetime('now'))
        "#,
    )
    .bind(&title)
    .bind(&slug)
    .bind(form.excerpt.trim())
    .bind(form.content.trim())
    .bind(status)
    .bind(category_id)
    .bind(published_at_expr)
    .execute(&state.pool)
    .await;

    match result {
        Ok(_) => Ok(Redirect::to("/admin").into_response()),
        Err(sqlx::Error::Database(db_err)) if db_err.is_unique_violation() => {
            let categories = sqlx::query_as::<_, CategoryOption>(
                "SELECT id, name FROM categories ORDER BY name ASC",
            )
            .fetch_all(&state.pool)
            .await?;

            Ok((
                StatusCode::BAD_REQUEST,
                PostFormTemplate {
                    site_name: "Ovideas",
                    form_title: "Tulis Artikel Baru",
                    action_url: "/admin/posts/new".to_string(),
                    post: EditablePost {
                        id: 0,
                        title,
                        slug,
                        excerpt: form.excerpt,
                        content: form.content,
                        status: status.to_string(),
                        category_id,
                    },
                    categories,
                    error: Some("Slug sudah dipakai artikel lain. Gunakan slug berbeda.".to_string()),
                },
            )
                .into_response())
        }
        Err(e) => Err(e.into()),
    }
}

/// Renders the form to edit an existing post.
pub async fn edit_post_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    if !is_authenticated(&headers, &state.session_token) {
        return Ok(Redirect::to("/admin/login").into_response());
    }

    let post = sqlx::query_as::<_, EditablePost>(
        "SELECT id, title, slug, excerpt, content, status, category_id FROM posts WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?;

    let Some(post) = post else {
        return Ok(Redirect::to("/admin").into_response());
    };

    let categories = sqlx::query_as::<_, CategoryOption>(
        "SELECT id, name FROM categories ORDER BY name ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(PostFormTemplate {
        site_name: "Ovideas",
        form_title: "Edit Artikel",
        action_url: format!("/admin/posts/{}/edit", id),
        post,
        categories,
        error: None,
    }
    .into_response())
}

/// Updates an existing post in SQLite.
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
    let category_id = parse_category_id(&form.category_id);

    sqlx::query(
        r#"
        UPDATE posts
        SET
            title = ?,
            slug = ?,
            excerpt = ?,
            content = ?,
            status = ?,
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
    .bind(form.content.trim())
    .bind(status)
    .bind(category_id)
    .bind(status)
    .bind(id)
    .execute(&state.pool)
    .await?;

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
