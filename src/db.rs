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
    ensure_column(&pool, "plugins", "is_enabled", "INTEGER NOT NULL DEFAULT 1").await?;

    // Themes & Plugins directory tables
    sqlx::raw_sql(
        r#"
        CREATE TABLE IF NOT EXISTS themes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            slug TEXT NOT NULL UNIQUE,
            category TEXT NOT NULL,
            summary TEXT NOT NULL,
            features TEXT NOT NULL,
            is_free INTEGER NOT NULL DEFAULT 1,
            price_label TEXT NOT NULL DEFAULT 'Gratis',
            version TEXT NOT NULL DEFAULT '1.0.0'
        );

        CREATE TABLE IF NOT EXISTS plugins (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            slug TEXT NOT NULL UNIQUE,
            category TEXT NOT NULL,
            summary TEXT NOT NULL,
            version TEXT NOT NULL DEFAULT '1.0.0',
            is_free INTEGER NOT NULL DEFAULT 1,
            price_label TEXT NOT NULL DEFAULT 'Gratis (Built-in)',
            doc_url TEXT NOT NULL DEFAULT '/download'
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        INSERT OR IGNORE INTO settings (key, value) VALUES ('active_theme', 'default');
        "#,
    )
    .execute(&pool)
    .await?;

    // Seed default static page ("Tentang") if not present.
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

    // Seed real starter themes (Free & Pro)
    sqlx::raw_sql(
        r#"
        INSERT OR IGNORE INTO themes (name, slug, category, summary, features, is_free, price_label, version) VALUES
        (
            'Ovideas University',
            'university',
            'University',
            'Template portal kampus, fakultas, program studi, berita akademik, dan informasi PMB.',
            'Hero Kampus & PMB|Daftar Fakultas & Prodi|Agenda & Pengumuman Akademik|Responsif & SEO-Ready',
            1,
            'Gratis (MIT)',
            '1.0.0'
        ),
        (
            'Ovideas News',
            'news',
            'News',
            'Template portal berita & media online berkecepatan tinggi dengan grid headline dan kategori.',
            'Headline Berita Utama|Grid Kategori & Tag|Sidebar Berita Populer|Kecepatan SSR < 5ms',
            1,
            'Gratis (MIT)',
            '1.0.0'
        ),
        (
            'Ovideas OJS Journal',
            'ojs',
            'OJS',
            'Template portal jurnal ilmiah ala OJS untuk penerbitan artikel riset, volume/issue, abstrak, dan DOI.',
            'Arsip Volume & Issue|Halaman Abstrak & Sitasi|Metadata Google Scholar|Alur Submit Naskah',
            0,
            'Rp 350.000 (Pro)',
            '1.0.0'
        ),
        (
            'Ovideas Commerce',
            'ecommerce',
            'E-Commerce',
            'Template toko online modern dengan etalase produk, filter kategori, dan keranjang belanja.',
            'Etalase Produk & Harga|Filter Kategori|Keranjang Belanja Interaktif|Checkout WhatsApp & API',
            0,
            'Rp 450.000 (Pro)',
            '1.0.0'
        );

        INSERT OR IGNORE INTO plugins (name, slug, category, summary, version, is_free, price_label, doc_url) VALUES
        (
            'Ovideas Static Exporter',
            'static-exporter',
            'Deployment',
            'Ekspor seluruh portal CMS ke HTML statis, search.json, dan .nojekyll untuk GitHub Pages.',
            '1.0.0',
            1,
            'Gratis (Built-in)',
            '/download'
        ),
        (
            'SEO & XML Sitemap',
            'seo-sitemap',
            'SEO',
            'Meta description per artikel/halaman, /sitemap.xml otomatis, dan feed RSS 2.0 (/feed.xml).',
            '1.0.0',
            1,
            'Gratis (Built-in)',
            '/sitemap.xml'
        ),
        (
            'Category & Tag Engine',
            'taxonomy-engine',
            'Content',
            'Pengelompokan artikel berbasis kategori, arsip kategori, dan tag multi-relasi di SQLite.',
            '1.0.0',
            1,
            'Gratis (Built-in)',
            '/category/umum'
        ),
        (
            'OJS Citation & DOI Bridge',
            'ojs-doi-bridge',
            'Academic',
            'Modul integrasi metadata Crossref DOI, BibTeX export, dan indeksasi Google Scholar.',
            '1.0.0',
            0,
            'Rp 250.000 (Pro)',
            '/templates/preview/ojs'
        ),
        (
            'Auto WebP & Media Optimizer',
            'webp-optimizer',
            'Media',
            'Kompresi otomatis gambar unggahan menjadi format WebP ringan untuk skor Core Web Vitals maksimal.',
            '1.0.0',
            1,
            'Gratis (Built-in)',
            '/download'
        ),
        (
            'Security Shield & Rate Limiter',
            'security-shield',
            'Security',
            'Proteksi brute-force login admin, header keamanan HTTP, dan pembatasan request otomatis.',
            '1.0.0',
            1,
            'Gratis (Built-in)',
            '/download'
        ),
        (
            'RSS & JSON Feed Syndicator',
            'feed-syndicator',
            'Content',
            'Sindikasi artikel otomatis ke pembaca RSS, aplikasi mobile, dan agregator berita nasional.',
            '1.0.0',
            1,
            'Gratis (Built-in)',
            '/feed.xml'
        ),
        (
            'Midtrans & QRIS Payment Gateway',
            'qris-payment',
            'E-Commerce',
            'Integrasi pembayaran otomatis QRIS, Virtual Account Bank, dan e-wallet untuk toko online.',
            '1.0.0',
            0,
            'Rp 350.000 (Pro)',
            '/templates/preview/ecommerce'
        ),
        (
            'WhatsApp Order & Notifikasi',
            'whatsapp-order',
            'E-Commerce',
            'Kirim ringkasan pesanan toko dan notifikasi status transaksi langsung ke WhatsApp pelanggan.',
            '1.0.0',
            0,
            'Rp 150.000 (Pro)',
            '/templates/preview/ecommerce'
        ),
        (
            'Analytics & Visitor Counter',
            'visitor-analytics',
            'Analytics',
            'Statistik pembaca real-time, artikel terpopuler, dan grafik kunjungan tanpa script pelacak berat.',
            '1.0.0',
            0,
            'Rp 200.000 (Pro)',
            '/download'
        );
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
