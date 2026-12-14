-- Initial CMS schema for Ovideas (SQLite)

CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT NOT NULL UNIQUE,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'author' CHECK (role IN ('admin', 'editor', 'author')),
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS categories (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    slug TEXT NOT NULL UNIQUE,
    description TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS posts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    excerpt TEXT NOT NULL DEFAULT '',
    content TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'published', 'scheduled', 'trash')),
    post_type TEXT NOT NULL DEFAULT 'post' CHECK (post_type IN ('post', 'page')),
    author_id INTEGER NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
    published_at TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_posts_status_published ON posts(status, published_at DESC);
CREATE INDEX IF NOT EXISTS idx_posts_slug ON posts(slug);

CREATE TABLE IF NOT EXISTS tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    slug TEXT NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS post_tags (
    post_id INTEGER NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (post_id, tag_id)
);

-- Seed default category and welcome post for first-run demo
INSERT OR IGNORE INTO users (id, username, email, password_hash, role)
VALUES (1, 'admin', 'admin@example.com', 'CHANGE_ME_HASH', 'admin');

INSERT OR IGNORE INTO categories (id, name, slug, description)
VALUES (1, 'Umum', 'umum', 'Artikel dan pengumuman umum.');

INSERT OR IGNORE INTO posts (id, title, slug, excerpt, content, status, post_type, author_id, category_id, published_at)
VALUES (
    1,
    'Selamat Datang di Ovideas',
    'selamat-datang-di-ovideas',
    'Starter CMS berbasis Rust, Axum, SQLite, dan Askama yang ringan dan cepat.',
    '<p>Ovideas berjalan di atas satu binary Rust dan satu file database SQLite tanpa server database terpisah.</p><p>Anda dapat mulai mengembangkan fitur admin editor, autentikasi, upload gambar WebP, dan sistem tema dari starter ini.</p>',
    'published',
    'post',
    1,
    1,
    datetime('now')
);
