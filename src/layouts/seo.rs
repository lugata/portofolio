use std::fmt::Write as _;

use crate::models::copy::sanitize_google_site_verification;
use crate::models::{escape_html, escape_json, project_links, ProfileConfig, Project, SiteCopy};

pub const SITEMAP_LASTMOD: &str = "2026-12-11";
pub const DEFAULT_GITHUB_URL: &str = "https://github.com/lugata";
pub const DEFAULT_LINKEDIN_URL: &str =
    "https://www.linkedin.com/in/dauw-bastha-fiastat-lugata-8a1166222/";
pub const DEFAULT_SCHOLAR_URL: &str = "https://scholar.google.com/citations?user=Q_4QJ88AAAAJ";
pub const GOOGLE_DEV_PROFILE_URL: &str = "https://developers.google.com/profile/u/lugata_ata";
pub const PRESS_GOOGLE_BLOG_URL: &str =
    "https://blog.google/intl/id-id/products/cloud/google-play-academy-study-jam-kembali/";
pub const PRESS_RADAR_BROMO_URL: &str = "https://radarbromo.jawapos.com/pasuruan/2411180014/itb-yadika-pasuruan-sukses-gelar-wisuda-ke-xxii-sebanyak-199-mahasiswa-diwisuda";

fn json_str(raw: &str) -> String {
    escape_json(raw).replace("</", "<\\/")
}

fn canonical_url(site_url: &str, path: &str) -> String {
    let base = site_url.trim_end_matches('/');
    let clean = path.trim_matches('/');
    if clean.is_empty() {
        format!("{base}/")
    } else {
        format!("{base}/{clean}/")
    }
}

/// Extracts `scheme://host[:port]` from `SITE_URL` for Proa's `with_public_origin`.
pub fn public_origin_from_site_url(site_url: &str) -> String {
    let trimmed = site_url.trim();
    if let Some((scheme, rest)) = trimmed.split_once("://") {
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        if !authority.is_empty() && matches!(scheme, "https" | "http") {
            return format!("{scheme}://{authority}");
        }
    }
    "https://lugata.github.io".to_string()
}

fn push_json_str(out: &mut String, raw: &str) {
    out.push('"');
    out.push_str(&json_str(raw));
    out.push('"');
}

pub struct SeoHeadInput<'a> {
    pub site_url: &'a str,
    pub canonical_path: Option<&'a str>,
    pub page_title: &'a str,
    pub app_title: &'a str,
    pub description: &'a str,
    pub copy: &'a SiteCopy,
    pub projects: &'a [Project],
    pub google_site_verification: Option<&'a str>,
}

/// Renders Open Graph, Twitter Card, optional Google Search Console verification,
/// AI markdown discovery, and Schema.org JSON-LD `@graph` for public indexable pages
/// (`/` and `/projects`). Returns empty string for noindex routes (`/manage`).
pub fn render_seo_head_tags(input: SeoHeadInput<'_>) -> String {
    let SeoHeadInput {
        site_url,
        canonical_path,
        page_title,
        app_title,
        description,
        copy,
        projects,
        google_site_verification,
    } = input;
    let Some(path) = canonical_path else {
        // proa-perf-ok: noindex routes omit public SEO metadata
        return String::new();
    };
    let full_title = if page_title.contains('|') {
        std::borrow::Cow::Borrowed(page_title)
    } else {
        std::borrow::Cow::Owned(format!("{page_title} | {app_title}"))
    };
    let base = site_url.trim_end_matches('/');
    let page_url = canonical_url(base, path);
    let home_url = format!("{base}/");
    let og_image = format!("{base}/assets/images/portrait-og.jpg");
    let is_projects = path == "/projects";
    let og_type = if is_projects { "website" } else { "profile" };
    let page_schema_type = if is_projects {
        "CollectionPage"
    } else {
        "ProfilePage"
    };

    // Person.sameAs: strictly verified personal identity profiles (not papers or repos).
    let mut same_as_urls: Vec<String> = Vec::with_capacity(4);
    for (key, fallback) in [
        ("social.github_url", DEFAULT_GITHUB_URL),
        ("social.linkedin_url", DEFAULT_LINKEDIN_URL),
        ("social.scholar_url", DEFAULT_SCHOLAR_URL),
    ] {
        let u = copy
            .safe_https_url(key)
            .unwrap_or_else(|| fallback.to_string());
        if !same_as_urls.contains(&u) {
            same_as_urls.push(u);
        }
    }
    if !same_as_urls.iter().any(|u| u == GOOGLE_DEV_PROFILE_URL) {
        same_as_urls.push(GOOGLE_DEV_PROFILE_URL.to_string());
    }

    let email = copy.get("contact.email").trim();
    let bio = copy.get("hero.bio").replace(['\r', '\n'], " ");

    let mut json_ld = String::with_capacity(2800);
    let _ = write!(
        json_ld,
        r#"{{"@context":"https://schema.org","@graph":[{{"@type":"WebSite","@id":"{base_j}/#website","url":"{home_j}","name":"Dauw Bastha Fiastat Lugata (Lugata) - Portfolio","alternateName":["Portofolio Dauw Bastha FL","lugata"],"description":"{desc_j}","inLanguage":["en","id"],"publisher":{{"@id":"{base_j}/#person"}}}},{{"@type":"Person","@id":"{base_j}/#person","name":"Dauw Bastha Fiastat Lugata","alternateName":["Dauw Bastha FL","Lugata","lugata"],"jobTitle":"Fullstack Developer & Published Researcher","description":"{bio_j}","url":"{home_j}","image":{{"@type":"ImageObject","url":"{og_j}","width":1200,"height":630}},"email":"mailto:{email_j}","nationality":{{"@type":"Country","name":"Indonesia"}},"address":{{"@type":"PostalAddress","addressLocality":"Pasuruan","addressRegion":"Jawa Timur","addressCountry":"ID"}},"alumniOf":{{"@type":"CollegeOrUniversity","name":"ITB Yadika Pasuruan - Fakultas Teknologi Informasi"}},"knowsAbout":["Rust","Proa","Loco","Axum","Laravel","Flutter","PostgreSQL","WebAssembly","Computer Vision","ONNX Runtime","PyTorch","Fullstack Architecture"],"sameAs":["#,
        base_j = json_str(base),
        home_j = json_str(&home_url),
        desc_j = json_str(description),
        bio_j = json_str(&bio),
        og_j = json_str(&og_image),
        email_j = json_str(email),
    );
    for (idx, u) in same_as_urls.iter().enumerate() {
        if idx > 0 {
            json_ld.push(',');
        }
        push_json_str(&mut json_ld, u);
    }
    json_ld.push_str(
        r#"],"award":["Wisudawan Terbaik ITB Yadika Pasuruan","Top Project - Juara Android 2024 (Google Nest 2 Winner)","1st Place Work In Tech - Mosiga App"],"hasCredential":["#,
    );
    let mut cred_count = 0usize;
    for i in 1..=6 {
        let title = copy.get(&format!("cred.c{i}_title")).trim();
        if title.is_empty() {
            continue;
        }
        let Some(url) = copy.safe_https_url(&format!("cred.c{i}_url")) else {
            continue;
        };
        let issuer = copy.get(&format!("cred.c{i}_issuer")).trim();
        if cred_count > 0 {
            json_ld.push(',');
        }
        let _ = write!(
            json_ld,
            r#"{{"@type":"EducationalOccupationalCredential","name":"{}","recognizedBy":{{"@type":"Organization","name":"{}"}},"url":"{}"}}"#,
            json_str(title),
            json_str(issuer),
            json_str(&url),
        );
        cred_count += 1;
    }
    json_ld.push_str("]}");

    if is_projects {
        let _ = write!(
            json_ld,
            r#",{{"@type":"{page_schema_type}","@id":"{page_j}#webpage","url":"{page_j}","name":"{title_j}","description":"{desc_j}","dateModified":"{SITEMAP_LASTMOD}","isPartOf":{{"@id":"{base_j}/#website"}},"about":{{"@id":"{base_j}/#person"}},"mainEntity":{{"@id":"{page_j}#itemlist"}},"inLanguage":"en"}},{{"@type":"BreadcrumbList","@id":"{page_j}#breadcrumb","itemListElement":[{{"@type":"ListItem","position":1,"name":"Home","item":"{home_j}"}},{{"@type":"ListItem","position":2,"name":"Projects","item":"{page_j}"}}]}},{{"@type":"ItemList","@id":"{page_j}#itemlist","name":"Software Projects by Dauw Bastha Fiastat Lugata","numberOfItems":{count},"itemListElement":["#,
            page_j = json_str(&page_url),
            title_j = json_str(&full_title),
            desc_j = json_str(description),
            base_j = json_str(base),
            home_j = json_str(&home_url),
            count = projects.len(),
        );
        for (idx, p) in projects.iter().enumerate() {
            if idx > 0 {
                json_ld.push(',');
            }
            let item_url = project_links(&p.title)
                .first()
                .map(|(_, u)| (*u).to_string())
                .unwrap_or_else(|| format!("{page_url}#project-{}", p.id));
            let _ = write!(
                json_ld,
                r#"{{"@type":"ListItem","position":{},"item":{{"@type":"SoftwareSourceCode","name":"{}","description":"{}","url":"{}","author":{{"@id":"{}/#person"}}}}}}"#,
                idx + 1,
                json_str(&p.title),
                json_str(&p.description),
                json_str(&item_url),
                json_str(base),
            );
        }
        json_ld.push_str("]}");
    } else {
        let paper_title = copy.get("cred.paper_title");
        let paper_url = copy
            .safe_https_url("cred.paper_url")
            .unwrap_or_else(|| "https://doi.org/10.53567/spirit.v15i1.279".to_string());
        let paper_summary = copy.get("cred.paper_summary");

        let _ = write!(
            json_ld,
            r#",{{"@type":"{page_schema_type}","@id":"{page_j}#webpage","url":"{page_j}","name":"{title_j}","description":"{desc_j}","dateModified":"{SITEMAP_LASTMOD}","isPartOf":{{"@id":"{base_j}/#website"}},"mainEntity":{{"@id":"{base_j}/#person"}},"inLanguage":"en"}},{{"@type":"ScholarlyArticle","@id":"{base_j}/#paper","headline":"{paper_title_j}","abstract":"{paper_summary_j}","identifier":"https://doi.org/10.53567/spirit.v15i1.279","url":"{paper_url_j}","datePublished":"2023","inLanguage":"id","isPartOf":{{"@type":"Periodical","name":"Journal SPIRIT"}},"author":{{"@id":"{base_j}/#person"}}}},{{"@type":"SoftwareSourceCode","@id":"{base_j}/#doc-template-engine","name":"doc-template-engine","description":"Rust std-only & WebAssembly DOCX/XLSX/PDF document template engine published on crates.io.","codeRepository":"https://github.com/lugata/doc-template-engine","url":"https://lugata.github.io/doc-template-engine-demo/","sameAs":"https://crates.io/crates/doc-template-engine","programmingLanguage":"Rust","author":{{"@id":"{base_j}/#person"}}}}"#,
            page_j = json_str(&page_url),
            title_j = json_str(&full_title),
            desc_j = json_str(description),
            base_j = json_str(base),
            paper_title_j = json_str(paper_title),
            paper_summary_j = json_str(paper_summary),
            paper_url_j = json_str(&paper_url),
        );
    }
    json_ld.push_str("]}");

    let mut head = String::with_capacity(json_ld.len() + 900);
    if let Some(token) = google_site_verification.and_then(sanitize_google_site_verification) {
        // proa-perf-ok: pre-escaped Google Search Console verification meta tag
        let _ = write!(
            head,
            r#"<meta name="google-site-verification" content="{}" />"#,
            escape_html(&token)
        );
    }

    let full_title_esc = escape_html(&full_title);
    let desc_esc = escape_html(description);
    let page_url_esc = escape_html(&page_url);
    let og_image_esc = escape_html(&og_image);

    // proa-perf-ok: pre-escaped Open Graph, Twitter Card, and JSON-LD head metadata
    let _ = write!(
        head,
        r#"<meta name="author" content="Dauw Bastha Fiastat Lugata" /><meta name="robots" content="index, follow, max-image-preview:large, max-snippet:-1" /><link rel="alternate" type="text/markdown" href="/index.md" title="Markdown portfolio for AI agents" /><meta property="og:type" content="{og_type}" /><meta property="og:site_name" content="Dauw Bastha Fiastat Lugata (Lugata)" /><meta property="og:locale" content="en_US" /><meta property="og:locale:alternate" content="id_ID" /><meta property="og:title" content="{full_title_esc}" /><meta property="og:description" content="{desc_esc}" /><meta property="og:url" content="{page_url_esc}" /><meta property="og:image" content="{og_image_esc}" /><meta property="og:image:width" content="1200" /><meta property="og:image:height" content="630" /><meta property="og:image:alt" content="Dauw Bastha Fiastat Lugata - Fullstack Developer" /><meta name="twitter:card" content="summary_large_image" /><meta name="twitter:title" content="{full_title_esc}" /><meta name="twitter:description" content="{desc_esc}" /><meta name="twitter:image" content="{og_image_esc}" /><script type="application/ld+json">{json_ld}</script>"#
    );
    head
}

/// Concise llmstxt.org manifest for AI search engines and agentic crawlers.
pub fn render_llms_txt(site_url: &str, copy: &SiteCopy, projects: &[Project]) -> String {
    let base = site_url.trim_end_matches('/');
    let github = copy
        .safe_https_url("social.github_url")
        .unwrap_or_else(|| DEFAULT_GITHUB_URL.to_string());
    let linkedin = copy
        .safe_https_url("social.linkedin_url")
        .unwrap_or_else(|| DEFAULT_LINKEDIN_URL.to_string());
    let scholar = copy
        .safe_https_url("social.scholar_url")
        .unwrap_or_else(|| DEFAULT_SCHOLAR_URL.to_string());
    let paper_title = copy.get("cred.paper_title").replace(['\r', '\n'], " ");
    let paper_url = copy
        .safe_https_url("cred.paper_url")
        .unwrap_or_else(|| "https://doi.org/10.53567/spirit.v15i1.279".to_string());
    let email = copy.get("contact.email");

    let mut out = String::with_capacity(1400);
    let _ = write!(
        out,
        "# Dauw Bastha Fiastat Lugata (Dauw Bastha FL / Lugata)\n\n\
> Fullstack Developer & Published Researcher in Pasuruan, Jawa Timur, Indonesia specializing in Rust (Proa, Loco, Axum, WebAssembly), Laravel, Flutter, PostgreSQL, and Applied Computer Vision. Wisudawan Terbaik ITB Yadika Pasuruan, Google Play Academy Study Jams Alumni, and Google Nest 2 Winner (Juara Android 2024).\n\n\
## Primary Pages\n\
- [Home Portfolio]({base}/): Editorial overview, interactive RK4 spring physics bench, flagship projects, tech stack, research, and contact.\n\
- [All Projects Catalog ({count} Builds)]({base}/projects/): Filterable archive across Rust, Fullstack, AI Vision, Mobile, Design, and Ops.\n\
- [Markdown Portfolio]({base}/index.md): Clean machine-readable Markdown version of the portfolio.\n\
- [Full LLM Reference]({base}/llms-full.txt): Complete plain-text reference including all {count} projects, stack details, and verified credentials.\n\n\
## Published Open-Source, Research & Press\n\
- [doc-template-engine (crates.io)](https://crates.io/crates/doc-template-engine): Rust std-only & WASM DOCX/XLSX/PDF template engine - [Live Playground](https://lugata.github.io/doc-template-engine-demo/) | [GitHub](https://github.com/lugata/doc-template-engine) | [docs.rs](https://docs.rs/doc-template-engine)\n\
- [Published Research Paper (DOI 10.53567/spirit.v15i1.279)]({paper_url}): {paper_title}\n\
- [Google Indonesia Blog - Google Play Academy Study Jams]({PRESS_GOOGLE_BLOG_URL}): Featured alumni quote by Dauw Bastha Fiastat Lugata.\n\
- [Radar Bromo (Jawa Pos) - ITB Yadika Pasuruan Graduation XXII]({PRESS_RADAR_BROMO_URL}): Public press coverage noting Wisudawan Terbaik ITB Yadika Pasuruan.\n\n\
## Verified Profiles & Contact\n\
- GitHub: {github}\n\
- LinkedIn: {linkedin}\n\
- Google Scholar: {scholar}\n\
- Google Developers Profile: {GOOGLE_DEV_PROFILE_URL}\n\
- Location: Pasuruan, Jawa Timur, Indonesia\n\
- Email: {email}\n",
        count = projects.len(),
    );
    out
}

/// Complete AI-friendly Markdown/plain-text dossier (`llms-full.txt`) with all projects and credentials.
pub fn render_llms_full_txt(
    site_url: &str,
    profile: &ProfileConfig,
    copy: &SiteCopy,
    projects: &[Project],
) -> String {
    let base = site_url.trim_end_matches('/');
    let mut out = render_llms_txt(base, copy, projects);
    let _ = writeln!(out, "\n## Biography & Stack");
    let _ = writeln!(
        out,
        "- Full Name: {} ({})",
        profile.full_name, profile.display_name
    );
    let _ = writeln!(out, "- Role: {}", copy.get("hero.role_tag"));
    let _ = writeln!(out, "- Location: Pasuruan, Jawa Timur, Indonesia");
    let _ = writeln!(out, "- Education: {}", copy.get("hero.campus"));
    let _ = writeln!(
        out,
        "- Summary: {}",
        copy.get("hero.bio").replace(['\r', '\n'], " ")
    );
    let _ = writeln!(out, "\n## Verified Credentials & Awards");
    for i in 1..=6 {
        let title = copy.get(&format!("cred.c{i}_title")).trim();
        if title.is_empty() {
            continue;
        }
        let issuer = copy.get(&format!("cred.c{i}_issuer")).trim();
        let meta = copy.get(&format!("cred.c{i}_meta")).trim();
        match copy.safe_https_url(&format!("cred.c{i}_url")) {
            Some(url) => {
                let _ = writeln!(out, "- {title} ({issuer}) - {meta} | {url}");
            }
            None => {
                let _ = writeln!(out, "- {title} ({issuer}) - {meta}");
            }
        }
    }
    let _ = writeln!(out, "\n## Complete Projects Index");
    for p in projects {
        let _ = write!(
            out,
            "- **{}** [{}]: {}",
            p.title,
            p.tech_stack.join(", "),
            p.description.replace(['\r', '\n'], " "),
        );
        let links = project_links(&p.title);
        if !links.is_empty() {
            out.push_str(" | Links: ");
            for (idx, (lbl, url)) in links.iter().enumerate() {
                if idx > 0 {
                    out.push_str(", ");
                }
                let _ = write!(out, "[{lbl}]({url})");
            }
        }
        out.push('\n');
    }
    out
}
