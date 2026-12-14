use askama::Template;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    Json,
};
use serde::Serialize;
use sqlx::SqlitePool;

use crate::models::{PostDetail, PostSummary};

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub admin_password: String,
    pub session_token: String,
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    site_name: &'static str,
    posts: Vec<PostSummary>,
}

#[derive(Template)]
#[template(path = "post.html")]
struct PostTemplate {
    site_name: &'static str,
    post: PostDetail,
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

/// Renders the home page with the latest published posts.
pub async fn index(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let posts = sqlx::query_as::<_, PostSummary>(
        r#"
        SELECT
            p.id,
            p.title,
            p.slug,
            p.excerpt,
            p.published_at,
            c.name AS category_name,
            u.username AS author_name
        FROM posts p
        JOIN users u ON u.id = p.author_id
        LEFT JOIN categories c ON c.id = p.category_id
        WHERE p.status = 'published' AND p.post_type = 'post'
        ORDER BY p.published_at DESC, p.id DESC
        LIMIT 20
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(IndexTemplate {
        site_name: "Ovideas",
        posts,
    })
}

/// Renders an individual published post by its URL slug.
pub async fn post_detail(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    let post = sqlx::query_as::<_, PostDetail>(
        r#"
        SELECT
            p.id,
            p.title,
            p.slug,
            p.excerpt,
            p.content,
            p.published_at,
            c.name AS category_name,
            u.username AS author_name
        FROM posts p
        JOIN users u ON u.id = p.author_id
        LEFT JOIN categories c ON c.id = p.category_id
        WHERE p.slug = ? AND p.status = 'published'
        LIMIT 1
        "#,
    )
    .bind(&slug)
    .fetch_optional(&state.pool)
    .await?;

    match post {
        Some(post) => Ok(PostTemplate {
            site_name: "Ovideas",
            post,
        }
        .into_response()),
        None => Ok((StatusCode::NOT_FOUND, Html("<h1>404 - Artikel tidak ditemukan</h1>")).into_response()),
    }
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
