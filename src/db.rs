use sqlx::{sqlite::SqlitePoolOptions, Row, SqlitePool};

/// Initializes the SQLite connection pool and applies idempotent schema updates.
pub async fn init_pool(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    // Enable WAL mode for better concurrent read/write performance on SQLite.
    sqlx::query("PRAGMA journal_mode = WAL;")
        .execute(&pool)
        .await?;

    // Run idempotent schema initialization embedded at compile time
    // (avoids macOS AppleDouble `._*.sql` issues on external exFAT drives).
    sqlx::raw_sql(include_str!("../migrations/0001_init.sql"))
        .execute(&pool)
        .await?;

    ensure_column(&pool, "posts", "seo_description", "TEXT NOT NULL DEFAULT ''").await?;

    // Seed a default static page ("Tentang") if not present.
    sqlx::query(
        r#"
        INSERT OR IGNORE INTO posts (title, slug, excerpt, content, status, post_type, author_id, published_at)
        VALUES (
            'Tentang Ovideas',
            'tentang',
            'Mengenal Ovideas — CMS modern berbasis Rust dan SQLite.',
            '<p><strong>Ovideas</strong> adalah Content Management System (CMS) ringan yang dibangun dengan bahasa Rust, Axum, SQLite, dan Askama.</p><p>Anda dapat mengelola artikel, halaman statis, kategori, tag, serta mengekspor seluruh portal menjadi situs statis untuk di-hosting gratis di <code>ovideas.github.io</code>.</p>',
            'published',
            'page',
            1,
            datetime('now')
        )
        "#,
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}

async fn ensure_column(
    pool: &SqlitePool,
    table: &str,
    column: &str,
    definition: &str,
) -> Result<(), sqlx::Error> {
    let pragma = format!("PRAGMA table_info({});", table);
    let rows = sqlx::query(&pragma).fetch_all(pool).await?;
    let exists = rows
        .iter()
        .any(|row| row.try_get::<String, _>("name").ok().as_deref() == Some(column));

    if !exists {
        let alter = format!("ALTER TABLE {} ADD COLUMN {} {};", table, column, definition);
        sqlx::query(&alter).execute(pool).await?;
    }

    Ok(())
}
