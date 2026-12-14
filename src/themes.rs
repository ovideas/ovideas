use crate::models::{CategoryItem, PluginItem, PostSummary};

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Renders a complete, production-grade Indonesian website preview for each theme slug.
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

fn merge_showcase_posts(
    posts: &[PostSummary],
    defaults: &[(&str, &str, &str, &str)],
) -> Vec<(String, String, String, String, String)> {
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
            "Penerimaan Mahasiswa Baru (SNBP & Mandiri) Tahun Akademik 2027/2028 Resmi Dibuka",
            "Universitas Nusantara membuka jalur prestasi akademik, riset, dan beasiswa penuh KIP-Kuliah serta Beasiswa Unggulan.",
            "Admisi PMB",
            "14 Des 2026",
        ),
        (
            "Tim Robotika & AI Raih Medali Emas Kontes Inovasi Perguruan Tinggi Nasional",
            "Purwarupa sistem pemantauan mitigasi bencana berbasis sensor cerdas berhasil menyisihkan 120 tim se-Indonesia.",
            "Prestasi",
            "12 Des 2026",
        ),
        (
            "Pertukaran Mahasiswa & Riset Bersama dengan 14 Universitas Mitra Asia-Eropa",
            "Program mobilitas internasional memberikan kesempatan konversi SKS penuh dan pendanaan riset kolaboratif.",
            "Internasional",
            "10 Des 2026",
        ),
    ];

    let items = merge_showcase_posts(posts, &sample);
    let mut cards = String::new();
    for (idx, (title, excerpt, cat, date, href)) in items.iter().take(3).enumerate() {
        let img = if idx % 2 == 0 {
            "/static/previews/campus.jpg"
        } else {
            "/static/previews/journal.jpg"
        };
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
<title>Universitas Nusantara — Portal Resmi Perguruan Tinggi</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@400;500;600;700;800&display=swap" rel="stylesheet">
<style>
  :root {{ --navy:#0b2545; --blue:#134074; --gold:#facc15; --bg:#f8fafc; --text:#0f172a; --muted:#475569; }}
  *{{box-sizing:border-box}} body{{margin:0;font-family:'Plus Jakarta Sans',system-ui,sans-serif;color:var(--text);background:var(--bg);line-height:1.65}}
  .wp-preview-bar{{background:#090d16;color:#e5e7eb;font-size:.8rem;padding:.55rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:.5rem}}
  .wp-preview-bar a{{color:var(--gold);text-decoration:none;font-weight:700}}
  .top-strip{{background:var(--navy);color:#cbd5e1;font-size:.76rem;padding:.45rem 1.5rem}}
  .top-strip .inner{{max-width:1200px;margin:0 auto;display:flex;justify-content:space-between;flex-wrap:wrap;gap:.75rem}}
  .top-strip a{{color:#e2e8f0;text-decoration:none;margin-right:.85rem}}
  header{{background:rgba(255,255,255,.97);backdrop-filter:blur(8px);border-bottom:1px solid #e2e8f0;position:sticky;top:0;z-index:20}}
  .nav-inner{{max-width:1200px;margin:0 auto;padding:.85rem 1.5rem;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:1rem}}
  .univ-brand{{display:flex;align-items:center;gap:.8rem;text-decoration:none;color:var(--navy)}}
  .crest{{width:44px;height:44px;border-radius:12px;background:linear-gradient(135deg,var(--navy),var(--blue));color:var(--gold);display:flex;align-items:center;justify-content:center;font-weight:800;font-size:1.1rem}}
  .univ-brand strong{{display:block;font-size:1.08rem;line-height:1.2}} .univ-brand small{{color:var(--muted);font-size:.75rem}}
  nav{{display:flex;gap:1.2rem;flex-wrap:wrap;align-items:center}}
  nav a{{text-decoration:none;color:var(--text);font-weight:600;font-size:.88rem}} nav a:hover{{color:var(--blue)}}
  .nav-cta{{background:var(--navy);color:#fff !important;padding:.5rem 1rem;border-radius:8px}}
  .hero{{position:relative;min-height:470px;display:flex;align-items:center;color:#fff;overflow:hidden}}
  .hero-bg{{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;z-index:0}}
  .hero-overlay{{position:absolute;inset:0;background:linear-gradient(95deg,rgba(11,37,69,.93) 0%,rgba(19,64,116,.78) 55%,rgba(11,37,69,.38) 100%);z-index:1}}
  .hero-inner{{position:relative;z-index:2;max-width:1200px;width:100%;margin:0 auto;padding:4rem 1.5rem;display:grid;grid-template-columns:1.35fr 1fr;gap:2.5rem;align-items:center}}
  @media(max-width:860px){{.hero-inner{{grid-template-columns:1fr}}}}
  .hero-badge{{display:inline-block;background:rgba(250,204,21,.18);border:1px solid rgba(250,204,21,.45);color:var(--gold);padding:.3rem .85rem;border-radius:999px;font-size:.78rem;font-weight:700;margin-bottom:.9rem}}
  .hero h1{{font-size:clamp(2rem,3.6vw,3rem);line-height:1.12;margin:0 0 1rem;font-weight:800;letter-spacing:-.02em}}
  .hero p{{color:#e2e8f0;margin:0 0 1.6rem;max-width:560px;font-size:1rem}}
  .btn-gold{{display:inline-block;background:var(--gold);color:#0f172a;padding:.85rem 1.5rem;border-radius:10px;font-weight:800;text-decoration:none}}
  .stats-box{{background:rgba(255,255,255,.12);backdrop-filter:blur(12px);border:1px solid rgba(255,255,255,.22);border-radius:18px;padding:1.6rem;display:grid;grid-template-columns:1fr 1fr;gap:1.1rem}}
  .stats-box div strong{{display:block;font-size:1.6rem;color:var(--gold);font-weight:800}} .stats-box div span{{font-size:.82rem;color:#f1f5f9}}
  /* Quick Access Portal Bar (Khas Kampus Indonesia) */
  .quick-bar{{max-width:1200px;margin:-2rem auto 0;padding:0 1.5rem;position:relative;z-index:5}}
  .quick-grid{{background:#fff;border:1px solid #e2e8f0;border-radius:16px;padding:1rem;display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:.75rem;box-shadow:0 12px 30px -12px rgba(15,23,42,.15)}}
  .q-item{{text-align:center;padding:.75rem .5rem;border-radius:10px;background:#f8fafc;text-decoration:none;color:var(--navy);font-weight:700;font-size:.85rem;border:1px solid #e2e8f0}}
  .q-item:hover{{background:#eff6ff;border-color:#93c5fd}}
  .section{{max-width:1200px;margin:3.5rem auto;padding:0 1.5rem}}
  .sec-title{{margin:0 0 1.25rem;font-size:1.65rem;color:var(--navy);font-weight:800;letter-spacing:-.02em}}
  .fac-grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:1.2rem}}
  .fac-card{{background:#fff;border:1px solid #e2e8f0;border-top:4px solid var(--blue);border-radius:14px;padding:1.45rem}}
  .fac-card h3{{margin:0 0 .4rem;color:var(--navy);font-size:1.05rem}} .fac-card p{{margin:0;color:var(--muted);font-size:.88rem}}
  .campus-2col{{display:grid;grid-template-columns:1.8fr 1fr;gap:1.5rem}}
  @media(max-width:900px){{.campus-2col{{grid-template-columns:1fr}}}}
  .news-grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:1.2rem}}
  .news-card{{background:#fff;border:1px solid #e2e8f0;border-radius:14px;overflow:hidden}}
  .news-img-wrap{{position:relative;height:170px}} .news-img-wrap img{{width:100%;height:100%;object-fit:cover;display:block}}
  .news-tag{{position:absolute;top:10px;left:10px;background:var(--navy);color:#fff;font-size:.72rem;font-weight:700;padding:.2rem .6rem;border-radius:999px}}
  .news-body{{padding:1.15rem}} .news-date{{font-size:.76rem;color:var(--muted);font-weight:600}}
  .news-body h3{{margin:.35rem 0 .45rem;font-size:1.02rem;line-height:1.35}} .news-body h3 a{{color:var(--navy);text-decoration:none}}
  .news-body p{{margin:0;color:var(--muted);font-size:.86rem}}
  .agenda-box{{background:#fff;border:1px solid #e2e8f0;border-radius:14px;padding:1.35rem;height:fit-content}}
  .agenda-item{{padding:.75rem 0;border-bottom:1px solid #f1f5f9;display:flex;gap:.85rem;align-items:center}}
  .agenda-item:last-child{{border-bottom:none}}
  .date-pill{{background:#eff6ff;color:var(--blue);border-radius:10px;padding:.45rem .65rem;text-align:center;font-weight:800;font-size:.78rem;min-width:54px}}
  footer{{background:var(--navy);color:#cbd5e1;padding:3.5rem 1.5rem;margin-top:4rem}}
  .foot-grid{{max-width:1200px;margin:0 auto;display:grid;grid-template-columns:2fr 1fr 1fr 1fr;gap:2rem}}
  @media(max-width:860px){{.foot-grid{{grid-template-columns:1fr}}}}
  footer h4{{color:#fff;margin:0 0 .85rem;font-size:1rem}} footer a{{display:block;color:#cbd5e1;text-decoration:none;margin-bottom:.4rem;font-size:.86rem}}
</style>
</head>
<body>
<div class="wp-preview-bar">
  <span>Preview Tema: <strong>Ovideas University (Free Edition)</strong> &mdash; Fitur Pro: Portal PMB Interaktif &amp; Direktori Dosen</span>
  <div><a href="/templates/download/university">Download ZIP (Gratis)</a> &middot; <a href="/templates">&larr; Kembali</a></div>
</div>
<div class="top-strip"><div class="inner"><div><a href="#">Mahasiswa</a><a href="#">Dosen &amp; Staf</a><a href="#">Alumni</a><a href="#">PPID</a></div><span>Telp: (021) 555-0192 &bull; humas@nusantara.ac.id</span></div></div>
<header>
  <div class="nav-inner">
    <a href="#" class="univ-brand"><div class="crest">UN</div><div><strong>Universitas Nusantara</strong><small>Unggul, Berintegritas, Mendunia</small></div></a>
    <nav>
      <a href="#profil">Profil</a>
      <a href="#fakultas">Fakultas</a>
      <a href="#berita">Berita</a>
      {cat_links}
      <a href="#admisi" class="nav-cta">Admisi PMB</a>
    </nav>
  </div>
</header>
<section class="hero">
  <img src="/static/previews/campus.jpg" alt="Kampus Universitas Nusantara" class="hero-bg">
  <div class="hero-overlay"></div>
  <div class="hero-inner">
    <div>
      <span class="hero-badge">Akreditasi Institusi Unggul &bull; BAN-PT</span>
      <h1>Membentuk Pemimpin &amp; Inovator Berdaya Saing Global</h1>
      <p>Menyelenggarakan pendidikan tinggi berkualitas pada 35+ program studi sarjana, profesi, dan pascasarjana berbasis riset dan kolaborasi industri.</p>
      <a href="#admisi" class="btn-gold">Pendaftaran Mahasiswa Baru</a>
    </div>
    <div class="stats-box">
      <div><strong>35+</strong><span>Program Studi</span></div>
      <div><strong>18.400</strong><span>Mahasiswa Aktif</span></div>
      <div><strong>94%</strong><span>Serapan Lulusan</span></div>
      <div><strong>Unggul</strong><span>Akreditasi BAN-PT</span></div>
    </div>
  </div>
</section>
<div class="quick-bar">
  <div class="quick-grid">
    <a href="#" class="q-item">SIAKAD Akademik</a>
    <a href="#" class="q-item">E-Learning / LMS</a>
    <a href="#" class="q-item">Perpustakaan Digital</a>
    <a href="/templates/preview/ojs" class="q-item">Jurnal &amp; OJS</a>
    <a href="#" class="q-item">Repository Riset</a>
    <a href="#" class="q-item">Info Beasiswa</a>
  </div>
</div>
<section class="section" id="fakultas">
  <h2 class="sec-title">Fakultas &amp; Sekolah Vokasi</h2>
  <div class="fac-grid">
    <div class="fac-card"><h3>Fakultas Teknik &amp; Informatika</h3><p>Informatika, Sistem Informasi, Teknik Elektro, dan Sains Data Terapan.</p></div>
    <div class="fac-card"><h3>Fakultas Ekonomi &amp; Bisnis</h3><p>Manajemen Digital, Akuntansi Publik, dan Kewirausahaan Global.</p></div>
    <div class="fac-card"><h3>Fakultas Ilmu Sosial &amp; Hukum</h3><p>Ilmu Hukum, Administrasi Publik, dan Ilmu Komunikasi Digital.</p></div>
    <div class="fac-card"><h3>Sekolah Pascasarjana</h3><p>Program Magister dan Doktor lintas disiplin ilmu riset terapan.</p></div>
  </div>
</section>
<section class="section" id="berita">
  <div class="campus-2col">
    <div>
      <h2 class="sec-title">Berita Kampus Terkini</h2>
      <div class="news-grid">{cards}</div>
    </div>
    <aside class="agenda-box" id="admisi">
      <h3 style="margin:0 0 .85rem;color:var(--navy)">Agenda &amp; Pengumuman</h3>
      <div class="agenda-item"><div class="date-pill">18<br>DES</div><div><strong>Wisuda Sarjana &amp; Pascasarjana Periode II</strong><br><small style="color:var(--muted)">Graha Nusantara &bull; 08.00 WIB</small></div></div>
      <div class="agenda-item"><div class="date-pill">04<br>JAN</div><div><strong>Pembukaan Pendaftaran Jalur SNBP &amp; Beasiswa</strong><br><small style="color:var(--muted)">Portal Admisi Online</small></div></div>
      <div class="agenda-item"><div class="date-pill">15<br>JAN</div><div><strong>Seminar Nasional Teknologi &amp; Sains Terapan</strong><br><small style="color:var(--muted)">Auditorium Fakultas Teknik</small></div></div>
    </aside>
  </div>
</section>
<footer id="profil">
  <div class="foot-grid">
    <div><h4>Universitas Nusantara</h4><p style="font-size:.86rem;margin:0">Jl. Pendidikan Raya No. 10, Kampus Terpadu Nusantara. Melayani pendidikan tinggi berkualitas sejak 1988.</p></div>
    <div><h4>Akademik</h4><a href="#fakultas">Program Sarjana</a><a href="#fakultas">Pascasarjana</a><a href="#berita">Kalender Akademik</a></div>
    <div><h4>Layanan Kampus</h4><a href="#">SIAKAD Online</a><a href="#">E-Learning</a><a href="#">Perpustakaan</a></div>
    <div><h4>Informasi</h4><a href="#berita">Berita Kampus</a><a href="#admisi">Admisi PMB</a><a href="/templates">Ovideas Theme</a></div>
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

    let mut feed_html = String::new();
    let mut side_html = String::new();
    for (idx, (title, excerpt, cat, date, href)) in items.iter().enumerate() {
        if idx > 0 && idx <= 4 {
            let img = if idx % 2 == 1 {
                "/static/previews/campus.jpg"
            } else {
                "/static/previews/journal.jpg"
            };
            feed_html.push_str(&format!(
                r##"<article class="feed-card">
                    <img src="{img}" alt="{title}" class="feed-img">
                    <div>
                        <span class="cat">{cat}</span> <small class="date">{date}</small>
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
        side_html.push_str(&format!(
            "<li><span class=\"num\">0{n}</span><div><a href=\"{href}\">{title}</a><small>{cat} &bull; {date}</small></div></li>",
            n = idx + 1,
            href = escape_html(href),
            title = escape_html(title),
            cat = escape_html(cat),
            date = escape_html(date)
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
  .masthead{{background:#fff;border-bottom:1px solid #e2e8f0;padding:1.15rem 1.5rem}}
  .masthead-inner{{max-width:1200px;margin:0 auto;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:1rem}}
  .logo{{font-family:'Merriweather',Georgia,serif;font-size:2.1rem;font-weight:900;color:var(--red);letter-spacing:-.03em}}
  .trending-bar{{background:#f8fafc;border-bottom:1px solid #e2e8f0;padding:.45rem 1.5rem;font-size:.8rem}}
  .trending-inner{{max-width:1200px;margin:0 auto;display:flex;gap:1rem;flex-wrap:wrap;align-items:center}}
  .trending-inner span{{background:#fee2e2;color:var(--red);padding:.15rem .55rem;border-radius:999px;font-weight:700}}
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
  /* Horizontal Indonesian News Feed */
  .feed-list{{display:flex;flex-direction:column;gap:1rem}}
  .feed-card{{background:#fff;border:1px solid #e2e8f0;border-radius:14px;padding:1rem;display:grid;grid-template-columns:210px 1fr;gap:1.15rem;align-items:center}}
  @media(max-width:640px){{.feed-card{{grid-template-columns:1fr}}}}
  .feed-img{{width:100%;height:135px;object-fit:cover;border-radius:10px;display:block}}
  .feed-card h3{{margin:.4rem 0;font-size:1.06rem;line-height:1.35}} .feed-card h3 a{{color:var(--dark);text-decoration:none}}
  .feed-card p{{margin:0;color:var(--muted);font-size:.87rem}}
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
<div class="nav-bar"><nav class="nav-inner"><a href="#">Beranda</a><a href="#">Nasional</a><a href="#">Teknologi</a><a href="#">Ekonomi</a><a href="#">Edukasi</a><a href="#">Opini</a>{cat_nav}<a href="#terpopuler">Terpopuler</a></nav></div>
<div class="trending-bar"><div class="trending-inner"><strong>TOPIK HANGAT:</strong><span>#EkonomiDigital</span><span>#KecerdasanBuatan</span><span>#KotaPintar</span><span>#KampusMerdeka</span></div></div>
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
    <div class="feed-list">{feed_html}</div>
  </div>
  <aside class="side" id="terpopuler">
    <h3>Berita Terpopuler</h3>
    <ul>{side_html}</ul>
  </aside>
</main>
<footer><div class="foot-inner"><div><strong style="color:#fff">WARTATEK.ID</strong><p style="margin:.4rem 0 0">Portal berita nasional, teknologi, dan ekonomi digital terpercaya.</p></div><div><strong style="color:#fff">Rubrik</strong><br>Nasional &bull; Teknologi &bull; Ekonomi &bull; Opini</div><div><strong style="color:#fff">Redaksi</strong><br>Tentang Kami &bull; Pedoman Media Siber &bull; Info Iklan</div></div></footer>
</body>
</html>"##,
        cat_nav = cat_nav,
        lead_title = escape_html(lead_title),
        lead_href = escape_html(lead_href),
        lead_cat = escape_html(lead_cat),
        lead_date = escape_html(lead_date),
        lead_excerpt = escape_html(lead_excerpt),
        feed_html = feed_html,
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
        let ex_esc = escape_html(excerpt);
        articles.push_str(&format!(
            r##"<div class="issue" data-title="{title_lc}">
                <div class="issue-top"><span class="badge-ojs">{cat}</span> <span>{date} &bull; Hal. {p1}-{p2}</span></div>
                <h3><a href="{href}">{title}</a></h3>
                <div class="authors">Tim Peneliti Nusantara &mdash; Vol. 4 No. 2 (2026)</div>
                <div class="doi">DOI: https://doi.org/10.5555/jtsi.2026.04.02.{num:03}</div>
                <div id="abs-{num}" class="abstract-box" style="display:none">{excerpt}</div>
                <div style="margin-top:.65rem">
                  <button type="button" class="btn btn-sec" onclick="toggleAbs({num})">Lihat Abstrak</button>
                  <a class="btn" href="{href}">PDF / Full Text</a>
                  <button type="button" class="btn btn-sec" onclick="alert('@article{{ovideas{num},\n  title={{{title}}},\n  journal={{JTSI}},\n  year={{2026}}\n}}')">Cite (BibTeX)</button>
                </div>
            </div>"##,
            title_lc = t_esc.to_lowercase(),
            cat = escape_html(cat),
            date = escape_html(date),
            p1 = (num - 1) * 12 + 1,
            p2 = num * 12,
            href = escape_html(href),
            title = t_esc,
            num = num,
            excerpt = ex_esc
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
  .head-inner{{position:relative;z-index:2;max-width:1180px;margin:0 auto;padding:2.5rem 1.5rem}}
  .head-inner h1{{font-family:'Merriweather',Georgia,serif;margin:0;font-size:1.95rem}}
  .ojs-nav{{background:#0a3a3e}}
  .ojs-nav .inner{{max-width:1180px;margin:0 auto;padding:.7rem 1.5rem;display:flex;gap:1.25rem;flex-wrap:wrap}}
  .ojs-nav a{{color:#e2e8f0;text-decoration:none;font-size:.86rem;font-weight:700}}
  .wrap{{max-width:1180px;margin:2rem auto;padding:0 1.5rem;display:grid;grid-template-columns:2.2fr 1fr;gap:1.75rem}}
  @media(max-width:860px){{.wrap{{grid-template-columns:1fr}}}}
  .pro-search{{width:100%;padding:.75rem 1rem;border:1px solid #cbd5e1;border-radius:10px;margin-bottom:1.25rem;font-size:.95rem;background:#fff}}
  .issue{{background:#fff;border:1px solid #e2e8f0;border-left:5px solid var(--teal);border-radius:12px;padding:1.45rem;margin-bottom:1.15rem}}
  .issue-top{{display:flex;justify-content:space-between;font-size:.78rem;color:var(--muted);margin-bottom:.4rem}}
  .badge-ojs{{background:#ccfbf1;color:var(--teal);padding:.15rem .55rem;border-radius:999px;font-weight:700}}
  .issue h3{{margin:0 0 .35rem;font-family:'Merriweather',Georgia,serif;font-size:1.12rem}} .issue h3 a{{color:var(--teal);text-decoration:none}}
  .authors{{font-size:.88rem;color:var(--muted)}} .doi{{font-family:monospace;font-size:.82rem;color:var(--accent);margin:.25rem 0}}
  .abstract-box{{background:#f8fafc;border:1px solid #e2e8f0;border-radius:8px;padding:.85rem;margin-top:.65rem;font-size:.88rem;color:var(--muted)}}
  .btn{{display:inline-block;background:var(--teal);color:#fff;padding:.45rem .9rem;border-radius:8px;text-decoration:none;font-size:.82rem;font-weight:700;margin-right:.35rem;border:none;cursor:pointer}}
  .btn-sec{{background:#475569}}
  .ojs-side{{display:flex;flex-direction:column;gap:1.1rem}}
  .side-box{{background:#fff;border:1px solid #e2e8f0;border-radius:12px;padding:1.25rem}}
  .side-box h4{{margin:0 0 .6rem;color:var(--teal);border-bottom:2px solid #e2e8f0;padding-bottom:.4rem}}
  .tool-pill{{display:inline-block;background:#f1f5f9;padding:.25rem .6rem;border-radius:6px;font-size:.78rem;font-weight:700;margin:.2rem .2rem 0 0;color:var(--dark)}}
  footer{{background:var(--teal);color:#cbd5e1;padding:2.5rem 1.5rem;margin-top:3rem;font-size:.88rem}}
  .foot-inner{{max-width:1180px;margin:0 auto;display:flex;justify-content:space-between;flex-wrap:wrap;gap:1rem}}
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
    <p style="margin:.4rem 0 0;opacity:.92;font-size:.92rem">Terakreditasi SINTA 2 &bull; e-ISSN: 2987-1024 &bull; p-ISSN: 2987-1016 &bull; {cat_count} Bidang Fokus &bull; Vol. 4 No. 2 (2026)</p>
  </div>
</header>
<div class="ojs-nav"><nav class="inner"><a href="#">Current</a><a href="#">Archives</a><a href="#">Editorial Team</a><a href="#">Reviewers</a><a href="#">Author Guidelines</a><a href="#">Focus &amp; Scope</a><a href="#">Publication Ethics</a></nav></div>
<main class="wrap">
  <div>
    <input type="search" class="pro-search" placeholder="Cari artikel jurnal berdasarkan judul (Fitur Pro)..." oninput="filterIssues(this.value)">
    {articles}
  </div>
  <aside class="ojs-side">
    <div class="side-box">
      <img src="/static/previews/journal.jpg" alt="Cover Jurnal" style="width:100%;height:145px;object-fit:cover;border-radius:8px;margin-bottom:.85rem">
      <h4>Make a Submission</h4>
      <p style="font-size:.86rem;color:var(--muted);margin:0 0 .85rem">Kirimkan naskah riset orisinal Anda untuk edisi Vol. 5 No. 1 (2027).</p>
      <a href="/templates/license/ojs" class="btn" style="display:block;text-align:center;margin:0">Submit Manuscript</a>
    </div>
    <div class="side-box">
      <h4>Accreditation &amp; Indexing</h4>
      <span class="tool-pill">SINTA 2</span><span class="tool-pill">Google Scholar</span><span class="tool-pill">Crossref DOI</span><span class="tool-pill">Garuda</span><span class="tool-pill">Dimensions</span>
    </div>
    <div class="side-box">
      <h4>Recommended Tools</h4>
      <span class="tool-pill">Mendeley</span><span class="tool-pill">Zotero</span><span class="tool-pill">Turnitin</span><span class="tool-pill">Grammarly</span>
    </div>
  </aside>
</main>
<footer><div class="foot-inner"><span>Diterbitkan oleh Lembaga Penerbitan Riset Nusantara &bull; Terindeks SINTA 2</span><span>OJS Journal Pro Theme</span></div></footer>
<script>
function filterIssues(q) {{
  q = q.trim().toLowerCase();
  document.querySelectorAll('.issue').forEach(el => {{
    el.style.display = el.dataset.title.includes(q) ? 'block' : 'none';
  }});
}}
function toggleAbs(n) {{
  var el = document.getElementById('abs-' + n);
  el.style.display = el.style.display === 'none' ? 'block' : 'none';
}}
</script>
</body>
</html>"##,
        cat_count = cat_count,
        articles = articles
    )
}

fn render_ecommerce_pro(_posts: &[PostSummary], _categories: &[CategoryItem]) -> String {
    let products = [
        ("Headphone Wireless Studio ANC", "Audio", 1_450_000u64, "★ 4.9 (128 terjual)", "/static/previews/store.jpg"),
        ("Smartwatch Titanium Series 4", "Wearable", 2_190_000u64, "★ 4.8 (94 terjual)", "/static/previews/store.jpg"),
        ("Wireless Charging Pad Pro", "Aksesoris", 490_000u64, "★ 4.9 (215 terjual)", "/static/previews/store.jpg"),
        ("Earbuds Acoustic Matte Edition", "Audio", 890_000u64, "★ 4.7 (76 terjual)", "/static/previews/store.jpg"),
    ];

    let mut items_html = String::new();
    for (title, cat, price, rating, img) in products {
        items_html.push_str(&format!(
            r##"<div class="prod" data-cat="{cat}" data-title="{title_lc}">
                <img src="{img}" alt="{title}" class="thumb">
                <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:.35rem">
                  <span class="cat-badge">{cat}</span>
                  <small style="color:#ca8a04;font-weight:700">{rating}</small>
                </div>
                <strong>{title}</strong>
                <div class="price">Rp {price}</div>
                <button type="button" class="btn" style="width:100%;border:none;cursor:pointer" onclick="addCart('{title}', {price})">+ Tambah ke Keranjang</button>
            </div>"##,
            img = img,
            cat = cat,
            rating = rating,
            title = title,
            title_lc = title.to_lowercase(),
            price = price
        ));
    }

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
  header{{background:#fff;border-bottom:1px solid #e2e8f0;padding:.9rem 1.5rem;position:sticky;top:0;z-index:20}}
  .head-inner{{max-width:1180px;margin:0 auto;display:flex;justify-content:space-between;align-items:center;gap:1rem;flex-wrap:wrap}}
  .store-search{{padding:.55rem .9rem;border:1px solid #cbd5e1;border-radius:10px;min-width:240px;font-size:.9rem}}
  .hero-store{{max-width:1180px;margin:1.5rem auto 0;padding:0 1.5rem}}
  .hero-box{{position:relative;border-radius:18px;overflow:hidden;min-height:280px;display:flex;align-items:center;color:#fff}}
  .hero-box img{{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;z-index:0}}
  .hero-box .overlay{{position:absolute;inset:0;background:linear-gradient(95deg,rgba(15,23,42,.88),rgba(15,118,110,.6));z-index:1}}
  .hero-content{{position:relative;z-index:2;padding:2.5rem}}
  .trust-row{{max-width:1180px;margin:1.25rem auto 0;padding:0 1.5rem;display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:.85rem}}
  .trust-item{{background:#fff;border:1px solid #e2e8f0;border-radius:12px;padding:.85rem 1rem;font-size:.84rem;font-weight:700;color:var(--brand);text-align:center}}
  .wrap{{max-width:1180px;margin:2rem auto;padding:0 1.5rem}}
  .filter-btn{{background:#fff;border:1px solid #cbd5e1;padding:.4rem .85rem;border-radius:999px;font-size:.82rem;font-weight:700;cursor:pointer;margin-right:.35rem}}
  .filter-btn.active{{background:var(--brand);color:#fff;border-color:var(--brand)}}
  .grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:1.3rem;margin-top:1.15rem}}
  .prod{{background:#fff;border:1px solid #e2e8f0;border-radius:14px;padding:1.15rem;box-shadow:0 4px 16px -8px rgba(15,23,42,.08)}}
  .thumb{{width:100%;height:175px;object-fit:cover;border-radius:10px;display:block;margin-bottom:.85rem}}
  .cat-badge{{display:inline-block;font-size:.72rem;font-weight:700;color:var(--brand);background:#ccfbf1;padding:.15rem .55rem;border-radius:999px}}
  .prod strong{{display:block;font-size:1rem;line-height:1.35}}
  .price{{font-size:1.12rem;font-weight:800;color:var(--brand);margin:.45rem 0 .8rem}}
  .btn{{display:block;text-align:center;background:var(--brand);color:#fff;padding:.68rem;border-radius:10px;text-decoration:none;font-weight:700}}
  footer{{background:#0f172a;color:#cbd5e1;padding:2.75rem 1.5rem;margin-top:3.5rem;font-size:.88rem}}
  .foot-inner{{max-width:1180px;margin:0 auto;display:flex;justify-content:space-between;flex-wrap:wrap;gap:1rem}}
</style>
</head>
<body>
<div class="wp-preview-bar">
  <span>Preview Tema: <strong>Ovideas Commerce (Pro &mdash; Filter, Search &amp; Keranjang Aktif)</strong></span>
  <div><a href="/templates/license/ecommerce">Beli Lisensi Pro</a> &middot; <a href="/templates">&larr; Kembali</a></div>
</div>
<div class="promo-top">Gratis Ongkir ke Seluruh Indonesia &bull; Pembayaran QRIS &amp; Virtual Account</div>
<header>
  <div class="head-inner">
    <strong style="font-size:1.35rem;color:var(--brand)">NusaMart</strong>
    <input type="search" class="store-search" placeholder="Cari produk..." oninput="searchStore(this.value)">
    <button type="button" id="cart-badge" onclick="checkoutWA()" style="background:#ccfbf1;border:none;padding:.55rem .95rem;border-radius:10px;font-weight:800;color:var(--brand);cursor:pointer">Keranjang (0 item &bull; Rp 0)</button>
  </div>
</header>
<div class="hero-store"><div class="hero-box"><img src="/static/previews/store.jpg" alt="NusaMart Collection"><div class="overlay"></div><div class="hero-content"><h1 style="margin:0 0 .5rem;font-size:2.1rem">Koleksi Perangkat Modern &amp; Minimalis</h1><p style="margin:0;max-width:520px;opacity:.92">Etalase toko online berkecepatan tinggi dengan keranjang belanja interaktif dan checkout instan.</p></div></div></div>
<div class="trust-row">
  <div class="trust-item">Garansi Resmi 100%</div>
  <div class="trust-item">Pembayaran QRIS &amp; VA</div>
  <div class="trust-item">Pengiriman Seluruh Indonesia</div>
  <div class="trust-item">Layanan Pelanggan 24 Jam</div>
</div>
<main class="wrap">
  <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:1rem">
    <h2 style="margin:0">Katalog Produk Unggulan</h2>
    <div>
      <button type="button" class="filter-btn active" onclick="filterCat('ALL', this)">Semua</button>
      <button type="button" class="filter-btn" onclick="filterCat('Audio', this)">Audio</button>
      <button type="button" class="filter-btn" onclick="filterCat('Wearable', this)">Wearable</button>
      <button type="button" class="filter-btn" onclick="filterCat('Aksesoris', this)">Aksesoris</button>
    </div>
  </div>
  <div class="grid">{items_html}</div>
</main>
<footer><div class="foot-inner"><strong>NusaMart Official Store</strong><span>Pembayaran QRIS &amp; Bank &bull; Pengiriman Nasional &bull; Bantuan Pelanggan</span></div></footer>
<script>
let count = 0, total = 0;
function addCart(name, price) {{
  count += 1; total += price;
  document.getElementById('cart-badge').textContent = 'Keranjang (' + count + ' item • Rp ' + total.toLocaleString('id-ID') + ') — Checkout';
}}
function filterCat(cat, btn) {{
  document.querySelectorAll('.filter-btn').forEach(b => b.classList.remove('active'));
  btn.classList.add('active');
  document.querySelectorAll('.prod').forEach(el => {{
    el.style.display = (cat === 'ALL' || el.dataset.cat === cat) ? 'block' : 'none';
  }});
}}
function searchStore(q) {{
  q = q.trim().toLowerCase();
  document.querySelectorAll('.prod').forEach(el => {{
    el.style.display = el.dataset.title.includes(q) ? 'block' : 'none';
  }});
}}
function checkoutWA() {{
  if (count === 0) {{ alert('Keranjang masih kosong. Klik + Tambah ke Keranjang terlebih dahulu.'); return; }}
  alert('Ringkasan Checkout: ' + count + ' produk, Total Rp ' + total.toLocaleString('id-ID') + '. Siap lanjut ke pembayaran QRIS / WhatsApp.');
}}
</script>
</body>
</html>"##,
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
