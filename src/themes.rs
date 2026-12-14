use crate::models::{CategoryItem, PluginItem, PostSummary};

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Renders a live, database-driven preview for a given theme slug.
/// Free themes (`university`, `news`) cap dynamic posts at 3 items and omit Pro widgets;
/// Pro themes (`ojs`, `ecommerce`) unlock unlimited posts and interactive Pro features.
pub fn render_theme_preview(
    slug: &str,
    posts: &[PostSummary],
    categories: &[CategoryItem],
) -> Option<String> {
    match slug {
        "university" => Some(render_university(posts, categories)),
        "news" => Some(render_news(posts, categories)),
        "ojs" => Some(render_ojs_pro(posts, categories)),
        "ecommerce" => Some(render_ecommerce_pro(posts, categories)),
        _ => None,
    }
}

fn render_university(posts: &[PostSummary], categories: &[CategoryItem]) -> String {
    let mut cards = String::new();
    for p in posts.iter().take(3) {
        let cat = p.category_name.as_deref().unwrap_or("Akademik");
        cards.push_str(&format!(
            "<article class=\"card\"><span class=\"tag\">{}</span><h3><a href=\"/post/{}\">{}</a></h3><p>{}</p></article>",
            escape_html(cat),
            escape_html(&p.slug),
            escape_html(&p.title),
            escape_html(&p.excerpt)
        ));
    }
    if cards.is_empty() {
        cards.push_str("<p>Belum ada berita kampus di database.</p>");
    }

    let cat_links = categories
        .iter()
        .take(3)
        .map(|c| format!("<a href=\"/category/{}\">{}</a>", escape_html(&c.slug), escape_html(&c.name)))
        .collect::<Vec<_>>()
        .join(" ");

    format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Universitas Nusantara — Live Preview Ovideas University (Free)</title>
<style>
  :root {{ --primary:#0E7DA7; --sky:#1FABE1; --gold:#FFDB07; --dark:#0f172a; --muted:#475569; --bg:#f8fafc; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:system-ui,-apple-system,sans-serif;color:var(--dark);background:var(--bg);line-height:1.6}}
  .topbar{{background:var(--dark);color:#fff;font-size:.82rem;padding:.55rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:.5rem}}
  .topbar a{{color:var(--gold);text-decoration:none;font-weight:700}}
  .free-notice{{background:#fef9c3;color:#854d0e;padding:.55rem 1.5rem;font-size:.85rem;text-align:center;font-weight:600;border-bottom:1px solid #fde047}}
  header{{background:#fff;border-bottom:1px solid #e2e8f0;padding:1rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:1rem}}
  .brand{{font-weight:800;font-size:1.25rem;color:var(--primary)}}
  nav a{{margin-left:1.2rem;text-decoration:none;color:var(--muted);font-weight:600;font-size:.92rem}}
  .hero{{background:linear-gradient(135deg,var(--primary),#084c66);color:#fff;padding:3.5rem 1.5rem;text-align:center}}
  .hero h1{{font-size:2.3rem;margin:0 0 .75rem}} .hero p{{max-width:650px;margin:0 auto 1.5rem;opacity:.92}}
  .cta{{display:inline-block;background:var(--gold);color:var(--dark);padding:.75rem 1.4rem;border-radius:8px;font-weight:700;text-decoration:none}}
  .wrap{{max-width:1060px;margin:2.5rem auto;padding:0 1.5rem}}
  .grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:1.25rem}}
  .card{{background:#fff;border:1px solid #e2e8f0;border-radius:12px;padding:1.4rem}}
  .card h3{{margin:.4rem 0 .5rem}} .card h3 a{{color:var(--primary);text-decoration:none}}
  .tag{{display:inline-block;background:#e0f2fe;color:var(--primary);font-size:.75rem;font-weight:700;padding:.15rem .55rem;border-radius:999px}}
  footer{{background:var(--dark);color:#cbd5e1;text-align:center;padding:1.8rem 1.5rem;margin-top:3rem;font-size:.88rem}}
</style>
</head>
<body>
<div class="topbar">
  <span>Live Preview Dinamis: <strong>Ovideas University (Versi Gratis)</strong></span>
  <div><a href="/templates/download/university">Download ZIP</a> &middot; <a href="/templates">&larr; Direktori</a></div>
</div>
<div class="free-notice">Mode Gratis: Menampilkan maksimal 3 berita terbaru &amp; 3 kategori dari database. Fitur pencarian PMB &amp; direktori dosen tersedia di versi Pro.</div>
<header>
  <div class="brand">Universitas Nusantara</div>
  <nav>{cat_links}</nav>
</header>
<section class="hero">
  <h1>Mencetak Inovator Masa Depan</h1>
  <p>Portal resmi Universitas Nusantara yang terhubung langsung dengan database artikel &amp; pengumuman akademik Ovideas.</p>
  <a class="cta" href="#berita">Lihat Pengumuman Akademik</a>
</section>
<main class="wrap" id="berita">
  <h2>Berita &amp; Pengumuman Kampus (Dinamis)</h2>
  <div class="grid">{cards}</div>
</main>
<footer>Universitas Nusantara &mdash; Ovideas University Free Edition</footer>
</body>
</html>"##,
        cat_links = cat_links,
        cards = cards
    )
}

fn render_news(posts: &[PostSummary], categories: &[CategoryItem]) -> String {
    let lead = posts.first();
    let lead_title = lead.map(|p| escape_html(&p.title)).unwrap_or_else(|| "Belum ada berita utama".to_string());
    let lead_excerpt = lead.map(|p| escape_html(&p.excerpt)).unwrap_or_default();
    let lead_slug = lead.map(|p| escape_html(&p.slug)).unwrap_or_default();

    let mut list_html = String::new();
    for (idx, p) in posts.iter().take(3).enumerate() {
        list_html.push_str(&format!(
            "<li>{}. <a href=\"/post/{}\">{}</a></li>",
            idx + 1,
            escape_html(&p.slug),
            escape_html(&p.title)
        ));
    }

    let cat_nav = categories
        .iter()
        .take(4)
        .map(|c| format!("<a href=\"/category/{}\">{}</a>", escape_html(&c.slug), escape_html(&c.name)))
        .collect::<Vec<_>>()
        .join(" &middot; ");

    format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Ovideas News — Live Preview Portal Berita (Free)</title>
<style>
  :root {{ --primary:#0E7DA7; --sky:#1FABE1; --yellow:#FFDB07; --dark:#0f172a; --muted:#475569; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:system-ui,-apple-system,sans-serif;background:#f1f5f9;color:var(--dark);line-height:1.6}}
  .topbar{{background:var(--dark);color:#fff;font-size:.82rem;padding:.55rem 1.5rem;display:flex;justify-content:space-between;flex-wrap:wrap;gap:.5rem}}
  .topbar a{{color:var(--yellow);text-decoration:none;font-weight:700}}
  .free-notice{{background:#fef9c3;color:#854d0e;padding:.5rem 1.5rem;font-size:.85rem;text-align:center;font-weight:600}}
  header{{background:#fff;border-bottom:3px solid var(--primary);padding:1rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:1rem}}
  header a{{color:var(--muted);text-decoration:none;font-weight:600}}
  .logo{{font-size:1.5rem;font-weight:900;color:var(--primary);letter-spacing:-.03em}}
  .ticker{{background:var(--primary);color:#fff;padding:.5rem 1.5rem;font-size:.88rem;font-weight:600}}
  .wrap{{max-width:1080px;margin:1.75rem auto;padding:0 1.5rem;display:grid;grid-template-columns:2fr 1fr;gap:1.5rem}}
  @media(max-width:768px){{.wrap{{grid-template-columns:1fr}}}}
  .headline{{background:#fff;border-radius:12px;padding:1.75rem;border:1px solid #e2e8f0}}
  .headline h1 a{{color:var(--dark);text-decoration:none}}
  .tag{{display:inline-block;background:var(--yellow);color:var(--dark);font-weight:700;font-size:.75rem;padding:.2rem .6rem;border-radius:999px}}
  .side{{background:#fff;border-radius:12px;padding:1.25rem;border:1px solid #e2e8f0}}
  .side li{{padding:.6rem 0;border-bottom:1px solid #e2e8f0}} .side a{{color:var(--dark);text-decoration:none;font-weight:600}}
</style>
</head>
<body>
<div class="topbar">
  <span>Live Preview Dinamis: <strong>Ovideas News (Versi Gratis)</strong></span>
  <div><a href="/templates/download/news">Download ZIP</a> &middot; <a href="/templates">&larr; Direktori</a></div>
</div>
<div class="free-notice">Mode Gratis: Maksimal 3 berita tampil di sidebar, tanpa widget iklan &amp; breaking-news otomatis.</div>
<header>
  <div class="logo">WARTATEK.ID</div>
  <div>{cat_nav}</div>
</header>
<div class="ticker">TERBARU: {lead_title}</div>
<main class="wrap">
  <article class="headline">
    <span class="tag">HEADLINE</span>
    <h1><a href="/post/{lead_slug}">{lead_title}</a></h1>
    <p>{lead_excerpt}</p>
  </article>
  <aside class="side">
    <h3 style="margin-top:0;color:var(--primary)">Berita Terbaru (Limit 3)</h3>
    <ul style="list-style:none;padding:0;margin:0">{list_html}</ul>
  </aside>
</main>
</body>
</html>"##,
        cat_nav = cat_nav,
        lead_title = lead_title,
        lead_slug = lead_slug,
        lead_excerpt = lead_excerpt,
        list_html = list_html
    )
}

fn render_ojs_pro(posts: &[PostSummary], categories: &[CategoryItem]) -> String {
    let mut articles = String::new();
    for (idx, p) in posts.iter().enumerate() {
        let num = idx + 1;
        let title = escape_html(&p.title);
        let author = escape_html(&p.author_name);
        let excerpt = escape_html(&p.excerpt);
        let slug = escape_html(&p.slug);
        articles.push_str(&format!(
            r##"<div class="issue" data-title="{title_lc}">
                <h3 style="margin:0 0 .35rem"><a href="/post/{slug}" style="color:#0f172a;text-decoration:none">{title}</a></h3>
                <div style="color:var(--muted);font-size:.92rem">{author} &mdash; Vol. 4 No. 2 (2026)</div>
                <div class="doi">DOI: 10.5555/jtsi.2026.04.02.{num:03}</div>
                <p>{excerpt}</p>
                <a class="btn" href="/post/{slug}">Baca Full Text</a>
                <button type="button" class="btn" style="background:#475569;border:none;cursor:pointer" onclick="alert('@article{{ovideas{num},\n  title={{{title}}},\n  author={{{author}}},\n  year={{2026}}\n}}')">Cite (BibTeX)</button>
            </div>"##,
            title_lc = title.to_lowercase(),
            slug = slug,
            title = title,
            author = author,
            num = num,
            excerpt = excerpt
        ));
    }

    let cat_count = categories.len();

    format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Jurnal Riset Nusantara — Live Preview Ovideas OJS Pro</title>
<style>
  :root {{ --primary:#0E7DA7; --sky:#1FABE1; --yellow:#FFDB07; --dark:#0f172a; --muted:#475569; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:Georgia,serif;background:#f8fafc;color:var(--dark);line-height:1.7}}
  .topbar{{font-family:system-ui,sans-serif;background:var(--dark);color:#fff;font-size:.82rem;padding:.55rem 1.5rem;display:flex;justify-content:space-between;flex-wrap:wrap;gap:.5rem}}
  .topbar a{{color:var(--yellow);text-decoration:none;font-weight:700}}
  header{{background:#fff;border-bottom:1px solid #cbd5e1;padding:1.5rem;font-family:system-ui,sans-serif}}
  .wrap{{max-width:960px;margin:2rem auto;padding:0 1.5rem}}
  .pro-search{{font-family:system-ui,sans-serif;width:100%;padding:.7rem 1rem;border:1px solid #cbd5e1;border-radius:8px;margin-bottom:1.25rem;font-size:.95rem}}
  .issue{{background:#fff;border:1px solid #cbd5e1;border-left:5px solid var(--primary);border-radius:8px;padding:1.5rem;margin-bottom:1.25rem}}
  .doi{{font-family:monospace;font-size:.85rem;color:var(--primary)}}
  .btn{{font-family:system-ui,sans-serif;display:inline-block;background:var(--primary);color:#fff;padding:.45rem .9rem;border-radius:6px;text-decoration:none;font-size:.85rem;font-weight:600;margin-top:.5rem;margin-right:.4rem}}
</style>
</head>
<body>
<div class="topbar">
  <span>Live Preview Dinamis: <strong>Ovideas OJS Journal (Pro — Fitur Lengkap)</strong></span>
  <div><a href="/templates/license/ojs">Beli Lisensi Pro</a> &middot; <a href="/templates">&larr; Direktori</a></div>
</div>
<header>
  <h1 style="margin:0;color:var(--primary)">Jurnal Teknologi &amp; Sistem Informasi (JTSI)</h1>
  <p style="margin:.25rem 0 0;color:var(--muted)">e-ISSN: 2987-1024 &bull; {cat_count} Bidang Ilmu &bull; Pencarian Real-time &amp; Generator Sitasi BibTeX Aktif</p>
</header>
<main class="wrap">
  <input type="search" class="pro-search" placeholder="Cari artikel jurnal berdasarkan judul (Fitur Pro)..." oninput="filterIssues(this.value)">
  {articles}
</main>
<script>
function filterIssues(q) {{
  q = q.trim().toLowerCase();
  document.querySelectorAll('.issue').forEach(el => {{
    el.style.display = el.dataset.title.includes(q) ? 'block' : 'none';
  }});
}}
</script>
</body>
</html>"##,
        cat_count = cat_count,
        articles = articles
    )
}

fn render_ecommerce_pro(posts: &[PostSummary], categories: &[CategoryItem]) -> String {
    let mut items_html = String::new();
    for (idx, p) in posts.iter().enumerate() {
        let price = 150_000 + (idx as u64) * 50_000;
        let title = escape_html(&p.title);
        items_html.push_str(&format!(
            r##"<div class="prod">
                <div class="thumb">PRODUK #{n}</div>
                <strong>{title}</strong>
                <div class="price">Rp {price}</div>
                <button type="button" class="btn" style="width:100%;border:none;cursor:pointer" onclick="addCart('{title}', {price})">+ Keranjang</button>
            </div>"##,
            n = idx + 1,
            title = title,
            price = price
        ));
    }

    let cat_badges = categories
        .iter()
        .map(|c| format!("<span class=\"cat-pill\">{}</span>", escape_html(&c.name)))
        .collect::<Vec<_>>()
        .join(" ");

    format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Ovideas Commerce — Live Preview Toko Online Pro</title>
<style>
  :root {{ --primary:#0E7DA7; --sky:#1FABE1; --yellow:#FFDB07; --dark:#0f172a; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:system-ui,-apple-system,sans-serif;background:#f8fafc;color:var(--dark)}}
  .topbar{{background:var(--dark);color:#fff;font-size:.82rem;padding:.55rem 1.5rem;display:flex;justify-content:space-between;flex-wrap:wrap;gap:.5rem}}
  .topbar a{{color:var(--yellow);text-decoration:none;font-weight:700}}
  header{{background:#fff;border-bottom:1px solid #e2e8f0;padding:1rem 1.5rem;display:flex;justify-content:space-between;align-items:center}}
  .wrap{{max-width:1060px;margin:2rem auto;padding:0 1.5rem}}
  .cat-pill{{display:inline-block;background:#e0f2fe;color:var(--primary);padding:.2rem .7rem;border-radius:999px;font-size:.8rem;font-weight:700;margin-right:.35rem}}
  .grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:1.25rem;margin-top:1rem}}
  .prod{{background:#fff;border:1px solid #e2e8f0;border-radius:12px;padding:1.25rem}}
  .thumb{{height:130px;border-radius:8px;background:linear-gradient(135deg,#e0f2fe,#bae6fd);display:flex;align-items:center;justify-content:center;font-weight:800;color:var(--primary);margin-bottom:1rem}}
  .price{{font-size:1.1rem;font-weight:800;color:var(--primary);margin:.4rem 0}}
  .btn{{display:block;text-align:center;background:var(--primary);color:#fff;padding:.6rem;border-radius:8px;text-decoration:none;font-weight:600}}
</style>
</head>
<body>
<div class="topbar">
  <span>Live Preview Dinamis: <strong>Ovideas Commerce (Pro — Keranjang &amp; Checkout Aktif)</strong></span>
  <div><a href="/templates/license/ecommerce">Beli Lisensi Pro</a> &middot; <a href="/templates">&larr; Direktori</a></div>
</div>
<header>
  <strong style="font-size:1.25rem;color:var(--primary)">Ovideas Store</strong>
  <span id="cart-badge" style="font-weight:700;color:var(--primary)">Keranjang (0 item &bull; Rp 0)</span>
</header>
<main class="wrap">
  <h2>Katalog Produk Dinamis</h2>
  <div>{cat_badges}</div>
  <div class="grid">{items_html}</div>
</main>
<script>
let count = 0, total = 0;
function addCart(name, price) {{
  count += 1; total += price;
  document.getElementById('cart-badge').textContent = 'Keranjang (' + count + ' item • Rp ' + total.toLocaleString('id-ID') + ')';
}}
</script>
</body>
</html>"##,
        cat_badges = cat_badges,
        items_html = items_html
    )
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

        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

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
    let html = render_theme_preview(slug, &[], &[])?;
    let readme = format!(
        "# Ovideas Theme (Free Edition): {}\n\nCara Pakai di Ovideas CMS:\n1. Jalankan Ovideas CMS di server Anda.\n2. Masuk ke /admin/themes lalu import ZIP ini atau klik Aktifkan Tema.\n3. Versi gratis membatasi 3 item terbaru; upgrade ke Pro untuk fitur penuh.\n",
        slug
    );
    Some(build_zip(&[
        ("index.html", html.as_bytes()),
        ("README.md", readme.as_bytes()),
    ]))
}

/// Builds the downloadable ZIP package for a free Ovideas plugin.
pub fn build_plugin_zip(plugin: &PluginItem) -> Vec<u8> {
    let manifest = serde_json::json!({
        "name": plugin.name,
        "slug": plugin.slug,
        "version": plugin.version,
        "category": plugin.category,
        "summary": plugin.summary,
        "type": "ovideas-plugin"
    });
    let manifest_str = serde_json::to_string_pretty(&manifest).unwrap_or_default();
    let readme = format!(
        "# {}\n\n{}\n\nCara Import di Ovideas CMS:\n1. Buka /admin/plugins di server Ovideas Anda.\n2. Unggah file .zip ini pada form Import Plugin.\n3. Klik Aktifkan untuk menjalankan modul.\n",
        plugin.name, plugin.summary
    );
    build_zip(&[
        ("plugin.json", manifest_str.as_bytes()),
        ("README.md", readme.as_bytes()),
    ])
}

/// Checks whether uploaded bytes have a valid ZIP file signature (`PK\x03\x04`).
pub fn is_valid_zip(bytes: &[u8]) -> bool {
    bytes.len() >= 4 && bytes[0..4] == [0x50, 0x4B, 0x03, 0x04]
}
