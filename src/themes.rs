use crate::models::{CategoryItem, PluginItem, PostSummary};

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Renders a complete, modern standalone website preview for each theme slug using live SQLite data
/// enriched with realistic showcase entries and editorial photography.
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

fn merge_showcase_posts(posts: &[PostSummary], defaults: &[(&str, &str, &str, &str)]) -> Vec<(String, String, String, String, String)> {
    let mut items = Vec::new();
    for p in posts.iter().take(6) {
        items.push((
            p.title.clone(),
            p.excerpt.clone(),
            p.category_name.clone().unwrap_or_else(|| "Umum".to_string()),
            p.published_at.clone().unwrap_or_else(|| "14 Des 2026".to_string()),
            format!("/post/{}", p.slug),
        ));
    }
    for (title, excerpt, cat, date) in defaults {
        if items.len() >= 6 {
            break;
        }
        items.push((
            (*title).to_string(),
            (*excerpt).to_string(),
            (*cat).to_string(),
            (*date).to_string(),
            "#".to_string(),
        ));
    }
    items
}

fn render_university(posts: &[PostSummary], categories: &[CategoryItem]) -> String {
    let sample = [
        (
            "Penerimaan Mahasiswa Baru Gelombang I Tahun Akademik 2027/2028 Resmi Dibuka",
            "Universitas Nusantara membuka jalur prestasi akademik, riset, dan beasiswa penuh bagi calon mahasiswa di 35 program studi.",
            "Admisi",
            "12 Des 2026",
        ),
        (
            "Tim Riset Informatika Raih Medali Emas Kompetisi Inovasi AI Nasional",
            "Purwarupa sistem deteksi dini bencana berbasis sensor IoT berhasil menyisihkan 120 tim perguruan tinggi se-Indonesia.",
            "Prestasi",
            "10 Des 2026",
        ),
        (
            "Kolaborasi Pertukaran Pelajar dengan 12 Universitas Mitra di Asia & Eropa",
            "Program mobilitas internasional semester genap memberikan kesempatan riset dan kredit transfer penuh bagi mahasiswa aktif.",
            "Internasional",
            "08 Des 2026",
        ),
    ];

    let items = merge_showcase_posts(posts, &sample);
    let mut cards = String::new();
    for (idx, (title, excerpt, cat, date, href)) in items.iter().take(3).enumerate() {
        let img = if idx % 2 == 0 { "/static/previews/campus.jpg" } else { "/static/previews/journal.jpg" };
        cards.push_str(&format!(
            r##"<article class="news-card">
                <div class="news-img-wrap"><img src="{img}" alt="{title}"><span class="news-tag">{cat}</span></div>
                <div class="news-body">
                    <div class="news-date">{date}</div>
                    <h3><a href="{href}">{title}</a></h3>
                    <p>{excerpt}</p>
                </div>
            </article>"##,
            img = img,
            cat = escape_html(cat),
            date = escape_html(date),
            href = escape_html(href),
            title = escape_html(title),
            excerpt = escape_html(excerpt)
        ));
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
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@400;500;600;700;800&display=swap" rel="stylesheet">
<style>
  :root {{ --navy:#0b2545; --blue:#134074; --sky:#0ea5e9; --gold:#facc15; --bg:#f8fafc; --text:#0f172a; --muted:#475569; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:'Plus Jakarta Sans',system-ui,sans-serif;color:var(--text);background:var(--bg);line-height:1.65}}
  .wp-preview-bar{{background:#090d16;color:#e5e7eb;font-size:.8rem;padding:.55rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:.5rem;border-bottom:1px solid #1e293b}}
  .wp-preview-bar a{{color:var(--gold);text-decoration:none;font-weight:700}}
  .top-strip{{background:var(--navy);color:#cbd5e1;font-size:.78rem;padding:.45rem 1.5rem}}
  .top-strip .inner{{max-width:1200px;margin:0 auto;display:flex;justify-content:space-between;flex-wrap:wrap;gap:.5rem}}
  header{{background:rgba(255,255,255,.96);backdrop-filter:blur(8px);border-bottom:1px solid #e2e8f0;position:sticky;top:0;z-index:20}}
  .nav-inner{{max-width:1200px;margin:0 auto;padding:.85rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:1rem}}
  .univ-brand{{display:flex;align-items:center;gap:.8rem;text-decoration:none;color:var(--navy)}}
  .crest{{width:44px;height:44px;border-radius:12px;background:linear-gradient(135deg,var(--navy),var(--blue));color:var(--gold);display:flex;align-items:center;justify-content:center;font-weight:800;font-size:1.1rem;box-shadow:0 4px 12px rgba(11,37,69,.2)}}
  .univ-brand strong{{display:block;font-size:1.08rem;line-height:1.2}} .univ-brand small{{color:var(--muted);font-size:.75rem}}
  nav{{display:flex;gap:1.3rem;flex-wrap:wrap;align-items:center}}
  nav a{{text-decoration:none;color:var(--text);font-weight:600;font-size:.9rem}} nav a:hover{{color:var(--blue)}}
  .nav-cta{{background:var(--navy);color:#fff !important;padding:.5rem 1rem;border-radius:8px}}
  .hero{{position:relative;min-height:480px;display:flex;align-items:center;color:#fff;overflow:hidden}}
  .hero-bg{{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;z-index:0}}
  .hero-overlay{{position:absolute;inset:0;background:linear-gradient(95deg,rgba(11,37,69,.92) 0%,rgba(19,64,116,.78) 55%,rgba(11,37,69,.35) 100%);z-index:1}}
  .hero-inner{{position:relative;z-index:2;max-width:1200px;width:100%;margin:0 auto;padding:4rem 1.5rem;display:grid;grid-template-columns:1.35fr 1fr;gap:2.5rem;align-items:center}}
  @media(max-width:860px){{.hero-inner{{grid-template-columns:1fr}}}}
  .hero-badge{{display:inline-block;background:rgba(250,204,21,.18);border:1px solid rgba(250,204,21,.45);color:var(--gold);padding:.3rem .8rem;border-radius:999px;font-size:.78rem;font-weight:700;margin-bottom:.9rem}}
  .hero h1{{font-size:clamp(2rem,3.8vw,3.1rem);line-height:1.12;margin:0 0 1rem;font-weight:800;letter-spacing:-.02em}}
  .hero p{{color:#e2e8f0;margin:0 0 1.6rem;max-width:560px;font-size:1.02rem}}
  .btn-gold{{display:inline-block;background:var(--gold);color:#0f172a;padding:.85rem 1.5rem;border-radius:10px;font-weight:800;text-decoration:none;box-shadow:0 10px 24px -8px rgba(0,0,0,.45)}}
  .stats-box{{background:rgba(255,255,255,.12);backdrop-filter:blur(12px);border:1px solid rgba(255,255,255,.22);border-radius:18px;padding:1.6rem;display:grid;grid-template-columns:1fr 1fr;gap:1.1rem}}
  .stats-box div strong{{display:block;font-size:1.65rem;color:var(--gold);font-weight:800}} .stats-box div span{{font-size:.82rem;color:#f1f5f9}}
  .section{{max-width:1200px;margin:3.5rem auto;padding:0 1.5rem}}
  .sec-head{{display:flex;justify-content:space-between;align-items:flex-end;margin-bottom:1.5rem;flex-wrap:wrap;gap:1rem}}
  .sec-title{{margin:0;font-size:1.7rem;color:var(--navy);font-weight:800;letter-spacing:-.02em}}
  .fac-grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:1.25rem}}
  .fac-card{{background:#fff;border:1px solid #e2e8f0;border-top:4px solid var(--blue);border-radius:14px;padding:1.5rem;box-shadow:0 4px 16px -8px rgba(15,23,42,.08)}}
  .fac-card h3{{margin:0 0 .45rem;color:var(--navy);font-size:1.08rem}} .fac-card p{{margin:0;color:var(--muted);font-size:.9rem}}
  .news-grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:1.35rem}}
  .news-card{{background:#fff;border:1px solid #e2e8f0;border-radius:16px;overflow:hidden;box-shadow:0 4px 18px -10px rgba(15,23,42,.1);transition:transform .15s ease}}
  .news-card:hover{{transform:translateY(-3px)}}
  .news-img-wrap{{position:relative;height:190px;overflow:hidden}}
  .news-img-wrap img{{width:100%;height:100%;object-fit:cover;display:block}}
  .news-tag{{position:absolute;top:12px;left:12px;background:var(--navy);color:#fff;font-size:.74rem;font-weight:700;padding:.25rem .7rem;border-radius:999px}}
  .news-body{{padding:1.35rem}} .news-date{{font-size:.78rem;color:var(--muted);font-weight:600}}
  .news-body h3{{margin:.4rem 0 .5rem;font-size:1.1rem;line-height:1.35}} .news-body h3 a{{color:var(--navy);text-decoration:none}}
  .news-body p{{margin:0;color:var(--muted);font-size:.9rem}}
  footer{{background:var(--navy);color:#cbd5e1;padding:3.5rem 1.5rem;margin-top:4rem}}
  .foot-grid{{max-width:1200px;margin:0 auto;display:grid;grid-template-columns:2fr 1fr 1fr 1fr;gap:2rem}}
  @media(max-width:860px){{.foot-grid{{grid-template-columns:1fr}}}}
  footer h4{{color:#fff;margin:0 0 .85rem;font-size:1rem}} footer a{{display:block;color:#cbd5e1;text-decoration:none;margin-bottom:.4rem;font-size:.88rem}}
</style>
</head>
<body>
<div class="wp-preview-bar">
  <span>Preview Tema: <strong>Ovideas University (Free Edition)</strong> &mdash; Fitur Pro: Portal PMB Online &amp; Direktori Dosen</span>
  <div><a href="/templates/download/university">Download ZIP (Gratis)</a> &middot; <a href="/templates">&larr; Kembali</a></div>
</div>
<div class="top-strip"><div class="inner"><span>Admisi &amp; Informasi Akademik: (021) 555-0192 &bull; humas@nusantara.ac.id</span><span>Portal Mahasiswa &bull; E-Library &bull; Jurnal Riset</span></div></div>
<header>
  <div class="nav-inner">
    <a href="#" class="univ-brand"><div class="crest">UN</div><div><strong>Universitas Nusantara</strong><small>Unggul, Berintegritas, Mendunia</small></div></a>
    <nav>
      <a href="#fakultas">Fakultas</a>
      <a href="#berita">Berita</a>
      {cat_links}
      <a href="#kontak" class="nav-cta">Pendaftaran PMB</a>
    </nav>
  </div>
</header>
<section class="hero">
  <img src="/static/previews/campus.jpg" alt="Kampus Universitas Nusantara" class="hero-bg">
  <div class="hero-overlay"></div>
  <div class="hero-inner">
    <div>
      <span class="hero-badge">Akreditasi Institusi Unggul</span>
      <h1>Membentuk Pemimpin &amp; Inovator Berdaya Saing Global</h1>
      <p>Temukan 35+ program studi terakreditasi dengan kurikulum berbasis riset, kolaborasi industri internasional, dan program beasiswa penuh.</p>
      <a href="#fakultas" class="btn-gold">Jelajahi Program Studi</a>
    </div>
    <div class="stats-box">
      <div><strong>35+</strong><span>Program Studi</span></div>
      <div><strong>18.400</strong><span>Mahasiswa Aktif</span></div>
      <div><strong>94%</strong><span>Serapan Lulusan</span></div>
      <div><strong>#12</strong><span>Peringkat Riset Nasional</span></div>
    </div>
  </div>
</section>
<section class="section" id="fakultas">
  <div class="sec-head"><h2 class="sec-title">Fakultas &amp; Sekolah Vokasi</h2></div>
  <div class="fac-grid">
    <div class="fac-card"><h3>Fakultas Teknik &amp; Informatika</h3><p>Informatika, Sistem Informasi, Teknik Elektro, dan Sains Data Terapan.</p></div>
    <div class="fac-card"><h3>Fakultas Ekonomi &amp; Bisnis</h3><p>Manajemen Digital, Akuntansi Publik, dan Kewirausahaan Global.</p></div>
    <div class="fac-card"><h3>Fakultas Ilmu Sosial &amp; Hukum</h3><p>Ilmu Hukum, Administrasi Publik, dan Ilmu Komunikasi Digital.</p></div>
    <div class="fac-card"><h3>Sekolah Pascasarjana</h3><p>Program Magister dan Doktor lintas disiplin ilmu riset terapan.</p></div>
  </div>
</section>
<section class="section" id="berita">
  <div class="sec-head"><h2 class="sec-title">Berita &amp; Pengumuman Kampus</h2></div>
  <div class="news-grid">{cards}</div>
</section>
<footer id="kontak">
  <div class="foot-grid">
    <div><h4>Universitas Nusantara</h4><p style="font-size:.88rem;margin:0">Jl. Pendidikan Raya No. 10, Kampus Terpadu Nusantara. Melayani pendidikan tinggi berkualitas sejak 1988.</p></div>
    <div><h4>Akademik</h4><a href="#fakultas">Program Sarjana</a><a href="#fakultas">Pascasarjana</a><a href="#berita">Kalender Akademik</a></div>
    <div><h4>Layanan</h4><a href="#berita">Beasiswa</a><a href="#berita">Perpustakaan</a><a href="#kontak">Admisi PMB</a></div>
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
    let sample = [
        (
            "Transformasi Media Digital: Kecepatan & Kepercayaan Jadi Kunci Utama Pembaca",
            "Redaksi modern kini memprioritaskan pengalaman baca bebas gangguan iklan berat dan waktu muat di bawah satu detik.",
            "Teknologi",
            "14 Des 2026",
        ),
        (
            "Ekonomi Digital Asia Tenggara Diproyeksikan Tumbuh 22% pada Tahun Mendatang",
            "Sektor layanan cloud, pembayaran digital, dan pendidikan daring menjadi motor pertumbuhan terbesar.",
            "Ekonomi",
            "13 Des 2026",
        ),
        (
            "Inovasi Infrastruktur Kota Pintar Mulai Diterapkan di Lima Kota Metropolitan",
            "Integrasi sensor lalu lintas dan layanan publik berbasis web memangkas waktu tunggu warga hingga 40 persen.",
            "Nasional",
            "12 Des 2026",
        ),
        (
            "Jurnalisme Data: Cara Baru Menyajikan Liputan Investigasi yang Interaktif",
            "Visualisasi data terbuka membantu publik memahami kebijakan anggaran secara transparan dan akurat.",
            "Opini",
            "11 Des 2026",
        ),
    ];

    let items = merge_showcase_posts(posts, &sample);
    let (lead_title, lead_excerpt, lead_cat, lead_date, lead_href) = &items[0];

    let mut grid_html = String::new();
    let mut side_html = String::new();
    for (idx, (title, excerpt, cat, date, href)) in items.iter().enumerate() {
        if idx > 0 && idx <= 4 {
            let img = if idx % 2 == 1 { "/static/previews/campus.jpg" } else { "/static/previews/journal.jpg" };
            grid_html.push_str(&format!(
                r##"<article class="mini-card">
                    <img src="{img}" alt="{title}" class="mini-img">
                    <div class="mini-body">
                        <span class="cat">{cat}</span> <small class="date">{date}</small>
                        <h3><a href="{href}">{title}</a></h3>
                        <p>{excerpt}</p>
                    </div>
                </article>"##,
                img = img, cat = escape_html(cat), date = escape_html(date),
                href = escape_html(href), title = escape_html(title), excerpt = escape_html(excerpt)
            ));
        }
        side_html.push_str(&format!(
            "<li><span class=\"num\">0{n}</span><div><a href=\"{href}\">{title}</a><small>{cat} &bull; {date}</small></div></li>",
            n = idx + 1, href = escape_html(href), title = escape_html(title), cat = escape_html(cat), date = escape_html(date)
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
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=Merriweather:wght@700;900&family=Plus+Jakarta+Sans:wght@400;600;700;800&display=swap" rel="stylesheet">
<style>
  :root {{ --red:#dc2626; --dark:#0f172a; --muted:#475569; --bg:#f1f5f9; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:'Plus Jakarta Sans',system-ui,sans-serif;background:var(--bg);color:var(--dark);line-height:1.6}}
  .wp-preview-bar{{background:#090d16;color:#e5e7eb;font-size:.8rem;padding:.55rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:.5rem}}
  .wp-preview-bar a{{color:#facc15;text-decoration:none;font-weight:700}}
  .masthead{{background:#fff;border-bottom:1px solid #e2e8f0;padding:1.25rem 1.5rem}}
  .masthead-inner{{max-width:1200px;margin:0 auto;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:1rem}}
  .logo{{font-family:'Merriweather',Georgia,serif;font-size:2.1rem;font-weight:900;color:var(--red);letter-spacing:-.03em}}
  .nav-bar{{background:var(--dark);color:#fff}}
  .nav-inner{{max-width:1200px;margin:0 auto;padding:.7rem 1.5rem;display:flex;gap:1.35rem;flex-wrap:wrap}}
  .nav-inner a{{color:#f8fafc;text-decoration:none;font-size:.88rem;font-weight:700}} .nav-inner a:hover{{color:#fca5a5}}
  .ticker{{background:var(--red);color:#fff;font-size:.84rem;font-weight:700;padding:.5rem 1.5rem}}
  .ticker-inner{{max-width:1200px;margin:0 auto}}
  .wrap{{max-width:1200px;margin:2rem auto;padding:0 1.5rem;display:grid;grid-template-columns:2.15fr 1fr;gap:1.75rem}}
  @media(max-width:900px){{.wrap{{grid-template-columns:1fr}}}}
  .headline{{background:#fff;border-radius:16px;overflow:hidden;border:1px solid #e2e8f0;margin-bottom:1.5rem;box-shadow:0 6px 22px -12px rgba(15,23,42,.12)}}
  .headline-img{{width:100%;height:340px;object-fit:cover;display:block}}
  .headline-body{{padding:1.65rem}}
  .headline h1{{margin:.5rem 0 .65rem;font-family:'Merriweather',Georgia,serif;font-size:1.85rem;line-height:1.3}}
  .headline h1 a{{color:var(--dark);text-decoration:none}}
  .cat{{display:inline-block;background:#fee2e2;color:var(--red);font-size:.72rem;font-weight:800;padding:.2rem .6rem;border-radius:6px;text-transform:uppercase}}
  .date{{color:var(--muted);font-size:.78rem;margin-left:.4rem;font-weight:600}}
  .mini-grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:1.2rem}}
  .mini-card{{background:#fff;border:1px solid #e2e8f0;border-radius:14px;overflow:hidden}}
  .mini-img{{width:100%;height:155px;object-fit:cover;display:block}}
  .mini-body{{padding:1.15rem}}
  .mini-card h3{{margin:.45rem 0;font-size:1.05rem;line-height:1.35}} .mini-card h3 a{{color:var(--dark);text-decoration:none}}
  .mini-card p{{margin:0;color:var(--muted);font-size:.87rem}}
  .side{{background:#fff;border:1px solid #e2e8f0;border-radius:16px;padding:1.4rem;height:fit-content}}
  .side h3{{margin:0 0 .9rem;border-bottom:3px solid var(--red);padding-bottom:.45rem;font-size:1.1rem}}
  .side ul{{list-style:none;padding:0;margin:0}} .side li{{padding:.8rem 0;border-bottom:1px solid #f1f5f9;display:flex;gap:.75rem;align-items:flex-start}}
  .side li:last-child{{border-bottom:none}}
  .num{{color:var(--red);font-weight:900;font-size:1.1rem;line-height:1.2}}
  .side a{{color:var(--dark);text-decoration:none;font-weight:700;font-size:.93rem;display:block;line-height:1.35}}
  .side small{{color:var(--muted);font-size:.76rem}}
  footer{{background:var(--dark);color:#94a3b8;padding:3rem 1.5rem;margin-top:3.5rem}}
  .foot-inner{{max-width:1200px;margin:0 auto;display:grid;grid-template-columns:2fr 1fr 1fr;gap:2rem;font-size:.88rem}}
  @media(max-width:768px){{.foot-inner{{grid-template-columns:1fr}}}}
</style>
</head>
<body>
<div class="wp-preview-bar">
  <span>Preview Tema: <strong>Ovideas News (Free Edition)</strong> &mdash; Fitur Pro: Slot Iklan, Dark Reader &amp; Video News</span>
  <div><a href="/templates/download/news">Download ZIP (Gratis)</a> &middot; <a href="/templates">&larr; Kembali</a></div>
</div>
<div class="masthead"><div class="masthead-inner"><div class="logo">WARTATEK.ID</div><div style="color:var(--muted);font-size:.88rem;font-weight:600">Edisi Senin, 14 Desember 2026 &bull; Independen &amp; Terpercaya</div></div></div>
<div class="nav-bar"><nav class="nav-inner"><a href="#">Beranda</a><a href="#">Nasional</a><a href="#">Teknologi</a><a href="#">Ekonomi</a>{cat_nav}<a href="#terpopuler">Terpopuler</a></nav></div>
<div class="ticker"><div class="ticker-inner">TERKINI: {lead_title}</div></div>
<main class="wrap">
  <div>
    <article class="headline">
      <img src="/static/previews/news.jpg" alt="{lead_title}" class="headline-img">
      <div class="headline-body">
        <span class="cat">{lead_cat}</span> <small class="date">{lead_date}</small>
        <h1><a href="{lead_href}">{lead_title}</a></h1>
        <p style="color:var(--muted);margin:0">{lead_excerpt}</p>
      </div>
    </article>
    <div class="mini-grid">{grid_html}</div>
  </div>
  <aside class="side" id="terpopuler">
    <h3>Berita Terpopuler</h3>
    <ul>{side_html}</ul>
  </aside>
</main>
<footer><div class="foot-inner"><div><strong style="color:#fff">WARTATEK.ID</strong><p style="margin:.4rem 0 0">Portal berita nasional, teknologi, dan ekonomi digital terpercaya.</p></div><div><strong style="color:#fff">Rubrik</strong><br>Nasional &bull; Teknologi &bull; Ekonomi</div><div><strong style="color:#fff">Redaksi</strong><br>Tentang Kami &bull; Pedoman Media Siber</div></div></footer>
</body>
</html>"##,
        cat_nav = cat_nav,
        lead_title = escape_html(lead_title),
        lead_href = escape_html(lead_href),
        lead_cat = escape_html(lead_cat),
        lead_date = escape_html(lead_date),
        lead_excerpt = escape_html(lead_excerpt),
        grid_html = grid_html,
        side_html = side_html
    )
}

fn render_ojs_pro(posts: &[PostSummary], categories: &[CategoryItem]) -> String {
    let sample = [
        (
            "Optimasi Latensi Server-Side Rendering pada Portal Akademik Bertrafik Tinggi",
            "Penelitian ini mengevaluasi performa memori dan kecepatan respons halaman jurnal ilmiah menggunakan arsitektur modern.",
            "Sistem Informasi",
            "14 Des 2026",
        ),
        (
            "Model Klasifikasi Sitasi Otomatis Berbasis Pemrosesan Bahasa Alami",
            "Pendekatan transformer ringan untuk mengekstrak metadata referensi karya ilmiah berbahasa Indonesia secara akurat.",
            "Kecerdasan Buatan",
            "10 Des 2026",
        ),
        (
            "Integrasi Standar Metadata Crossref DOI dan Indeksasi Repositori Kampus",
            "Analisis kompatibilitas protokol OAI-PMH untuk mempercepat visibilitas publikasi peneliti di tingkat global.",
            "Perpustakaan Digital",
            "06 Des 2026",
        ),
    ];
    let items = merge_showcase_posts(posts, &sample);

    let mut articles = String::new();
    for (idx, (title, excerpt, cat, date, href)) in items.iter().enumerate() {
        let num = idx + 1;
        let t_esc = escape_html(title);
        articles.push_str(&format!(
            r##"<div class="issue" data-title="{title_lc}">
                <div class="issue-top"><span class="badge-ojs">{cat}</span> <span>{date}</span></div>
                <h3><a href="{href}">{title}</a></h3>
                <div class="authors">Tim Peneliti Nusantara &mdash; Vol. 4 No. 2 (2026)</div>
                <div class="doi">DOI: 10.5555/jtsi.2026.04.02.{num:03}</div>
                <p>{excerpt}</p>
                <a class="btn" href="{href}">PDF / Full Text</a>
                <button type="button" class="btn btn-sec" onclick="alert('@article{{ovideas{num},\n  title={{{title}}},\n  journal={{JTSI}},\n  year={{2026}}\n}}')">Cite (BibTeX)</button>
            </div>"##,
            title_lc = t_esc.to_lowercase(),
            cat = escape_html(cat),
            date = escape_html(date),
            href = escape_html(href),
            title = t_esc,
            num = num,
            excerpt = escape_html(excerpt)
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
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=Merriweather:wght@700;900&family=Plus+Jakarta+Sans:wght@400;600;700;800&display=swap" rel="stylesheet">
<style>
  :root {{ --teal:#0f5257; --accent:#0e7da7; --dark:#0f172a; --muted:#475569; --bg:#f8fafc; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:'Plus Jakarta Sans',system-ui,sans-serif;background:var(--bg);color:var(--dark);line-height:1.65}}
  .wp-preview-bar{{background:#090d16;color:#e5e7eb;font-size:.8rem;padding:.55rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:.5rem}}
  .wp-preview-bar a{{color:#facc15;text-decoration:none;font-weight:700}}
  .hero-ojs{{position:relative;color:#fff;overflow:hidden}}
  .hero-ojs img{{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;z-index:0}}
  .hero-ojs .overlay{{position:absolute;inset:0;background:linear-gradient(120deg,rgba(15,82,87,.95),rgba(10,58,62,.85));z-index:1}}
  .head-inner{{position:relative;z-index:2;max-width:1160px;margin:0 auto;padding:2.75rem 1.5rem}}
  .head-inner h1{{font-family:'Merriweather',Georgia,serif;margin:0;font-size:1.95rem}}
  .ojs-nav{{background:#0a3a3e}}
  .ojs-nav .inner{{max-width:1160px;margin:0 auto;padding:.7rem 1.5rem;display:flex;gap:1.35rem;flex-wrap:wrap}}
  .ojs-nav a{{color:#e2e8f0;text-decoration:none;font-size:.88rem;font-weight:700}}
  .wrap{{max-width:1160px;margin:2rem auto;padding:0 1.5rem;display:grid;grid-template-columns:2.2fr 1fr;gap:1.75rem}}
  @media(max-width:860px){{.wrap{{grid-template-columns:1fr}}}}
  .pro-search{{width:100%;padding:.75rem 1rem;border:1px solid #cbd5e1;border-radius:10px;margin-bottom:1.25rem;font-size:.95rem;background:#fff}}
  .issue{{background:#fff;border:1px solid #e2e8f0;border-left:5px solid var(--teal);border-radius:12px;padding:1.5rem;margin-bottom:1.15rem;box-shadow:0 2px 10px -4px rgba(15,23,42,.06)}}
  .issue-top{{display:flex;justify-content:space-between;font-size:.78rem;color:var(--muted);margin-bottom:.4rem}}
  .badge-ojs{{background:#ccfbf1;color:var(--teal);padding:.15rem .55rem;border-radius:999px;font-weight:700}}
  .issue h3{{margin:0 0 .35rem;font-family:'Merriweather',Georgia,serif;font-size:1.15rem}} .issue h3 a{{color:var(--teal);text-decoration:none}}
  .authors{{font-size:.88rem;color:var(--muted)}} .doi{{font-family:monospace;font-size:.82rem;color:var(--accent);margin:.25rem 0}}
  .btn{{display:inline-block;background:var(--teal);color:#fff;padding:.5rem .95rem;border-radius:8px;text-decoration:none;font-size:.84rem;font-weight:700;margin-top:.5rem;margin-right:.4rem;border:none;cursor:pointer}}
  .btn-sec{{background:#475569}}
  .ojs-side{{display:flex;flex-direction:column;gap:1.15rem}}
  .side-box{{background:#fff;border:1px solid #e2e8f0;border-radius:12px;padding:1.3rem}}
  .side-box h4{{margin:0 0 .6rem;color:var(--teal)}}
  footer{{background:var(--teal);color:#cbd5e1;padding:2.5rem 1.5rem;margin-top:3rem;font-size:.88rem}}
  .foot-inner{{max-width:1160px;margin:0 auto;display:flex;justify-content:space-between;flex-wrap:wrap;gap:1rem}}
</style>
</head>
<body>
<div class="wp-preview-bar">
  <span>Preview Tema: <strong>Ovideas OJS Journal (Pro &mdash; Fitur Lengkap Aktif)</strong></span>
  <div><a href="/templates/license/ojs">Beli Lisensi Pro</a> &middot; <a href="/templates">&larr; Kembali</a></div>
</div>
<header class="hero-ojs">
  <img src="/static/previews/journal.jpg" alt="Jurnal Ilmiah">
  <div class="overlay"></div>
  <div class="head-inner">
    <h1>Jurnal Teknologi &amp; Sistem Informasi (JTSI)</h1>
    <p style="margin:.4rem 0 0;opacity:.92;font-size:.92rem">e-ISSN: 2987-1024 &bull; p-ISSN: 2987-1016 &bull; {cat_count} Bidang Fokus &bull; Terbitan Vol. 4 No. 2 (2026)</p>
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
      <img src="/static/previews/journal.jpg" alt="Cover Jurnal" style="width:100%;height:150px;object-fit:cover;border-radius:8px;margin-bottom:.85rem">
      <h4>Submit Manuscript</h4>
      <p style="font-size:.88rem;color:var(--muted);margin:0 0 .85rem">Kirimkan naskah riset orisinal Anda untuk edisi Vol. 5 No. 1.</p>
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

fn render_ecommerce_pro(_posts: &[PostSummary], categories: &[CategoryItem]) -> String {
    let products = [
        ("Headphone Wireless Studio ANC", "Audio", 1_450_000u64, "/static/previews/store.jpg"),
        ("Smartwatch Titanium Series 4", "Wearable", 2_190_000u64, "/static/previews/store.jpg"),
        ("Wireless Charging Pad Pro", "Aksesoris", 490_000u64, "/static/previews/store.jpg"),
        ("Earbuds Acoustic Matte Edition", "Audio", 890_000u64, "/static/previews/store.jpg"),
    ];

    let mut items_html = String::new();
    for (title, cat, price, img) in products {
        items_html.push_str(&format!(
            r##"<div class="prod">
                <img src="{img}" alt="{title}" class="thumb">
                <span class="cat-badge">{cat}</span>
                <strong>{title}</strong>
                <div class="price">Rp {price}</div>
                <button type="button" class="btn" style="width:100%;border:none;cursor:pointer" onclick="addCart('{title}', {price})">+ Tambah ke Keranjang</button>
            </div>"##,
            img = img,
            cat = cat,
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
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@400;600;700;800&display=swap" rel="stylesheet">
<style>
  :root {{ --brand:#0f766e; --dark:#0f172a; --muted:#475569; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:'Plus Jakarta Sans',system-ui,sans-serif;background:#f8fafc;color:var(--dark)}}
  .wp-preview-bar{{background:#090d16;color:#e5e7eb;font-size:.8rem;padding:.55rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:.5rem}}
  .wp-preview-bar a{{color:#facc15;text-decoration:none;font-weight:700}}
  .promo-top{{background:var(--brand);color:#fff;text-align:center;font-size:.82rem;padding:.45rem;font-weight:700}}
  header{{background:#fff;border-bottom:1px solid #e2e8f0;padding:1rem 1.5rem;position:sticky;top:0;z-index:20}}
  .head-inner{{max-width:1180px;margin:0 auto;display:flex;justify-content:space-between;align-items:center;gap:1rem;flex-wrap:wrap}}
  .store-nav{{display:flex;gap:1.3rem;font-size:.9rem;font-weight:600;color:var(--muted)}}
  .hero-store{{max-width:1180px;margin:1.75rem auto 0;padding:0 1.5rem}}
  .hero-box{{position:relative;border-radius:18px;overflow:hidden;min-height:300px;display:flex;align-items:center;color:#fff}}
  .hero-box img{{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;z-index:0}}
  .hero-box .overlay{{position:absolute;inset:0;background:linear-gradient(95deg,rgba(15,23,42,.88),rgba(15,118,110,.6));z-index:1}}
  .hero-content{{position:relative;z-index:2;padding:2.5rem}}
  .wrap{{max-width:1180px;margin:2.25rem auto;padding:0 1.5rem}}
  .cat-pill{{display:inline-block;background:#ccfbf1;color:var(--brand);padding:.25rem .75rem;border-radius:999px;font-size:.8rem;font-weight:700;margin-right:.35rem}}
  .grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:1.3rem;margin-top:1.15rem}}
  .prod{{background:#fff;border:1px solid #e2e8f0;border-radius:14px;padding:1.15rem;box-shadow:0 4px 16px -8px rgba(15,23,42,.08)}}
  .thumb{{width:100%;height:175px;object-fit:cover;border-radius:10px;display:block;margin-bottom:.85rem}}
  .cat-badge{{display:inline-block;font-size:.72rem;font-weight:700;color:var(--brand);background:#ccfbf1;padding:.15rem .55rem;border-radius:999px;margin-bottom:.35rem}}
  .prod strong{{display:block;font-size:1rem;line-height:1.35}}
  .price{{font-size:1.12rem;font-weight:800;color:var(--brand);margin:.45rem 0 .8rem}}
  .btn{{display:block;text-align:center;background:var(--brand);color:#fff;padding:.68rem;border-radius:10px;text-decoration:none;font-weight:700}}
  footer{{background:#0f172a;color:#cbd5e1;padding:2.75rem 1.5rem;margin-top:3.5rem;font-size:.88rem}}
  .foot-inner{{max-width:1180px;margin:0 auto;display:flex;justify-content:space-between;flex-wrap:wrap;gap:1rem}}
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
<div class="hero-store"><div class="hero-box"><img src="/static/previews/store.jpg" alt="NusaMart Collection"><div class="overlay"></div><div class="hero-content"><h1 style="margin:0 0 .5rem;font-size:2.1rem">Koleksi Perangkat Modern &amp; Minimalis</h1><p style="margin:0;max-width:520px;opacity:.92">Etalase toko online berkecepatan tinggi dengan keranjang belanja interaktif dan checkout instan.</p></div></div></div>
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
