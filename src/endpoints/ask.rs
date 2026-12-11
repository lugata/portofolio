use axum::{extract::State, http::StatusCode, response::Response};

use crate::{
    app::AppState,
    endpoints::auth::json_response,
    layouts::seo::{GOOGLE_DEV_PROFILE_URL, PRESS_GOOGLE_BLOG_URL, PRESS_RADAR_BROMO_URL},
    models::{escape_json, project_links},
};

const ENGINE_ID: &str = "rust-wasm-micro-lm";
const MODEL_NAME: &str = "Lugata Micro-LM (Rust WASM)";

fn clean_cell(raw: &str) -> String {
    raw.replace(['\t', '\r', '\n'], " ").trim().to_string()
}

fn push_row(rows: &mut Vec<String>, kind: &str, title: &str, body: &str, url: &str) {
    rows.push(format!(
        "{}\t{}\t{}\t{}",
        clean_cell(kind),
        clean_cell(title),
        clean_cell(body),
        clean_cell(url),
    ));
}

/// Serves live AppState knowledge passages serialized for the ultra-light Rust WASM Micro-LM.
pub async fn context(State(state): State<AppState>) -> Response {
    let snapshot = state.studio.snapshot();
    let copy = &snapshot.texts;
    let projects = state.projects.find_all();

    let display_name = copy.get("hero.display_name");
    let full_name = if snapshot.profile.full_name.trim().is_empty() {
        display_name.to_string()
    } else {
        snapshot.profile.full_name.clone()
    };

    let mut rows = Vec::with_capacity(16 + projects.len());

    let linkedin_url = copy
        .safe_https_url("social.linkedin_url")
        .unwrap_or_default();
    push_row(
        &mut rows,
        "profile",
        &format!(
            "Peran & Profil {full_name} ({display_name}) - {}",
            copy.get("hero.eyebrow")
        ),
        &format!(
            "Peran (Role): {} - {full_name} ({display_name}), Pasuruan, Jawa Timur, Indonesia. Fokus: {} ({}). Kampus: {}. Bio: {}. Kutipan: \"{}\".",
            copy.get("hero.eyebrow"),
            copy.get("hero.core_line"),
            copy.get("hero.period"),
            copy.get("hero.campus"),
            copy.get("hero.bio"),
            copy.get("hero.quote"),
        ),
        &linkedin_url,
    );

    push_row(
        &mut rows,
        "portrait",
        "Foto Profil & Potret Resmi Dauw Bastha Fiastat Lugata (Hero & About)",
        "Foto profil resmi Dauw Bastha Fiastat Lugata (portrait) ditampilkan pada kartu potret interaktif di bagian atas halaman (Hero & About, /#about) dan disajikan dari /assets/images/portrait.png.",
        "/#about",
    );

    push_row(
        &mut rows,
        "stack",
        "Sistem, Arsitektur & Core Tech Stack (Rust, Proa, Loco, Axum, Laravel, Flutter)",
        &format!(
            "Sistem & Arsitektur (Systems Architecture): {}: {}; {}: {}; {}: {}; {}: {}. Build Track: {} ({}) | {} ({}) | {} ({}).",
            copy.get("stack.col1_title"),
            copy.get("stack.col1_tags").replace('*', ""),
            copy.get("stack.col2_title"),
            copy.get("stack.col2_tags").replace('*', ""),
            copy.get("stack.col3_title"),
            copy.get("stack.col3_tags").replace('*', ""),
            copy.get("stack.col4_title"),
            copy.get("stack.col4_tags").replace('*', ""),
            copy.get("track.m1_role"),
            copy.get("track.m1_focus"),
            copy.get("track.m2_role"),
            copy.get("track.m2_focus"),
            copy.get("track.m3_role"),
            copy.get("track.m3_focus"),
        ),
        "/#skills",
    );

    let paper_url = copy
        .safe_https_url("cred.paper_url")
        .or_else(|| copy.safe_https_url("social.scholar_url"))
        .unwrap_or_default();
    push_row(
        &mut rows,
        "research",
        &format!(
            "Penelitian Ilmiah & Publikasi Jurnal: {} - {}",
            copy.get("cred.paper_title"),
            copy.get("cred.paper_doi")
        ),
        &format!(
            "Penelitian Ilmiah (Research): {} | Penulis: {}. Judul: \"{}\". Ringkasan: {}. {}.",
            copy.get("cred.paper_badge"),
            copy.get("cred.paper_authors"),
            copy.get("cred.paper_title"),
            copy.get("cred.paper_summary").trim_end_matches('.'),
            copy.get("cred.paper_doi"),
        ),
        &paper_url,
    );

    let bening_desc = projects
        .iter()
        .find(|p| p.title.contains("Bening"))
        .map(|p| p.description.as_str())
        .unwrap_or("Mobile app + Python GAN face upscaling.");
    push_row(
        &mut rows,
        "thesis",
        "Skripsi / Tugas Akhir ITB Yadika Pasuruan - Bening App (Juara Android 2024)",
        &format!(
            "Skripsi / Tugas Akhir di {}: Bening App (Flutter, Firebase, Python GAN Face Upscaling) - {bening_desc}. Meraih penghargaan {} ({}).",
            copy.get("hero.campus"),
            copy.get("cred.c2_title"),
            copy.get("cred.c2_issuer"),
        ),
        "/#credentials",
    );

    push_row(
        &mut rows,
        "press",
        "Liputan Media & Wisudawan Terbaik ITB Yadika Pasuruan (Radar Bromo & Google Blog)",
        &format!(
            "Dauw Bastha Fiastat Lugata tercatat sebagai Wisudawan Terbaik ITB Yadika Pasuruan di Radar Bromo ({PRESS_RADAR_BROMO_URL}) dan tampil di Google Indonesia Blog untuk Google Play Academy Study Jams ({PRESS_GOOGLE_BLOG_URL})."
        ),
        PRESS_RADAR_BROMO_URL,
    );

    let quote_url = copy.safe_https_url("cred.c1_url").unwrap_or_default();
    push_row(
        &mut rows,
        "quote",
        copy.get("cred.quote_source"),
        &format!(
            "Kutipan resmi {}: \"{}\" - {}. Sumber artikel: {PRESS_GOOGLE_BLOG_URL}",
            copy.get("cred.quote_source"),
            copy.get("cred.quote_text"),
            copy.get("cred.quote_author"),
        ),
        &quote_url,
    );

    let mut cert_items = Vec::new();
    let mut cert_rows = Vec::new();
    for idx in 1..=6 {
        let title = copy.get(&format!("cred.c{idx}_title")).trim();
        if title.is_empty() {
            continue;
        }
        let issuer = copy.get(&format!("cred.c{idx}_issuer")).trim();
        let meta = copy.get(&format!("cred.c{idx}_meta")).trim();
        let safe_url = copy
            .safe_https_url(&format!("cred.c{idx}_url"))
            .unwrap_or_default();
        let summary = if safe_url.is_empty() {
            format!("{title} ({issuer} - {meta})")
        } else {
            format!("{title} ({issuer} - {meta}) [{safe_url}]")
        };
        cert_items.push(summary.clone());
        cert_rows.push((format!("{title} - {issuer}"), summary, safe_url));
    }

    if !cert_items.is_empty() {
        push_row(
            &mut rows,
            "certs-overview",
            "Pencapaian, Sertifikat & Penghargaan Resmi yang Diperoleh Dauw Bastha FL (Google, Coursera, Juara Android, Work In Tech)",
            &format!(
                "Pencapaian, sertifikat & penghargaan yang telah diperoleh Dauw Bastha FL: || {}",
                cert_items.join(" || ")
            ),
            "/#credentials",
        );
        for (title, summary, url) in cert_rows {
            push_row(&mut rows, "cert", &title, &summary, &url);
        }
    }

    let flagship: Vec<String> = projects
        .iter()
        .take(8)
        .map(|p| format!("{} ({})", p.title, p.tech_stack.join(", ")))
        .collect();
    push_row(
        &mut rows,
        "projects-overview",
        &format!("Semua Proyek Portofolio ({} builds)", projects.len()),
        &format!(
            "Total {} proyek aktif di Rust (Proa, Loco, Axum), Laravel, Flutter, dan AI/Vision. Sorotan: {}.",
            projects.len(),
            flagship.join("; "),
        ),
        "/projects",
    );

    for project in &projects {
        let stack = project.tech_stack.join(", ");
        let links = project_links(&project.title);
        let fallback_url = format!("/projects#project-{}", project.id);
        let (body, url) = if links.is_empty() {
            (
                format!("{} [{stack}]: {}", project.title, project.description),
                fallback_url,
            )
        } else {
            let link_list: Vec<String> = links
                .iter()
                .map(|(label, href)| format!("{label}: {href}"))
                .collect();
            (
                format!(
                    "{} [{stack}]: {} Links: {}",
                    project.title,
                    project.description,
                    link_list.join(" | ")
                ),
                links[0].1.to_string(),
            )
        };
        push_row(
            &mut rows,
            "project",
            &format!("{} ({stack})", project.title),
            &body,
            &url,
        );
    }

    let mut contact_links = Vec::new();
    for (label, key) in [
        ("GitHub", "social.github_url"),
        ("LinkedIn", "social.linkedin_url"),
        ("Google Scholar", "social.scholar_url"),
    ] {
        if let Some(url) = copy.safe_https_url(key) {
            contact_links.push(format!("{label}: {url}"));
        }
    }
    contact_links.push(format!("Google Developers: {GOOGLE_DEV_PROFILE_URL}"));
    push_row(
        &mut rows,
        "contact",
        "Kontak Resmi, Media Sosial, Email, WhatsApp, GitHub & LinkedIn",
        &format!(
            "Kontak & akun resmi publik Dauw Bastha FL: Email {}, WhatsApp {} ({}). {}",
            copy.get("contact.email"),
            copy.get("contact.whatsapp"),
            copy.get("contact.whatsapp_label"),
            contact_links.join(" | "),
        ),
        "/#contact",
    );

    let passages_tsv = rows.join("\n");
    let payload = format!(
        r#"{{"engine":"{}","model":"{}","passages_tsv":"{}"}}"#,
        escape_json(ENGINE_ID),
        escape_json(MODEL_NAME),
        escape_json(&passages_tsv)
    );
    json_response(StatusCode::OK, payload)
}
