mod admin;
mod db;
mod exporter;
mod models;
mod routes;
mod themes;

use std::net::SocketAddr;

use axum::{
    routing::{get, post},
    Router,
};
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::routes::AppState;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ovideas=debug,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://ovideas.db?mode=rwc".to_string());
    let server_addr = std::env::var("SERVER_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let admin_password = std::env::var("ADMIN_PASSWORD")
        .unwrap_or_else(|_| "admin123".to_string());
    let session_token = std::env::var("SESSION_SECRET")
        .unwrap_or_else(|_| "ovideas-dev-secret-change-me".to_string());
    let site_url = std::env::var("SITE_URL")
        .unwrap_or_else(|_| "https://ovideas.github.io".to_string());

    let pool = db::init_pool(&database_url)
        .await
        .expect("Failed to initialize SQLite database pool");

    let state = AppState {
        pool,
        admin_password,
        session_token,
        site_url,
    };

    let app = Router::new()
        .route("/", get(routes::index))
        .route("/templates", get(routes::templates_catalog))
        .route("/templates/preview/:slug", get(routes::template_preview))
        .route("/templates/download/:slug", get(routes::template_download))
        .route("/templates/license/:slug", get(routes::template_license))
        .route("/plugins", get(routes::plugins_catalog))
        .route("/plugins/download/:slug", get(routes::plugin_download))
        .route("/plugins/license/:slug", get(routes::plugin_license))
        .route("/download", get(routes::download_page))
        .route("/post/:slug", get(routes::post_detail))
        .route("/page/:slug", get(routes::page_detail))
        .route("/category/:slug", get(routes::category_archive))
        .route("/sitemap.xml", get(routes::sitemap_xml))
        .route("/feed.xml", get(routes::feed_xml))
        .route("/health", get(routes::health))
        .route("/admin", get(admin::dashboard))
        .route("/admin/login", get(admin::login_page).post(admin::login_submit))
        .route("/admin/logout", post(admin::logout))
        .route("/admin/export", post(admin::export_static))
        .route("/admin/categories", get(admin::categories_page).post(admin::create_category))
        .route("/admin/categories/:id/delete", post(admin::delete_category))
        .route("/admin/themes", get(admin::themes_page))
        .route("/admin/themes/import", post(admin::import_theme))
        .route("/admin/themes/:slug/activate", post(admin::activate_theme))
        .route("/admin/plugins", get(admin::plugins_page))
        .route("/admin/plugins/import", post(admin::import_plugin))
        .route("/admin/plugins/:slug/toggle", post(admin::toggle_plugin))
        .route("/admin/posts/new", get(admin::new_post_page).post(admin::create_post))
        .route("/admin/posts/:id/edit", get(admin::edit_post_page).post(admin::update_post))
        .route("/admin/posts/:id/delete", post(admin::delete_post))
        .nest_service("/static", ServeDir::new("static"))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr: SocketAddr = server_addr
        .parse()
        .expect("Invalid SERVER_ADDR format (expected IP:PORT)");

    tracing::info!("Ovideas listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(listener, app)
        .await
        .expect("Server exited unexpectedly");
}
