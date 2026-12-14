# Ovideas

Starter portal web CMS berbasis **Rust**, **Axum**, **SQLite (`sqlx`)**, dan **Askama** (Server-Side Rendering) yang dirancang ringan, cepat, dan mudah di-deploy sebagai satu binary.

> **Catatan:** Repository ini terhubung ke `https://github.com/Ovide-Academy/ovideas.git`.

## Struktur Proyek

```text
.
├── Cargo.toml
├── .env.example
├── migrations/
│   └── 0001_init.sql       # Skema SQLite (users, categories, posts, tags) + data awal
├── src/
│   ├── main.rs             # Entrypoint Axum & HTTP server
│   ├── db.rs               # Koneksi SQLite (WAL mode) & migrasi otomatis
│   ├── models.rs           # Struct model untuk query SQLite
│   └── routes.rs           # Handler SSR (/, /post/:slug, /health)
├── static/
│   └── style.css           # Stylesheet minimal
└── templates/
    ├── base.html
    ├── index.html
    └── post.html
```

## Menjalankan Secara Lokal

1. Pastikan Rust (`rustc` dan `cargo`) sudah terpasang. Jika belum:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
2. Salin konfigurasi environment:
   ```bash
   cp .env.example .env
   ```
3. Jalankan server:
   ```bash
   cargo run
   ```
4. Buka di browser:
   - Beranda: `http://127.0.0.1:3000`
   - Detail artikel demo: `http://127.0.0.1:3000/post/selamat-datang-di-ovideas`
   - Health check: `http://127.0.0.1:3000/health`

## Push ke GitHub (`Ovide-Academy`)

1. Buat repository baru bernama `ovideas` di `https://github.com/organizations/Ovide-Academy/repositories/new` (kosong, tanpa README/gitignore karena sudah dibuat lokal).
2. Commit dan push:
   ```bash
   git add .
   git commit -m "feat: initial Ovideas Rust + SQLite + Askama starter"
   git push -u origin main
   ```
