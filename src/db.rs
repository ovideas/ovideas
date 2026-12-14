use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};

/// Initializes the SQLite connection pool and runs embedded migrations.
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

    Ok(pool)
}
