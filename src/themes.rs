/// Returns the standalone HTML starter template for a given theme slug.
pub fn render_theme_html(slug: &str) -> Option<String> {
    match slug {
        "university" => Some(UNIVERSITY_HTML.to_string()),
        "news" => Some(NEWS_HTML.to_string()),
        "ojs" => Some(OJS_HTML.to_string()),
        "ecommerce" => Some(ECOMMERCE_HTML.to_string()),
        _ => None,
    }
}

/// Builds a valid uncompressed ZIP archive (STORE method 0) with standard CRC-32 checksums.
pub fn build_zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central_dir = Vec::new();
    let mut offsets = Vec::with_capacity(files.len());

    for (name, data) in files {
        let offset = out.len() as u32;
        offsets.push(offset);
        let crc = crc32(data);
        let size = data.len() as u32;
        let name_bytes = name.as_bytes();
        let name_len = name_bytes.len() as u16;

        // Local file header
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&0u16.to_le_bytes()); // compression: STORE
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        // Central directory header
        central_dir.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central_dir.extend_from_slice(&20u16.to_le_bytes());
        central_dir.extend_from_slice(&20u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&crc.to_le_bytes());
        central_dir.extend_from_slice(&size.to_le_bytes());
        central_dir.extend_from_slice(&size.to_le_bytes());
        central_dir.extend_from_slice(&name_len.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u32.to_le_bytes());
        central_dir.extend_from_slice(&offset.to_le_bytes());
        central_dir.extend_from_slice(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central_dir.len() as u32;
    let count = files.len() as u16;
    out.extend_from_slice(&central_dir);

    // End of central directory
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());

    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Builds the downloadable ZIP package for a free Ovideas theme.
pub fn build_theme_zip(slug: &str) -> Option<Vec<u8>> {
    let html = render_theme_html(slug)?;
    let readme = format!(
        "# Ovideas Theme: {}\n\nCara Pakai di Ovideas CMS:\n1. Salin `index.html` ke folder `templates/` atau sesuaikan blok Askama Anda.\n2. Jalankan `cargo run` untuk melihat hasilnya.\n",
        slug
    );
    Some(build_zip(&[
        ("index.html", html.as_bytes()),
        ("README.md", readme.as_bytes()),
    ]))
}

const UNIVERSITY_HTML: &str = r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Universitas Nusantara — Template Ovideas University</title>
<style>
  :root { --primary:#0E7DA7; --sky:#1FABE1; --gold:#FFDB07; --dark:#0f172a; --muted:#475569; --bg:#f8fafc; }
  *{box-sizing:border-box} body{margin:0;font-family:system-ui,-apple-system,sans-serif;color:var(--dark);background:var(--bg);line-height:1.6}
  .topbar{background:var(--dark);color:#fff;font-size:.82rem;padding:.45rem 1.5rem;display:flex;justify-content:space-between;align-items:center}
  .topbar a{color:var(--gold);text-decoration:none;font-weight:600}
  header{background:#fff;border-bottom:1px solid #e2e8f0;padding:1rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:1rem}
  .brand{font-weight:800;font-size:1.25rem;color:var(--primary)}
  nav a{margin-left:1.2rem;text-decoration:none;color:var(--muted);font-weight:600;font-size:.92rem}
  .hero{background:linear-gradient(135deg,var(--primary),#084c66);color:#fff;padding:4rem 1.5rem;text-align:center}
  .hero h1{font-size:2.4rem;margin:0 0 .75rem} .hero p{max-width:650px;margin:0 auto 1.5rem;opacity:.92}
  .cta{display:inline-block;background:var(--gold);color:var(--dark);padding:.75rem 1.4rem;border-radius:8px;font-weight:700;text-decoration:none}
  .wrap{max-width:1060px;margin:2.5rem auto;padding:0 1.5rem}
  .grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:1.25rem}
  .card{background:#fff;border:1px solid #e2e8f0;border-radius:12px;padding:1.4rem}
  .card h3{margin:.2rem 0 .5rem;color:var(--primary)}
  footer{background:var(--dark);color:#cbd5e1;text-align:center;padding:2rem 1.5rem;margin-top:3rem;font-size:.9rem}
</style>
</head>
<body>
<div class="topbar">
  <span>Live Preview: Template <strong>Ovideas University</strong> (Gratis)</span>
  <a href="/templates">&larr; Kembali ke Direktori Template</a>
</div>
<header>
  <div class="brand">Universitas Nusantara</div>
  <nav>
    <a href="#fakultas">Fakultas</a>
    <a href="#berita">Berita Kampus</a>
    <a href="#pmb">Pendaftaran PMB</a>
  </nav>
</header>
<section class="hero">
  <h1>Mencetak Inovator Masa Depan</h1>
  <p>Portal resmi Universitas Nusantara berbasis Ovideas CMS: cepat diakses ribuan mahasiswa, aman, dan terintegrasi dengan pengumuman akademik.</p>
  <a class="cta" href="#pmb">Daftar Mahasiswa Baru 2027</a>
</section>
<main class="wrap" id="fakultas">
  <h2>Fakultas &amp; Program Unggulan</h2>
  <div class="grid">
    <div class="card"><h3>Fakultas Teknik &amp; Informatika</h3><p>Rekayasa Perangkat Lunak, Sistem Informasi, dan Kecerdasan Buatan.</p></div>
    <div class="card"><h3>Fakultas Ekonomi &amp; Bisnis</h3><p>Manajemen Digital, Akuntansi Publik, dan Kewirausahaan Teknologi.</p></div>
    <div class="card"><h3>Fakultas Ilmu Pendidikan</h3><p>Teknologi Pembelajaran, Kurikulum Modern, dan Riset Pedagogi.</p></div>
  </div>
</main>
<footer>Universitas Nusantara &mdash; Ditenagai oleh Ovideas CMS (Rust + SQLite)</footer>
</body>
</html>"##;

const NEWS_HTML: &str = r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Ovideas News — Template Portal Berita</title>
<style>
  :root { --primary:#0E7DA7; --sky:#1FABE1; --yellow:#FFDB07; --dark:#0f172a; --muted:#475569; }
  *{box-sizing:border-box} body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:#f1f5f9;color:var(--dark);line-height:1.6}
  .topbar{background:var(--dark);color:#fff;font-size:.82rem;padding:.45rem 1.5rem;display:flex;justify-content:space-between}
  .topbar a{color:var(--yellow);text-decoration:none;font-weight:600}
  header{background:#fff;border-bottom:3px solid var(--primary);padding:1rem 1.5rem;display:flex;justify-content:space-between;align-items:center}
  .logo{font-size:1.5rem;font-weight:900;color:var(--primary);letter-spacing:-.03em}
  .ticker{background:var(--primary);color:#fff;padding:.5rem 1.5rem;font-size:.88rem;font-weight:600}
  .wrap{max-width:1080px;margin:1.75rem auto;padding:0 1.5rem;display:grid;grid-template-columns:2fr 1fr;gap:1.5rem}
  @media(max-width:768px){.wrap{grid-template-columns:1fr}}
  .headline{background:#fff;border-radius:12px;padding:1.75rem;border:1px solid #e2e8f0}
  .tag{display:inline-block;background:var(--yellow);color:var(--dark);font-weight:700;font-size:.75rem;padding:.2rem .6rem;border-radius:999px}
  .side{background:#fff;border-radius:12px;padding:1.25rem;border:1px solid #e2e8f0}
  .side li{padding:.6rem 0;border-bottom:1px solid #e2e8f0}
</style>
</head>
<body>
<div class="topbar">
  <span>Live Preview: Template <strong>Ovideas News</strong> (Gratis)</span>
  <a href="/templates">&larr; Kembali ke Direktori Template</a>
</div>
<header>
  <div class="logo">WARTATEK.ID</div>
  <div>Nasional &middot; Teknologi &middot; Ekonomi &middot; Opini</div>
</header>
<div class="ticker">BREAKING: Portal berita berbasis Rust &amp; SQLite mampu melayani ribuan pembaca per detik dengan RAM di bawah 30 MB.</div>
<main class="wrap">
  <article class="headline">
    <span class="tag">TEKNOLOGI</span>
    <h1>Transformasi Media Digital Menuju Arsitektur Ultra-Ringan</h1>
    <p>Redaksi modern mulai beralih dari tumpukan PHP lawas ke binary Rust tunggal yang tahan lonjakan trafik berita viral tanpa biaya server membengkak.</p>
  </article>
  <aside class="side">
    <h3 style="margin-top:0;color:var(--primary)">Terpopuler</h3>
    <ul style="list-style:none;padding:0;margin:0">
      <li>1. Panduan Migrasi Portal Berita ke Ovideas</li>
      <li>2. Optimasi SEO Sitemap XML Otomatis</li>
      <li>3. Keamanan Tanpa Plugin Pihak Ketiga</li>
    </ul>
  </aside>
</main>
</body>
</html>"##;

const OJS_HTML: &str = r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Jurnal Riset Nusantara — Template Ovideas OJS Pro</title>
<style>
  :root { --primary:#0E7DA7; --sky:#1FABE1; --yellow:#FFDB07; --dark:#0f172a; --muted:#475569; }
  *{box-sizing:border-box} body{margin:0;font-family:Georgia,serif;background:#f8fafc;color:var(--dark);line-height:1.7}
  .topbar{font-family:system-ui,sans-serif;background:var(--dark);color:#fff;font-size:.82rem;padding:.45rem 1.5rem;display:flex;justify-content:space-between}
  .topbar a{color:var(--yellow);text-decoration:none;font-weight:600}
  header{background:#fff;border-bottom:1px solid #cbd5e1;padding:1.5rem;font-family:system-ui,sans-serif}
  .wrap{max-width:960px;margin:2rem auto;padding:0 1.5rem}
  .issue{background:#fff;border:1px solid #cbd5e1;border-left:5px solid var(--primary);border-radius:8px;padding:1.5rem;margin-bottom:1.25rem}
  .doi{font-family:monospace;font-size:.85rem;color:var(--primary)}
  .btn{font-family:system-ui,sans-serif;display:inline-block;background:var(--primary);color:#fff;padding:.45rem .9rem;border-radius:6px;text-decoration:none;font-size:.85rem;font-weight:600;margin-top:.5rem}
</style>
</head>
<body>
<div class="topbar">
  <span>Live Preview: Template <strong>Ovideas OJS Journal (Pro)</strong></span>
  <a href="/templates">&larr; Kembali ke Direktori Template</a>
</div>
<header>
  <h1 style="margin:0;color:var(--primary)">Jurnal Teknologi &amp; Sistem Informasi (JTSI)</h1>
  <p style="margin:.25rem 0 0;color:var(--muted)">e-ISSN: 2987-1024 &bull; Terakreditasi &bull; Vol. 4 No. 2 (2026)</p>
</header>
<main class="wrap">
  <div class="issue">
    <h3 style="margin:0 0 .35rem">Implementasi Arsitektur Single-Binary Rust untuk Portal Akademik Bertrafik Tinggi</h3>
    <div style="color:var(--muted);font-size:.92rem">Ovide D. W. Ardhi, S.Kom., M.Kom. &mdash; Universitas Nusantara</div>
    <div class="doi">DOI: 10.5555/jtsi.2026.04.02.001</div>
    <p>Penelitian ini mengevaluasi efisiensi memori dan latensi server-side rendering berbasis Axum dan SQLite dibandingkan CMS konvensional...</p>
    <a class="btn" href="#">PDF Full Text</a> <a class="btn" style="background:#475569" href="#">Cite (BibTeX)</a>
  </div>
</main>
</body>
</html>"##;

const ECOMMERCE_HTML: &str = r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Ovideas Commerce — Template Toko Online Pro</title>
<style>
  :root { --primary:#0E7DA7; --sky:#1FABE1; --yellow:#FFDB07; --dark:#0f172a; }
  *{box-sizing:border-box} body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:#f8fafc;color:var(--dark)}
  .topbar{background:var(--dark);color:#fff;font-size:.82rem;padding:.45rem 1.5rem;display:flex;justify-content:space-between}
  .topbar a{color:var(--yellow);text-decoration:none;font-weight:600}
  header{background:#fff;border-bottom:1px solid #e2e8f0;padding:1rem 1.5rem;display:flex;justify-content:space-between;align-items:center}
  .wrap{max-width:1060px;margin:2rem auto;padding:0 1.5rem}
  .grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:1.25rem}
  .prod{background:#fff;border:1px solid #e2e8f0;border-radius:12px;padding:1.25rem}
  .thumb{height:140px;border-radius:8px;background:linear-gradient(135deg,#e0f2fe,#bae6fd);display:flex;align-items:center;justify-content:center;font-weight:800;color:var(--primary);margin-bottom:1rem}
  .price{font-size:1.1rem;font-weight:800;color:var(--primary);margin:.4rem 0}
  .btn{display:block;text-align:center;background:var(--primary);color:#fff;padding:.6rem;border-radius:8px;text-decoration:none;font-weight:600}
</style>
</head>
<body>
<div class="topbar">
  <span>Live Preview: Template <strong>Ovideas Commerce (Pro)</strong></span>
  <a href="/templates">&larr; Kembali ke Direktori Template</a>
</div>
<header>
  <strong style="font-size:1.25rem;color:var(--primary)">Ovideas Store</strong>
  <span>Keranjang (2)</span>
</header>
<main class="wrap">
  <h2>Katalog Produk Unggulan</h2>
  <div class="grid">
    <div class="prod"><div class="thumb">PRODUK DIGITAL</div><strong>Starter Kit UI Rust</strong><div class="price">Rp 199.000</div><a class="btn" href="#">Tambah ke Keranjang</a></div>
    <div class="prod"><div class="thumb">THEME PRO</div><strong>Ovideas OJS Journal</strong><div class="price">Rp 350.000</div><a class="btn" href="#">Tambah ke Keranjang</a></div>
    <div class="prod"><div class="thumb">PLUGIN PRO</div><strong>OJS DOI &amp; Crossref</strong><div class="price">Rp 250.000</div><a class="btn" href="#">Tambah ke Keranjang</a></div>
  </div>
</main>
</body>
</html>"##;
