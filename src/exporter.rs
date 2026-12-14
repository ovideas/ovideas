use std::{fs, io, path::Path};

use askama::Template;
use sqlx::SqlitePool;

use crate::{
    models::{PostDetail, PostSummary, TagItem},
    routes::{
        build_rss_xml, build_sitemap_xml, load_categories, load_nav_pages, load_sitemap_entries,
        CategoryTemplate, IndexTemplate, PostTemplate,
    },
};

/// Exports all published posts, pages, categories, sitemap, RSS, search index, and static assets
/// into `output_dir` (ready to deploy to `ovideas.github.io`).
pub async fn export_site(
    pool: &SqlitePool,
    site_url: &str,
    output_dir: &str,
) -> Result<usize, Box<dyn std::error::Error + Send + Sync>> {
    let out = Path::new(output_dir);
    if out.exists() {
        fs::remove_dir_all(out)?;
    }
    fs::create_dir_all(out)?;
    fs::write(out.join(".nojekyll"), "")?;

    let mut written_files: usize = 1;

    let pages = load_nav_pages(pool).await?;
    let categories = load_categories(pool).await?;
    let sitemap_entries = load_sitemap_entries(pool).await?;

    let posts = sqlx::query_as::<_, PostSummary>(
        r#"
        SELECT
            p.id,
            p.title,
            p.slug,
            p.excerpt,
            p.published_at,
            c.name AS category_name,
            c.slug AS category_slug,
            u.username AS author_name
        FROM posts p
        JOIN users u ON u.id = p.author_id
        LEFT JOIN categories c ON c.id = p.category_id
        WHERE p.status = 'published' AND p.post_type = 'post'
        ORDER BY p.published_at DESC, p.id DESC
        "#,
    )
    .fetch_all(pool)
    .await?;

    // 1. Render home page
    let index_html = IndexTemplate {
        site_name: "Ovideas",
        meta_description: "Portal CMS cepat, ringan, dan aman berbasis Rust & SQLite.".to_string(),
        pages: pages.clone(),
        categories: categories.clone(),
        posts: posts.clone(),
        query: String::new(),
        is_static: true,
    }
    .render()?;
    fs::write(out.join("index.html"), index_html)?;
    written_files += 1;

    // 2. Render each published post & page
    let all_details = sqlx::query_as::<_, PostDetail>(
        r#"
        SELECT
            p.id,
            p.title,
            p.slug,
            p.excerpt,
            p.seo_description,
            p.content,
            p.post_type,
            p.published_at,
            c.name AS category_name,
            c.slug AS category_slug,
            u.username AS author_name
        FROM posts p
        JOIN users u ON u.id = p.author_id
        LEFT JOIN categories c ON c.id = p.category_id
        WHERE p.status = 'published'
        "#,
    )
    .fetch_all(pool)
    .await?;

    for detail in all_details {
        let tags = sqlx::query_as::<_, TagItem>(
            r#"
            SELECT t.id, t.name, t.slug
            FROM tags t
            JOIN post_tags pt ON pt.tag_id = t.id
            WHERE pt.post_id = ?
            ORDER BY t.name ASC
            "#,
        )
        .bind(detail.id)
        .fetch_all(pool)
        .await?;

        let meta_description = if !detail.seo_description.is_empty() {
            detail.seo_description.clone()
        } else {
            detail.excerpt.clone()
        };

        let subdir = if detail.post_type == "page" { "page" } else { "post" };
        let target_dir = out.join(subdir).join(&detail.slug);
        fs::create_dir_all(&target_dir)?;

        let html = PostTemplate {
            site_name: "Ovideas",
            meta_description,
            pages: pages.clone(),
            post: detail,
            tags,
            is_static: true,
        }
        .render()?;

        fs::write(target_dir.join("index.html"), html)?;
        written_files += 1;
    }

    // 3. Render category archive pages
    for category in &categories {
        let cat_posts = posts
            .iter()
            .filter(|p| p.category_slug.as_deref() == Some(category.slug.as_str()))
            .cloned()
            .collect::<Vec<_>>();

        let meta_description = if category.description.is_empty() {
            format!("Arsip artikel kategori {}", category.name)
        } else {
            category.description.clone()
        };

        let cat_dir = out.join("category").join(&category.slug);
        fs::create_dir_all(&cat_dir)?;

        let html = CategoryTemplate {
            site_name: "Ovideas",
            meta_description,
            pages: pages.clone(),
            categories: categories.clone(),
            category: category.clone(),
            posts: cat_posts,
            is_static: true,
        }
        .render()?;

        fs::write(cat_dir.join("index.html"), html)?;
        written_files += 1;
    }

    // 4. Write sitemap.xml, feed.xml, and search.json
    fs::write(
        out.join("sitemap.xml"),
        build_sitemap_xml(site_url, &sitemap_entries, &categories),
    )?;
    fs::write(out.join("feed.xml"), build_rss_xml(site_url, &sitemap_entries))?;
    fs::write(out.join("search.json"), serde_json::to_string(&sitemap_entries)?)?;
    written_files += 3;

    // 5. Copy static assets (skipping macOS AppleDouble `._*` files)
    let static_src = Path::new("static");
    let static_dst = out.join("static");
    if static_src.exists() {
        written_files += copy_dir_clean(static_src, &static_dst)?;
    }

    Ok(written_files)
}

fn copy_dir_clean(src: &Path, dst: &Path) -> io::Result<usize> {
    fs::create_dir_all(dst)?;
    let mut count = 0;

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with("._") || name_str == ".DS_Store" {
            continue;
        }

        let src_path = entry.path();
        let dst_path = dst.join(&name);
        if src_path.is_dir() {
            count += copy_dir_clean(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
            count += 1;
        }
    }

    Ok(count)
}
