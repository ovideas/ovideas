use crate::models::{CategoryItem, PluginItem, PostSummary};

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Renders a complete, standalone website preview for each theme slug using live SQLite data.
/// Follows the WordPress Free vs Pro model: Free themes render a complete, polished website
/// while reserving advanced Pro modules (e.g., interactive portals, citation engines, cart) for Pro.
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
    for p in posts.iter().take(6) {
        let cat = p.category_name.as_deref().unwrap_or("Akademik");
        let date = p.published_at.as_deref().unwrap_or("Terbaru");
        cards.push_str(&format!(
            r##"<article class="news-card">
                <div class="news-thumb"><span>{cat}</span></div>
                <div class="news-body">
                    <div class="news-date">{date}</div>
                    <h3><a href="/post/{slug}">{title}</a></h3>
                    <p>{excerpt}</p>
                </div>
            </article>"##,
            cat = escape_html(cat),
            date = escape_html(date),
            slug = escape_html(&p.slug),
            title = escape_html(&p.title),
            excerpt = escape_html(&p.excerpt)
        ));
    }
    if cards.is_empty() {
        cards.push_str("<p>Belum ada berita kampus di database.</p>");
    }

    let cat_links = categories
        .iter()
        .map(|c| format!("<a href=\"/category/{}\">{}</a>", escape_html(&c.slug), escape_html(&c.name)))
        .collect::<Vec<_>>()
        .join("");

    format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Universitas Nusantara — Portal Resmi Kampus</title>
<style>
  :root {{ --navy:#0d2c4a; --blue:#165b9e; --gold:#eab308; --bg:#f8fafc; --text:#0f172a; --muted:#475569; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:system-ui,-apple-system,sans-serif;color:var(--text);background:var(--bg);line-height:1.6}}
  .wp-preview-bar{{background:#111827;color:#e5e7eb;font-size:.8rem;padding:.5rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:.5rem}}
  .wp-preview-bar a{{color:#facc15;text-decoration:none;font-weight:700}}
  .top-strip{{background:var(--navy);color:#cbd5e1;font-size:.8rem;padding:.45rem 1.5rem}}
  .top-strip .inner{{max-width:1160px;margin:0 auto;display:flex;justify-content:space-between;flex-wrap:wrap;gap:.5rem}}
  header{{background:#fff;border-bottom:1px solid #e2e8f0;position:sticky;top:0;z-index:20}}
  .nav-inner{{max-width:1160px;margin:0 auto;padding:.9rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:1rem}}
  .univ-brand{{display:flex;align-items:center;gap:.75rem;text-decoration:none;color:var(--navy)}}
  .crest{{width:42px;height:42px;border-radius:10px;background:linear-gradient(135deg,var(--navy),var(--blue));color:var(--gold);display:flex;align-items:center;justify-content:center;font-weight:900;font-size:1.1rem}}
  .univ-brand strong{{display:block;font-size:1.05rem;line-height:1.2}} .univ-brand small{{color:var(--muted);font-size:.76rem}}
  nav{{display:flex;gap:1.2rem;flex-wrap:wrap;align-items:center}}
  nav a{{text-decoration:none;color:var(--text);font-weight:600;font-size:.9rem}} nav a:hover{{color:var(--blue)}}
  .hero{{background:linear-gradient(120deg,rgba(13,44,74,.96),rgba(22,91,158,.9)),linear-gradient(45deg,#0d2c4a,#165b9e);color:#fff;padding:4.5rem 1.5rem}}
  .hero-inner{{max-width:1160px;margin:0 auto;display:grid;grid-template-columns:1.3fr 1fr;gap:2.5rem;align-items:center}}
  @media(max-width:860px){{.hero-inner{{grid-template-columns:1fr}}}}
  .hero h1{{font-size:clamp(2rem,3.6vw,2.9rem);line-height:1.15;margin:0 0 1rem}}
  .hero p{{color:#e2e8f0;margin:0 0 1.5rem;max-width:560px}}
  .btn-gold{{display:inline-block;background:var(--gold);color:#0f172a;padding:.8rem 1.45rem;border-radius:8px;font-weight:800;text-decoration:none}}
  .stats-box{{background:rgba(255,255,255,.1);border:1px solid rgba(255,255,255,.2);border-radius:14px;padding:1.5rem;display:grid;grid-template-columns:1fr 1fr;gap:1rem}}
  .stats-box div strong{{display:block;font-size:1.5rem;color:var(--gold)}} .stats-box div span{{font-size:.82rem;color:#e2e8f0}}
  .section{{max-width:1160px;margin:3rem auto;padding:0 1.5rem}}
  .sec-title{{margin:0 0 1.25rem;font-size:1.55rem;color:var(--navy)}}
  .fac-grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:1.2rem}}
  .fac-card{{background:#fff;border:1px solid #e2e8f0;border-top:4px solid var(--blue);border-radius:10px;padding:1.35rem}}
  .fac-card h3{{margin:0 0 .4rem;color:var(--navy);font-size:1.05rem}} .fac-card p{{margin:0;color:var(--muted);font-size:.9rem}}
  .news-grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(290px,1fr));gap:1.25rem}}
  .news-card{{background:#fff;border:1px solid #e2e8f0;border-radius:12px;overflow:hidden}}
  .news-thumb{{height:130px;background:linear-gradient(135deg,#dbeafe,#eff6ff);display:flex;align-items:flex-end;padding:.85rem}}
  .news-thumb span{{background:var(--navy);color:#fff;font-size:.75rem;font-weight:700;padding:.2rem .6rem;border-radius:999px}}
  .news-body{{padding:1.25rem}} .news-date{{font-size:.78rem;color:var(--muted)}}
  .news-body h3{{margin:.35rem 0 .5rem;font-size:1.08rem}} .news-body h3 a{{color:var(--navy);text-decoration:none}}
  .news-body p{{margin:0;color:var(--muted);font-size:.9rem}}
  footer{{background:var(--navy);color:#cbd5e1;padding:3rem 1.5rem;margin-top:4rem}}
  .foot-grid{{max-width:1160px;margin:0 auto;display:grid;grid-template-columns:2fr 1fr 1fr;gap:2rem}}
  @media(max-width:768px){{.foot-grid{{grid-template-columns:1fr}}}}
  footer h4{{color:#fff;margin:0 0 .75rem}} footer a{{display:block;color:#cbd5e1;text-decoration:none;margin-bottom:.35rem;font-size:.9rem}}
</style>
</head>
<body>
<div class="wp-preview-bar">
  <span>Preview Tema: <strong>Ovideas University (Free Edition)</strong> &mdash; Fitur Pro: Portal PMB Online &amp; Direktori Dosen</span>
  <div><a href="/templates/download/university">Download ZIP (Gratis)</a> &middot; <a href="/templates">&larr; Kembali</a></div>
</div>
<div class="top-strip"><div class="inner"><span>Admisi &amp; Informasi Akademik: (021) 555-0192 &bull; humas@nusantara.ac.id</span><span>Portal Mahasiswa &bull; E-Library &bull; Jurnal</span></div></div>
<header>
  <div class="nav-inner">
    <a href="#" class="univ-brand"><div class="crest">UN</div><div><strong>Universitas Nusantara</strong><small>Unggul, Berintegritas, Mendunia</small></div></a>
    <nav>
      <a href="#fakultas">Fakultas</a>
      <a href="#berita">Berita</a>
      {cat_links}
      <a href="#kontak">Kontak</a>
    </nav>
  </div>
</header>
<section class="hero">
  <div class="hero-inner">
    <div>
      <h1>Membentuk Pemimpin &amp; Inovator Berdaya Saing Global</h1>
      <p>Temukan lebih dari 35 program studi terakreditasi unggul dengan kurikulum berbasis riset, kolaborasi industri, dan beasiswa penuh.</p>
      <a href="#fakultas" class="btn-gold">Jelajahi Program Studi</a>
    </div>
    <div class="stats-box">
      <div><strong>35+</strong><span>Program Studi</span></div>
      <div><strong>18.400</strong><span>Mahasiswa Aktif</span></div>
      <div><strong>94%</strong><span>Serapan Lulusan</span></div>
      <div><strong>Unggul</strong><span>Akreditasi Institusi</span></div>
    </div>
  </div>
</section>
<section class="section" id="fakultas">
  <h2 class="sec-title">Fakultas &amp; Sekolah Vokasi</h2>
  <div class="fac-grid">
    <div class="fac-card"><h3>Fakultas Teknik &amp; Informatika</h3><p>Informatika, Sistem Informasi, Teknik Elektro, dan Rekayasa Data.</p></div>
    <div class="fac-card"><h3>Fakultas Ekonomi &amp; Bisnis</h3><p>Manajemen Digital, Akuntansi Publik, dan Ekonomi Syariah.</p></div>
    <div class="fac-card"><h3>Fakultas Ilmu Sosial &amp; Hukum</h3><p>Ilmu Hukum, Administrasi Publik, dan Ilmu Komunikasi.</p></div>
    <div class="fac-card"><h3>Sekolah Pascasarjana</h3><p>Program Magister dan Doktor lintas disiplin ilmu terapan.</p></div>
  </div>
</section>
<section class="section" id="berita">
  <h2 class="sec-title">Berita &amp; Pengumuman Kampus</h2>
  <div class="news-grid">{cards}</div>
</section>
<footer id="kontak">
  <div class="foot-grid">
    <div><h4>Universitas Nusantara</h4><p style="font-size:.9rem;margin:0">Jl. Pendidikan Raya No. 10, Kampus Terpadu Nusantara. Melayani pendidikan tinggi berkualitas sejak 1988.</p></div>
    <div><h4>Akademik</h4><a href="#fakultas">Program Sarjana</a><a href="#fakultas">Pascasarjana</a><a href="#berita">Kalender Akademik</a></div>
    <div><h4>Tautan</h4><a href="#berita">Berita Kampus</a><a href="#kontak">Hubungi Kami</a><a href="/templates">Ovideas Theme</a></div>
  </div>
</footer>
</body>
</html>"##,
        cat_links = cat_links,
        cards = cards
    )
}

fn render_news(posts: &[PostSummary], categories: &[CategoryItem]) -> String {
    let lead = posts.first();
    let lead_title = lead.map(|p| escape_html(&p.title)).unwrap_or_else(|| "Transformasi Media Digital Modern".to_string());
    let lead_excerpt = lead.map(|p| escape_html(&p.excerpt)).unwrap_or_default();
    let lead_slug = lead.map(|p| escape_html(&p.slug)).unwrap_or_default();

    let mut grid_html = String::new();
    let mut side_html = String::new();
    for (idx, p) in posts.iter().enumerate() {
        let slug = escape_html(&p.slug);
        let title = escape_html(&p.title);
        let excerpt = escape_html(&p.excerpt);
        let cat = escape_html(p.category_name.as_deref().unwrap_or("Nasional"));
        grid_html.push_str(&format!(
            "<article class=\"mini-card\"><span class=\"cat\">{cat}</span><h3><a href=\"/post/{slug}\">{title}</a></h3><p>{excerpt}</p></article>",
            cat = cat, slug = slug, title = title, excerpt = excerpt
        ));
        side_html.push_str(&format!(
            "<li><span>#{n}</span> <a href=\"/post/{slug}\">{title}</a></li>",
            n = idx + 1, slug = slug, title = title
        ));
    }

    let cat_nav = categories
        .iter()
        .map(|c| format!("<a href=\"/category/{}\">{}</a>", escape_html(&c.slug), escape_html(&c.name)))
        .collect::<Vec<_>>()
        .join("");

    format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>WARTATEK.ID — Portal Berita Nasional &amp; Teknologi</title>
<style>
  :root {{ --red:#b91c1c; --dark:#111827; --muted:#4b5563; --bg:#f3f4f6; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:system-ui,-apple-system,sans-serif;background:var(--bg);color:var(--dark);line-height:1.6}}
  .wp-preview-bar{{background:#111827;color:#e5e7eb;font-size:.8rem;padding:.5rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:.5rem}}
  .wp-preview-bar a{{color:#facc15;text-decoration:none;font-weight:700}}
  .masthead{{background:#fff;border-bottom:1px solid #e5e7eb;padding:1.25rem 1.5rem}}
  .masthead-inner{{max-width:1160px;margin:0 auto;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:1rem}}
  .logo{{font-family:Georgia,serif;font-size:2rem;font-weight:900;color:var(--red);letter-spacing:-.03em}}
  .nav-bar{{background:var(--dark);color:#fff}}
  .nav-inner{{max-width:1160px;margin:0 auto;padding:.65rem 1.5rem;display:flex;gap:1.25rem;flex-wrap:wrap}}
  .nav-inner a{{color:#f9fafb;text-decoration:none;font-size:.88rem;font-weight:700}} .nav-inner a:hover{{color:#fca5a5}}
  .ticker{{background:var(--red);color:#fff;font-size:.85rem;font-weight:700;padding:.45rem 1.5rem}}
  .ticker-inner{{max-width:1160px;margin:0 auto}}
  .wrap{{max-width:1160px;margin:1.75rem auto;padding:0 1.5rem;display:grid;grid-template-columns:2.1fr 1fr;gap:1.5rem}}
  @media(max-width:860px){{.wrap{{grid-template-columns:1fr}}}}
  .headline{{background:#fff;border-radius:10px;padding:1.75rem;border:1px solid #e5e7eb;margin-bottom:1.25rem}}
  .headline h1{{margin:.5rem 0;font-family:Georgia,serif;font-size:1.9rem;line-height:1.25}}
  .headline h1 a{{color:var(--dark);text-decoration:none}}
  .cat{{display:inline-block;background:#fee2e2;color:var(--red);font-size:.75rem;font-weight:800;padding:.2rem .6rem;border-radius:4px;text-transform:uppercase}}
  .mini-grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:1rem}}
  .mini-card{{background:#fff;border:1px solid #e5e7eb;border-radius:10px;padding:1.2rem}}
  .mini-card h3{{margin:.45rem 0;font-size:1.05rem}} .mini-card h3 a{{color:var(--dark);text-decoration:none}}
  .mini-card p{{margin:0;color:var(--muted);font-size:.88rem}}
  .side{{background:#fff;border:1px solid #e5e7eb;border-radius:10px;padding:1.35rem;height:fit-content}}
  .side h3{{margin:0 0 .85rem;border-bottom:2px solid var(--red);padding-bottom:.4rem}}
  .side ul{{list-style:none;padding:0;margin:0}} .side li{{padding:.65rem 0;border-bottom:1px solid #f3f4f6;font-size:.92rem}}
  .side li span{{color:var(--red);font-weight:900;margin-right:.35rem}} .side a{{color:var(--dark);text-decoration:none;font-weight:600}}
  footer{{background:var(--dark);color:#9ca3af;padding:2.5rem 1.5rem;margin-top:3rem}}
  .foot-inner{{max-width:1160px;margin:0 auto;display:flex;justify-content:space-between;flex-wrap:wrap;gap:1rem;font-size:.88rem}}
</style>
</head>
<body>
<div class="wp-preview-bar">
  <span>Preview Tema: <strong>Ovideas News (Free Edition)</strong> &mdash; Fitur Pro: Slot Iklan AdSense, Dark Reader &amp; Video News</span>
  <div><a href="/templates/download/news">Download ZIP (Gratis)</a> &middot; <a href="/templates">&larr; Kembali</a></div>
</div>
<div class="masthead"><div class="masthead-inner"><div class="logo">WARTATEK.ID</div><div style="color:var(--muted);font-size:.88rem">Independen &bull; Tajam &bull; Terpercaya</div></div></div>
<div class="nav-bar"><nav class="nav-inner"><a href="#">Beranda</a>{cat_nav}<a href="#terpopuler">Terpopuler</a></nav></div>
<div class="ticker"><div class="ticker-inner">TERKINI: {lead_title}</div></div>
<main class="wrap">
  <div>
    <article class="headline">
      <span class="cat">Berita Utama</span>
      <h1><a href="/post/{lead_slug}">{lead_title}</a></h1>
      <p style="color:var(--muted);margin:0">{lead_excerpt}</p>
    </article>
    <div class="mini-grid">{grid_html}</div>
  </div>
  <aside class="side" id="terpopuler">
    <h3>Berita Terpopuler</h3>
    <ul>{side_html}</ul>
  </aside>
</main>
<footer><div class="foot-inner"><strong>WARTATEK.ID &mdash; Portal Berita</strong><span>Redaksi &bull; Pedoman Media Siber &bull; Kontak</span></div></footer>
</body>
</html>"##,
        cat_nav = cat_nav,
        lead_title = lead_title,
        lead_slug = lead_slug,
        lead_excerpt = lead_excerpt,
        grid_html = grid_html,
        side_html = side_html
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
                <h3><a href="/post/{slug}">{title}</a></h3>
                <div class="authors">{author} &mdash; Vol. 4 No. 2 (2026)</div>
                <div class="doi">DOI: 10.5555/jtsi.2026.04.02.{num:03}</div>
                <p>{excerpt}</p>
                <a class="btn" href="/post/{slug}">PDF / Full Text</a>
                <button type="button" class="btn btn-sec" onclick="alert('@article{{ovideas{num},\n  title={{{title}}},\n  author={{{author}}},\n  year={{2026}}\n}}')">Cite (BibTeX)</button>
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
<title>Jurnal Teknologi &amp; Sistem Informasi (JTSI) — OJS Pro</title>
<style>
  :root {{ --teal:#0f5257; --accent:#0e7da7; --dark:#0f172a; --muted:#475569; --bg:#f8fafc; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:Georgia,serif;background:var(--bg);color:var(--dark);line-height:1.7}}
  .wp-preview-bar{{font-family:system-ui,sans-serif;background:#111827;color:#e5e7eb;font-size:.8rem;padding:.5rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:.5rem}}
  .wp-preview-bar a{{color:#facc15;text-decoration:none;font-weight:700}}
  header{{background:var(--teal);color:#fff;padding:2rem 1.5rem}}
  .head-inner{{max-width:1120px;margin:0 auto}}
  .ojs-nav{{background:#0a3a3e;font-family:system-ui,sans-serif}}
  .ojs-nav .inner{{max-width:1120px;margin:0 auto;padding:.65rem 1.5rem;display:flex;gap:1.25rem;flex-wrap:wrap}}
  .ojs-nav a{{color:#e2e8f0;text-decoration:none;font-size:.88rem;font-weight:600}}
  .wrap{{max-width:1120px;margin:2rem auto;padding:0 1.5rem;display:grid;grid-template-columns:2.2fr 1fr;gap:1.75rem}}
  @media(max-width:860px){{.wrap{{grid-template-columns:1fr}}}}
  .pro-search{{font-family:system-ui,sans-serif;width:100%;padding:.7rem 1rem;border:1px solid #cbd5e1;border-radius:8px;margin-bottom:1.25rem;font-size:.95rem}}
  .issue{{background:#fff;border:1px solid #cbd5e1;border-left:5px solid var(--teal);border-radius:8px;padding:1.4rem;margin-bottom:1.15rem}}
  .issue h3{{margin:0 0 .3rem}} .issue h3 a{{color:var(--teal);text-decoration:none}}
  .authors{{font-size:.9rem;color:var(--muted)}} .doi{{font-family:monospace;font-size:.83rem;color:var(--accent)}}
  .btn{{font-family:system-ui,sans-serif;display:inline-block;background:var(--teal);color:#fff;padding:.45rem .9rem;border-radius:6px;text-decoration:none;font-size:.84rem;font-weight:600;margin-top:.5rem;margin-right:.4rem;border:none;cursor:pointer}}
  .btn-sec{{background:#475569}}
  .ojs-side{{font-family:system-ui,sans-serif;display:flex;flex-direction:column;gap:1rem}}
  .side-box{{background:#fff;border:1px solid #cbd5e1;border-radius:8px;padding:1.2rem}}
  .side-box h4{{margin:0 0 .6rem;color:var(--teal)}}
  footer{{font-family:system-ui,sans-serif;background:var(--teal);color:#cbd5e1;padding:2rem 1.5rem;margin-top:3rem;font-size:.88rem}}
  .foot-inner{{max-width:1120px;margin:0 auto;display:flex;justify-content:space-between;flex-wrap:wrap;gap:1rem}}
</style>
</head>
<body>
<div class="wp-preview-bar">
  <span>Preview Tema: <strong>Ovideas OJS Journal (Pro &mdash; Fitur Lengkap Aktif)</strong></span>
  <div><a href="/templates/license/ojs">Beli Lisensi Pro</a> &middot; <a href="/templates">&larr; Kembali</a></div>
</div>
<header>
  <div class="head-inner">
    <h1 style="margin:0;font-size:1.75rem">Jurnal Teknologi &amp; Sistem Informasi (JTSI)</h1>
    <p style="margin:.3rem 0 0;opacity:.9;font-family:system-ui,sans-serif;font-size:.9rem">e-ISSN: 2987-1024 &bull; p-ISSN: 2987-1016 &bull; {cat_count} Bidang Fokus &bull; Terbitan Vol. 4 No. 2 (2026)</p>
  </div>
</header>
<div class="ojs-nav"><nav class="inner"><a href="#">Current Issue</a><a href="#">Archives</a><a href="#">Editorial Team</a><a href="#">Author Guidelines</a><a href="#">Indexing</a></nav></div>
<main class="wrap">
  <div>
    <input type="search" class="pro-search" placeholder="Cari artikel jurnal berdasarkan judul (Fitur Pro)..." oninput="filterIssues(this.value)">
    {articles}
  </div>
  <aside class="ojs-side">
    <div class="side-box">
      <h4>Submit Manuscript</h4>
      <p style="font-size:.88rem;color:var(--muted);margin:0 0 .85rem">Kirimkan naskah riset orisinal Anda untuk edisi berikutnya.</p>
      <a href="/templates/license/ojs" class="btn" style="display:block;text-align:center">Make a Submission</a>
    </div>
    <div class="side-box">
      <h4>Indexed By</h4>
      <p style="font-size:.88rem;color:var(--muted);margin:0">Google Scholar &bull; SINTA 2 &bull; Crossref DOI &bull; Garuda Kemdikbud</p>
    </div>
  </aside>
</main>
<footer><div class="foot-inner"><span>Diterbitkan oleh Lembaga Penerbitan Riset Nusantara</span><span>OJS Journal Pro Theme</span></div></footer>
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
                <button type="button" class="btn" style="width:100%;border:none;cursor:pointer" onclick="addCart('{title}', {price})">+ Tambah ke Keranjang</button>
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
<title>NusaMart — Toko Online Modern (E-Commerce Pro)</title>
<style>
  :root {{ --brand:#0f766e; --accent:#14b8a6; --dark:#0f172a; --muted:#475569; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:system-ui,-apple-system,sans-serif;background:#f8fafc;color:var(--dark)}}
  .wp-preview-bar{{background:#111827;color:#e5e7eb;font-size:.8rem;padding:.5rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:.5rem}}
  .wp-preview-bar a{{color:#facc15;text-decoration:none;font-weight:700}}
  .promo-top{{background:var(--brand);color:#fff;text-align:center;font-size:.82rem;padding:.4rem;font-weight:600}}
  header{{background:#fff;border-bottom:1px solid #e2e8f0;padding:1rem 1.5rem}}
  .head-inner{{max-width:1160px;margin:0 auto;display:flex;justify-content:space-between;align-items:center;gap:1rem;flex-wrap:wrap}}
  .store-nav{{display:flex;gap:1.15rem;font-size:.9rem;font-weight:600;color:var(--muted)}}
  .hero-store{{max-width:1160px;margin:1.5rem auto 0;padding:0 1.5rem}}
  .hero-box{{background:linear-gradient(120deg,#0f766e,#0d9488);color:#fff;border-radius:16px;padding:2.5rem 2rem}}
  .wrap{{max-width:1160px;margin:2rem auto;padding:0 1.5rem}}
  .cat-pill{{display:inline-block;background:#ccfbf1;color:var(--brand);padding:.25rem .75rem;border-radius:999px;font-size:.8rem;font-weight:700;margin-right:.35rem}}
  .grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:1.25rem;margin-top:1rem}}
  .prod{{background:#fff;border:1px solid #e2e8f0;border-radius:12px;padding:1.25rem}}
  .thumb{{height:140px;border-radius:8px;background:linear-gradient(135deg,#ccfbf1,#99f6e4);display:flex;align-items:center;justify-content:center;font-weight:800;color:var(--brand);margin-bottom:1rem}}
  .price{{font-size:1.1rem;font-weight:800;color:var(--brand);margin:.4rem 0}}
  .btn{{display:block;text-align:center;background:var(--brand);color:#fff;padding:.65rem;border-radius:8px;text-decoration:none;font-weight:700}}
  footer{{background:#0f172a;color:#cbd5e1;padding:2.5rem 1.5rem;margin-top:3.5rem;font-size:.88rem}}
  .foot-inner{{max-width:1160px;margin:0 auto;display:flex;justify-content:space-between;flex-wrap:wrap;gap:1rem}}
</style>
</head>
<body>
<div class="wp-preview-bar">
  <span>Preview Tema: <strong>Ovideas Commerce (Pro &mdash; Keranjang &amp; Checkout Aktif)</strong></span>
  <div><a href="/templates/license/ecommerce">Beli Lisensi Pro</a> &middot; <a href="/templates">&larr; Kembali</a></div>
</div>
<div class="promo-top">Gratis Ongkir ke Seluruh Indonesia untuk Pembelian Hari Ini</div>
<header>
  <div class="head-inner">
    <strong style="font-size:1.35rem;color:var(--brand)">NusaMart</strong>
    <div class="store-nav"><span>Katalog</span><span>Promo</span><span>Lacak Pesanan</span></div>
    <span id="cart-badge" style="font-weight:800;color:var(--brand)">Keranjang (0 item &bull; Rp 0)</span>
  </div>
</header>
<div class="hero-store"><div class="hero-box"><h1 style="margin:0 0 .5rem">Belanja Produk Digital &amp; Fisik Lebih Cepat</h1><p style="margin:0;opacity:.92">Etalase toko online responsif dengan keranjang belanja interaktif dan checkout instan.</p></div></div>
<main class="wrap">
  <h2>Katalog Produk Unggulan</h2>
  <div>{cat_badges}</div>
  <div class="grid">{items_html}</div>
</main>
<footer><div class="foot-inner"><strong>NusaMart Official Store</strong><span>Pembayaran Aman &bull; Pengiriman Nasional &bull; Bantuan Pelanggan</span></div></footer>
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
        "# Ovideas Theme (Free Edition): {}\n\nCara Pakai di Ovideas CMS:\n1. Jalankan Ovideas CMS di server Anda.\n2. Masuk ke /admin/themes lalu import ZIP ini atau klik Aktifkan Tema.\n3. Versi gratis menyediakan tampilan web lengkap; fitur lanjutan tersedia di edisi Pro.\n",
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
