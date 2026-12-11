// Central softcoded registry for all visible portfolio copy, navigation drawer items,
// filter tabs, bench station tabs, studio workspace tabs, tech stack & footer strings.

use std::collections::BTreeMap;

use crate::models::{escape_html, escape_json, json};

#[derive(Debug, Clone, Copy)]
pub struct CopyGroup {
    pub slug: &'static str,
    pub label: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct CopySpec {
    pub key: &'static str,
    pub group: &'static str,
    pub label: &'static str,
    pub default: &'static str,
    pub multiline: bool,
}

pub const COPY_GROUPS: [CopyGroup; 8] = [
    CopyGroup {
        slug: "menus",
        label: "Menus & Tabs",
    },
    CopyGroup {
        slug: "hero",
        label: "Hero & About",
    },
    CopyGroup {
        slug: "bench",
        label: "Systems & Bench",
    },
    CopyGroup {
        slug: "projects",
        label: "Projects & Catalog",
    },
    CopyGroup {
        slug: "stack_track",
        label: "Stack & Build Track",
    },
    CopyGroup {
        slug: "credentials",
        label: "Research & Certificates",
    },
    CopyGroup {
        slug: "contact_footer",
        label: "Contact, Ask & Footer",
    },
    CopyGroup {
        slug: "theme",
        label: "Theme Colors",
    },
];

pub const COPY_SPECS: &[CopySpec] = &[
    // --- MENUS & TABS ---
    CopySpec { key: "nav.drawer_title", group: "menus", label: "Drawer Header Title", default: "Navigation", multiline: false },
    CopySpec { key: "nav.social_heading", group: "menus", label: "Drawer Social Heading", default: "Social", multiline: false },
    CopySpec { key: "nav.menu_heading", group: "menus", label: "Drawer Menu Heading", default: "Menu", multiline: false },
    CopySpec { key: "nav.touch_heading", group: "menus", label: "Drawer Touch Heading", default: "Get in touch", multiline: false },
    CopySpec { key: "nav.home", group: "menus", label: "Menu Tab: Home", default: "Home", multiline: false },
    CopySpec { key: "nav.about", group: "menus", label: "Menu Tab: About", default: "About", multiline: false },
    CopySpec { key: "nav.motion", group: "menus", label: "Menu Tab: Systems", default: "Systems", multiline: false },
    CopySpec { key: "nav.projects", group: "menus", label: "Menu Tab: Projects", default: "Projects", multiline: false },
    CopySpec { key: "nav.skills", group: "menus", label: "Menu Tab: Skills", default: "Skills", multiline: false },
    CopySpec { key: "nav.experience", group: "menus", label: "Menu Tab: Experience", default: "Experience", multiline: false },
    CopySpec { key: "nav.credentials", group: "menus", label: "Menu Tab: Credentials", default: "Credentials", multiline: false },
    CopySpec { key: "nav.contact", group: "menus", label: "Menu Tab: Contact", default: "Contact", multiline: false },
    CopySpec { key: "nav.catalog", group: "menus", label: "Menu Tab: All Work", default: "All Work", multiline: false },
    CopySpec { key: "nav.manage", group: "menus", label: "Menu Tab: Root Console", default: "Root Console", multiline: false },
    CopySpec { key: "nav.github", group: "menus", label: "Social Tab: GitHub", default: "GitHub", multiline: false },
    CopySpec { key: "nav.linkedin", group: "menus", label: "Social Tab: LinkedIn", default: "LinkedIn", multiline: false },
    CopySpec { key: "nav.api", group: "menus", label: "Social Tab: API", default: "API", multiline: false },
    CopySpec { key: "tab.filter_all", group: "menus", label: "Project Tab: All", default: "All", multiline: false },
    CopySpec { key: "tab.filter_rust", group: "menus", label: "Project Tab: Rust", default: "Rust", multiline: false },
    CopySpec { key: "tab.filter_fullstack", group: "menus", label: "Project Tab: Fullstack", default: "Fullstack", multiline: false },
    CopySpec { key: "tab.filter_ai", group: "menus", label: "Project Tab: AI & Vision", default: "AI & Vision", multiline: false },
    CopySpec { key: "tab.filter_mobile", group: "menus", label: "Project Tab: Mobile", default: "Mobile", multiline: false },
    CopySpec { key: "tab.filter_design", group: "menus", label: "Project Tab: Brand & UI", default: "Brand & UI", multiline: false },
    CopySpec { key: "tab.filter_ops", group: "menus", label: "Project Tab: Web & Tools", default: "Web & Tools", multiline: false },
    CopySpec { key: "tab.preset_smooth", group: "menus", label: "Bench Tab: Smooth", default: "Smooth", multiline: false },
    CopySpec { key: "tab.preset_snappy", group: "menus", label: "Bench Tab: Snappy", default: "Snappy", multiline: false },
    CopySpec { key: "tab.preset_wobbly", group: "menus", label: "Bench Tab: Wobbly", default: "Wobbly", multiline: false },
    CopySpec { key: "tab.stop_0", group: "menus", label: "Station Tab 1", default: "Rust - Proa - Loco - Axum", multiline: false },
    CopySpec { key: "tab.stop_1", group: "menus", label: "Station Tab 2", default: "Laravel - PHP", multiline: false },
    CopySpec { key: "tab.stop_2", group: "menus", label: "Station Tab 3", default: "Flutter - Tailwind", multiline: false },
    CopySpec { key: "tab.stop_3", group: "menus", label: "Station Tab 4", default: "PostgreSQL - Redis", multiline: false },
    CopySpec { key: "tab.ask_banking", group: "menus", label: "Ask Tab: Rust", default: "Rust (Proa, Loco, Axum)", multiline: false },
    CopySpec { key: "tab.ask_doc", group: "menus", label: "Ask Tab: Laravel", default: "Laravel & Backend", multiline: false },
    CopySpec { key: "tab.ask_projects", group: "menus", label: "Ask Tab: Projects", default: "All Projects", multiline: false },
    CopySpec { key: "tab.ask_stack", group: "menus", label: "Ask Tab: Stack", default: "Stack", multiline: false },
    CopySpec { key: "tab.ask_contact", group: "menus", label: "Ask Tab: Contact", default: "Contact", multiline: false },
    CopySpec { key: "conn.c1", group: "menus", label: "Connector 01 Label", default: "Core Stack", multiline: false },
    CopySpec { key: "conn.c2", group: "menus", label: "Connector 02 Label", default: "Projects", multiline: false },
    CopySpec { key: "conn.c3", group: "menus", label: "Connector 03 Label", default: "Stack", multiline: false },
    CopySpec { key: "conn.c4", group: "menus", label: "Connector 04 Label", default: "Track", multiline: false },
    CopySpec { key: "conn.c5_cred", group: "menus", label: "Connector: Research & Certs", default: "Research & Certs", multiline: false },
    CopySpec { key: "conn.c5", group: "menus", label: "Connector 05 Label", default: "Contact", multiline: false },
    CopySpec { key: "conn.c6", group: "menus", label: "Connector 06 Label", default: "Close", multiline: false },
    CopySpec { key: "manage.eyebrow", group: "menus", label: "Studio Eyebrow", default: "Softcode Database Studio", multiline: false },
    CopySpec { key: "manage.heading", group: "menus", label: "Studio Heading", default: "Motion & Portfolio Manager", multiline: false },
    CopySpec { key: "tab.manage_all", group: "menus", label: "Studio Tab: All", default: "All Panels", multiline: false },
    CopySpec { key: "tab.manage_inbox", group: "menus", label: "Studio Tab: Inbox", default: "Inbox", multiline: false },
    CopySpec { key: "tab.manage_motion", group: "menus", label: "Studio Tab: Motion", default: "Motion & Physics", multiline: false },
    CopySpec { key: "tab.manage_theme", group: "menus", label: "Studio Tab: Theme Colors", default: "Theme Colors", multiline: false },
    CopySpec { key: "tab.manage_texts", group: "menus", label: "Studio Tab: Texts", default: "Texts & Menu Tabs", multiline: false },
    CopySpec { key: "tab.manage_projects", group: "menus", label: "Studio Tab: Projects", default: "Projects DB", multiline: false },
    CopySpec { key: "tab.manage_media", group: "menus", label: "Studio Tab: Media", default: "Media & Profile", multiline: false },
    CopySpec { key: "tab.manage_analytics", group: "menus", label: "Studio Tab: Analytics & Logs", default: "Analytics & Logs", multiline: false },

    // --- HERO & ABOUT ---
    CopySpec { key: "brand.app_title", group: "hero", label: "Navbar / Page Brand", default: "lugata", multiline: false },
    CopySpec { key: "brand.name", group: "hero", label: "Display Wordmark", default: "lugata.", multiline: false },
    CopySpec { key: "hero.role_tag", group: "hero", label: "Hero Big Title (2 words)", default: "FULLSTACK DEVELOPER", multiline: false },
    CopySpec { key: "hero.period", group: "hero", label: "Hero Period", default: "2018 - 2026", multiline: false },
    CopySpec { key: "hero.sub_badge", group: "hero", label: "Hero Sub Badge", default: "{ RUST (PROA - LOCO - AXUM) - LARAVEL - FLUTTER }", multiline: false },
    CopySpec { key: "hero.scroll_cue", group: "hero", label: "Hero Scroll Cue", default: "Scroll", multiline: false },
    CopySpec { key: "hero.eyebrow", group: "hero", label: "About Role Eyebrow", default: "Fullstack Developer", multiline: false },
    CopySpec { key: "hero.display_name", group: "hero", label: "About Display Name", default: "Dauw Bastha FL", multiline: false },
    CopySpec { key: "hero.quote", group: "hero", label: "Personal Quote", default: "Pleasure in the job puts perfection in the work.", multiline: false },
    CopySpec { key: "hero.core_line", group: "hero", label: "Core Highlight Line", default: "Rust (Proa, Loco, Axum) - Laravel - Flutter", multiline: false },
    CopySpec { key: "hero.campus", group: "hero", label: "Education / Affiliation", default: "ITB Yadika Pasuruan - Fakultas Teknologi Informasi", multiline: false },
    CopySpec { key: "hero.portrait_badge", group: "hero", label: "Portrait Corner Badge", default: "LUGATA // FULLSTACK", multiline: false },
    CopySpec { key: "hero.back_subtitle", group: "hero", label: "3D Back Card Subtitle", default: "Rust - Laravel - Flutter", multiline: false },
    CopySpec { key: "hero.bio", group: "hero", label: "About Bio Paragraph", default: "Fullstack Developer & Published Researcher in Pasuruan, Jawa Timur, Indonesia. Builds with Rust (Proa, Loco, Axum), Laravel, and Flutter. Wisudawan Terbaik ITB Yadika Pasuruan, Google Play Academy Study Jams Alumni & Gemini API Competition Builder.", multiline: true },
    CopySpec { key: "hero.cta_projects", group: "hero", label: "Hero CTA 1", default: "Projects", multiline: false },
    CopySpec { key: "hero.cta_systems", group: "hero", label: "Hero CTA 2", default: "Core Stack", multiline: false },
    CopySpec { key: "hero.cta_catalog", group: "hero", label: "Hero CTA 3", default: "All Work", multiline: false },

    // --- SYSTEMS & BENCH ---
    CopySpec { key: "bench.heading", group: "bench", label: "Systems Heading", default: "Systems\nArchitecture.", multiline: true },
    CopySpec { key: "bench.subtitle", group: "bench", label: "Systems Subtitle", default: "Fullstack engineering with Rust (Proa, Loco, Axum), Laravel, and Flutter.", multiline: true },
    CopySpec { key: "bench.physics_label", group: "bench", label: "Bench Presets Label", default: "Physics feel", multiline: false },
    CopySpec { key: "bench.station_label", group: "bench", label: "Bench Station Label", default: "Tech stack station", multiline: false },
    CopySpec { key: "bench.plate_fig", group: "bench", label: "Bench Plate Fig", default: "FIG 01", multiline: false },
    CopySpec { key: "bench.plate_title", group: "bench", label: "Bench Plate Title", default: "Animato RK4 Bench", multiline: false },
    CopySpec { key: "bench.plate_hint", group: "bench", label: "Bench Plate Hint", default: "Drag - Presets - Arrows", multiline: false },
    CopySpec { key: "bench.skill_0", group: "bench", label: "Station 1 Skills Readout", default: "Rust - Proa, Loco, Axum, Tokio, SQLx", multiline: false },
    CopySpec { key: "bench.skill_1", group: "bench", label: "Station 2 Skills Readout", default: "Laravel - PHP, Blade, REST API, MySQL", multiline: false },
    CopySpec { key: "bench.skill_2", group: "bench", label: "Station 3 Skills Readout", default: "Flutter - Dart, BLoC, Tailwind CSS, Android", multiline: false },
    CopySpec { key: "bench.skill_3", group: "bench", label: "Station 4 Skills Readout", default: "Database - PostgreSQL, MySQL, Redis, Firebase", multiline: false },
    CopySpec { key: "bench.exp1_tag", group: "bench", label: "Experience Card 1 Tag", default: "01 // Rust", multiline: false },
    CopySpec { key: "bench.exp1_title", group: "bench", label: "Experience Card 1 Title", default: "Rust (Proa, Loco, Axum)", multiline: false },
    CopySpec { key: "bench.exp1_desc", group: "bench", label: "Experience Card 1 Desc", default: "High-performance SSR web apps, modular APIs, and async PostgreSQL backends built with Proa, Loco, and Axum.", multiline: true },
    CopySpec { key: "bench.exp2_tag", group: "bench", label: "Experience Card 2 Tag", default: "02 // Web", multiline: false },
    CopySpec { key: "bench.exp2_title", group: "bench", label: "Experience Card 2 Title", default: "Laravel Fullstack", multiline: false },
    CopySpec { key: "bench.exp2_desc", group: "bench", label: "Experience Card 2 Desc", default: "Clean MVC web applications, RESTful services, authentication, and relational schemas with Laravel & PHP.", multiline: true },
    CopySpec { key: "bench.exp3_tag", group: "bench", label: "Experience Card 3 Tag", default: "03 // Mobile", multiline: false },
    CopySpec { key: "bench.exp3_title", group: "bench", label: "Experience Card 3 Title", default: "Flutter Cross-Platform", multiline: false },
    CopySpec { key: "bench.exp3_desc", group: "bench", label: "Experience Card 3 Desc", default: "Responsive mobile and web applications with predictable BLoC state management and native device integration.", multiline: true },

    // --- PROJECTS & CATALOG ---
    CopySpec { key: "projects.heading", group: "projects", label: "Projects Heading", default: "Selected\nProjects", multiline: true },
    CopySpec { key: "projects.subtitle", group: "projects", label: "Projects Subtitle Suffix", default: "builds across Rust, Laravel & Flutter.", multiline: false },
    CopySpec { key: "projects.all_link", group: "projects", label: "All Work Link", default: "All Work", multiline: false },
    CopySpec { key: "projects.archive_heading", group: "projects", label: "Archive Index Heading", default: "Local Builds Index", multiline: false },
    CopySpec { key: "projects.archive_badge", group: "projects", label: "Archive Badge", default: "Spec - JSON", multiline: false },
    CopySpec { key: "projects.card_action", group: "projects", label: "Folder Card Action", default: "View project", multiline: false },
    CopySpec { key: "projects.row_action", group: "projects", label: "Archive Row Action", default: "Spec", multiline: false },
    CopySpec { key: "projects.catalog_heading", group: "projects", label: "/projects Heading", default: "Featured Projects", multiline: false },
    CopySpec { key: "projects.catalog_subtitle", group: "projects", label: "/projects Subtitle Suffix", default: "local builds. Open any folder to inspect live JSON.", multiline: false },
    CopySpec { key: "projects.catalog_back", group: "projects", label: "/projects Back Link", default: "Back", multiline: false },
    CopySpec { key: "projects.empty_state", group: "projects", label: "Empty Projects Text", default: "No projects published yet.", multiline: false },

    // --- STACK & BUILD TRACK ---
    CopySpec { key: "stack.heading", group: "stack_track", label: "Tech Stack Heading", default: "Tech Stack", multiline: false },
    CopySpec { key: "stack.subtitle", group: "stack_track", label: "Tech Stack Subtitle", default: "Frameworks & technology platforms in production.", multiline: false },
    CopySpec { key: "stack.col1_title", group: "stack_track", label: "Stack Column 1 Title", default: "Backend Frameworks", multiline: false },
    CopySpec { key: "stack.col1_desc", group: "stack_track", label: "Stack Column 1 Desc", default: "High-concurrency APIs & enterprise services.", multiline: false },
    CopySpec { key: "stack.col1_tags", group: "stack_track", label: "Stack Col 1 Tags (* primary)", default: "Proa*, Loco*, Axum*, Tokio, Laravel*", multiline: false },
    CopySpec { key: "stack.col2_title", group: "stack_track", label: "Stack Column 2 Title", default: "Mobile & Frontend", multiline: false },
    CopySpec { key: "stack.col2_desc", group: "stack_track", label: "Stack Column 2 Desc", default: "Cross-platform & reactive interfaces.", multiline: false },
    CopySpec { key: "stack.col2_tags", group: "stack_track", label: "Stack Col 2 Tags (* primary)", default: "Flutter*, Dart, BLoC, Tailwind CSS*, Android SDK", multiline: false },
    CopySpec { key: "stack.col3_title", group: "stack_track", label: "Stack Column 3 Title", default: "Database & Cloud", multiline: false },
    CopySpec { key: "stack.col3_desc", group: "stack_track", label: "Stack Column 3 Desc", default: "Relational storage, caching & realtime BaaS.", multiline: false },
    CopySpec { key: "stack.col3_tags", group: "stack_track", label: "Stack Col 3 Tags (* primary)", default: "PostgreSQL*, MySQL*, Firebase, Redis", multiline: false },
    CopySpec { key: "stack.col4_title", group: "stack_track", label: "Stack Column 4 Title", default: "AI & Vision Frameworks", multiline: false },
    CopySpec { key: "stack.col4_desc", group: "stack_track", label: "Stack Column 4 Desc", default: "Inference runtimes, OCR & deep learning.", multiline: false },
    CopySpec { key: "stack.col4_tags", group: "stack_track", label: "Stack Col 4 Tags (* primary)", default: "ONNX Runtime*, PyTorch*, OpenCV, PaddleOCR, Demucs", multiline: false },
    CopySpec { key: "track.heading", group: "stack_track", label: "Build Track Heading", default: "Build Track.", multiline: false },
    CopySpec { key: "track.subtitle", group: "stack_track", label: "Build Track Subtitle", default: "Core stack from Rust web to Laravel & Flutter.", multiline: false },
    CopySpec { key: "track.m1_period", group: "stack_track", label: "Track 1 Period", default: "Rust Web", multiline: false },
    CopySpec { key: "track.m1_role", group: "stack_track", label: "Track 1 Role", default: "Proa, Loco & Axum", multiline: false },
    CopySpec { key: "track.m1_focus", group: "stack_track", label: "Track 1 Focus", default: "SSR - Async API - SQLx", multiline: false },
    CopySpec { key: "track.m1_desc", group: "stack_track", label: "Track 1 Desc", default: "Fullstack Rust backends and multi-target SSR architectures using Proa, Loco, Axum, and PostgreSQL.", multiline: true },
    CopySpec { key: "track.m2_period", group: "stack_track", label: "Track 2 Period", default: "Laravel", multiline: false },
    CopySpec { key: "track.m2_role", group: "stack_track", label: "Track 2 Role", default: "Fullstack Web", multiline: false },
    CopySpec { key: "track.m2_focus", group: "stack_track", label: "Track 2 Focus", default: "PHP - MVC - REST API", multiline: false },
    CopySpec { key: "track.m2_desc", group: "stack_track", label: "Track 2 Desc", default: "Production web platforms, dashboards, and API services engineered with Laravel and relational databases.", multiline: true },
    CopySpec { key: "track.m3_period", group: "stack_track", label: "Track 3 Period", default: "Flutter", multiline: false },
    CopySpec { key: "track.m3_role", group: "stack_track", label: "Track 3 Role", default: "Mobile & Cross-Platform", multiline: false },
    CopySpec { key: "track.m3_focus", group: "stack_track", label: "Track 3 Focus", default: "Dart - BLoC - Native UI", multiline: false },
    CopySpec { key: "track.m3_desc", group: "stack_track", label: "Track 3 Desc", default: "Cross-platform mobile apps with smooth animations, offline-ready sync, and reactive state management.", multiline: true },
    CopySpec { key: "track.m4_period", group: "stack_track", label: "Track 4 Period", default: "Data & Ops", multiline: false },
    CopySpec { key: "track.m4_role", group: "stack_track", label: "Track 4 Role", default: "Fullstack Ecosystem", multiline: false },
    CopySpec { key: "track.m4_focus", group: "stack_track", label: "Track 4 Focus", default: "PostgreSQL - Tailwind - Linux", multiline: false },
    CopySpec { key: "track.m4_desc", group: "stack_track", label: "Track 4 Desc", default: "End-to-end delivery across Rust, Laravel, Flutter, PostgreSQL, Tailwind CSS, and modern deployment tooling.", multiline: true },

    // --- RESEARCH & CERTIFICATES ---
    CopySpec { key: "social.github_url", group: "credentials", label: "GitHub Profile URL", default: "https://github.com/lugata", multiline: false },
    CopySpec { key: "social.linkedin_url", group: "credentials", label: "LinkedIn Profile URL", default: "https://www.linkedin.com/in/dauw-bastha-fiastat-lugata-8a1166222/", multiline: false },
    CopySpec { key: "social.scholar_url", group: "credentials", label: "Google Scholar Profile URL", default: "https://scholar.google.com/citations?user=Q_4QJ88AAAAJ", multiline: false },
    CopySpec { key: "cred.heading", group: "credentials", label: "Credentials Heading", default: "Research &\nCredentials.", multiline: true },
    CopySpec { key: "cred.subtitle", group: "credentials", label: "Credentials Subtitle", default: "Peer-reviewed publication, official Google Play Academy recognition & verifiable certificates.", multiline: false },
    CopySpec { key: "cred.paper_badge", group: "credentials", label: "Research Journal Badge", default: "Journal SPIRIT - Vol. 15 No. 1 - 2023", multiline: false },
    CopySpec { key: "cred.paper_title", group: "credentials", label: "Research Paper Title", default: "Implementasi Generate Map dan Pemunculan Objek secara Acak pada Game 3D menggunakan Bahasa C# dan Metode Perlin Noise di Unity", multiline: true },
    CopySpec { key: "cred.paper_authors", group: "credentials", label: "Research Authors", default: "Renita Selviana, Dauw Bastha Fiastat Lugata, Alimin - LPPM ITB Yadika Pasuruan", multiline: false },
    CopySpec { key: "cred.paper_summary", group: "credentials", label: "Research Abstract Summary", default: "Procedural Content Generation (PCG) using C# and Perlin Noise in Unity 3D for dynamic terrain generation and randomized object spawning, indexed in Garuda & Google Scholar.", multiline: true },
    CopySpec { key: "cred.paper_doi", group: "credentials", label: "Research DOI Label", default: "DOI 10.53567/spirit.v15i1.279", multiline: false },
    CopySpec { key: "cred.paper_url", group: "credentials", label: "Research Verification URL", default: "https://doi.org/10.53567/spirit.v15i1.279", multiline: false },
    CopySpec { key: "cred.quote_source", group: "credentials", label: "Featured Quote Source", default: "Official Feature - Google Play Academy Study Jams 2023", multiline: false },
    CopySpec { key: "cred.quote_text", group: "credentials", label: "Featured Public Quote", default: "Melalui program Google Play Academy Study Jams memberikan saya peluang untuk terhubung dan berinteraksi dengan para profesional dan pengembang aplikasi Android melalui berbagai diskusi, forum, dan sesi tanya jawab interaktif. Dan mendapatkan sertifikat pengakuan dari Google Play Academy meningkatkan daya tarik profil saya sebagai pengembang aplikasi.", multiline: true },
    CopySpec { key: "cred.quote_author", group: "credentials", label: "Quote Attribution", default: "Dauw Bastha Fiastat Lugata - Alumni Google Play Academy Study Jams", multiline: false },
    CopySpec { key: "cred.c1_title", group: "credentials", label: "Cert 1 Title", default: "Google Play Store Listing Certificate", multiline: false },
    CopySpec { key: "cred.c1_issuer", group: "credentials", label: "Cert 1 Issuer", default: "Google Play Academy - Study Jams 2023", multiline: false },
    CopySpec { key: "cred.c1_meta", group: "credentials", label: "Cert 1 Detail / ID", default: "Verified Program Alumni - Android App Publishing", multiline: false },
    CopySpec { key: "cred.c1_url", group: "credentials", label: "Cert 1 Verification URL", default: "https://www.credential.net/82864fbc-6c83-40c7-815c-5ee8832ba679#acc.X3K19lAh", multiline: false },
    CopySpec { key: "cred.c2_title", group: "credentials", label: "Cert 2 Title", default: "Top Project - Juara Android 2024 (Google Nest 2 Winner)", multiline: false },
    CopySpec { key: "cred.c2_issuer", group: "credentials", label: "Cert 2 Issuer", default: "Google Developers Indonesia - JuaraAndroid 2024 (Private Event)", multiline: false },
    CopySpec { key: "cred.c2_meta", group: "credentials", label: "Cert 2 Detail / ID", default: "Bening App - Mobile App & Python GAN Face Upscaling", multiline: false },
    CopySpec { key: "cred.c2_url", group: "credentials", label: "Cert 2 Verification URL", default: "", multiline: false },
    CopySpec { key: "cred.c3_title", group: "credentials", label: "Cert 3 Title", default: "Google IT Support Specialist", multiline: false },
    CopySpec { key: "cred.c3_issuer", group: "credentials", label: "Cert 3 Issuer", default: "Google - Coursera", multiline: false },
    CopySpec { key: "cred.c3_meta", group: "credentials", label: "Cert 3 Detail / ID", default: "Credential ID YQC5LPUHLTAH - Networking, OS, Systems & Security", multiline: false },
    CopySpec { key: "cred.c3_url", group: "credentials", label: "Cert 3 Verification URL", default: "https://www.coursera.org/account/accomplishments/specialization/certificate/YQC5LPUHLTAH", multiline: false },
    CopySpec { key: "cred.c4_title", group: "credentials", label: "Cert 4 Title", default: "Google Data Analytics", multiline: false },
    CopySpec { key: "cred.c4_issuer", group: "credentials", label: "Cert 4 Issuer", default: "Google - Coursera", multiline: false },
    CopySpec { key: "cred.c4_meta", group: "credentials", label: "Cert 4 Detail / ID", default: "Credential ID C4V4R3RH7FVC - SQL, R, Spreadsheets & Visualization", multiline: false },
    CopySpec { key: "cred.c4_url", group: "credentials", label: "Cert 4 Verification URL", default: "https://www.coursera.org/account/accomplishments/specialization/certificate/C4V4R3RH7FVC", multiline: false },
    CopySpec { key: "cred.c5_title", group: "credentials", label: "Cert 5 Title", default: "Gemini API Developer Competition - AntiNSFW", multiline: false },
    CopySpec { key: "cred.c5_issuer", group: "credentials", label: "Cert 5 Issuer", default: "Google AI for Developers (ai.google.dev)", multiline: false },
    CopySpec { key: "cred.c5_meta", group: "credentials", label: "Cert 5 Detail / ID", default: "Multimodal Content Safety Filter - Gemini API & Firebase", multiline: false },
    CopySpec { key: "cred.c5_url", group: "credentials", label: "Cert 5 Verification URL", default: "https://contentguardian-ai.web.app/", multiline: false },
    CopySpec { key: "cred.c6_title", group: "credentials", label: "Cert 6 Title", default: "1st Place Work In Tech - Mosiga App", multiline: false },
    CopySpec { key: "cred.c6_issuer", group: "credentials", label: "Cert 6 Issuer", default: "Work In Tech Business Plan", multiline: false },
    CopySpec { key: "cred.c6_meta", group: "credentials", label: "Cert 6 Detail / ID", default: "On-demand roadside service app - Flutter & Firebase", multiline: false },
    CopySpec { key: "cred.c6_url", group: "credentials", label: "Cert 6 Verification URL", default: "", multiline: false },

    // --- CONTACT, ASK & FOOTER ---
    CopySpec { key: "contact.heading", group: "contact_footer", label: "Contact Heading", default: "Let's talk.", multiline: false },
    CopySpec { key: "contact.subtitle", group: "contact_footer", label: "Contact Subtitle", default: "Rust (Proa, Loco, Axum), Laravel, or Flutter builds.", multiline: false },
    CopySpec { key: "contact.email", group: "contact_footer", label: "Contact Email", default: "lugata.ata@gmail.com", multiline: false },
    CopySpec { key: "contact.whatsapp", group: "contact_footer", label: "WhatsApp Digits", default: "083134831328", multiline: false },
    CopySpec { key: "contact.whatsapp_label", group: "contact_footer", label: "WhatsApp Display Label", default: "WA 083134831328", multiline: false },
    CopySpec { key: "contact.copy_btn", group: "contact_footer", label: "Copy Email Button", default: "Copy", multiline: false },
    CopySpec { key: "contact.copied_btn", group: "contact_footer", label: "Copied State Label", default: "Copied", multiline: false },
    CopySpec { key: "contact.label_name", group: "contact_footer", label: "Form Label: Name", default: "Name", multiline: false },
    CopySpec { key: "contact.ph_name", group: "contact_footer", label: "Form Placeholder: Name", default: "Your name", multiline: false },
    CopySpec { key: "contact.label_email", group: "contact_footer", label: "Form Label: Email", default: "Email", multiline: false },
    CopySpec { key: "contact.ph_email", group: "contact_footer", label: "Form Placeholder: Email", default: "you@company.com", multiline: false },
    CopySpec { key: "contact.label_msg", group: "contact_footer", label: "Form Label: Message", default: "Message", multiline: false },
    CopySpec { key: "contact.ph_msg", group: "contact_footer", label: "Form Placeholder: Message", default: "Brief note...", multiline: false },
    CopySpec { key: "contact.submit_btn", group: "contact_footer", label: "Contact Submit Button", default: "Send message", multiline: false },
    CopySpec { key: "ask.toggle_label", group: "contact_footer", label: "Ask Widget Button", default: "Ask lugata.", multiline: false },
    CopySpec { key: "ask.drawer_title", group: "contact_footer", label: "Ask Drawer Header", default: "lugata. Quick Info", multiline: false },
    CopySpec { key: "ask.prompt", group: "contact_footer", label: "Ask Intro Prompt", default: "Pick a topic or ask briefly.", multiline: false },
    CopySpec { key: "ask.input_ph", group: "contact_footer", label: "Ask Input Placeholder", default: "Ask about tech stack...", multiline: false },
    CopySpec { key: "ask.ans_banking", group: "contact_footer", label: "Ask Answer: Rust", default: "Fullstack Rust development using Proa (SSR), Loco, and Axum with Tokio and PostgreSQL (SQLx).", multiline: true },
    CopySpec { key: "ask.ans_doc", group: "contact_footer", label: "Ask Answer: Laravel", default: "Fullstack web development with Laravel, PHP, REST APIs, and relational databases (PostgreSQL & MySQL).", multiline: true },
    CopySpec { key: "ask.ans_projects", group: "contact_footer", label: "Ask Answer: Projects", default: "Fullstack portfolio built across Rust (Proa, Loco, Axum), Laravel, and Flutter. Inspect live entries in the Projects catalog.", multiline: true },
    CopySpec { key: "ask.ans_stack", group: "contact_footer", label: "Ask Answer: Stack", default: "Core Stack: Rust (Proa, Loco, Axum), Laravel, Flutter, Tailwind CSS, PostgreSQL, MySQL, Redis.", multiline: true },
    CopySpec { key: "ask.ans_contact", group: "contact_footer", label: "Ask Answer: Contact", default: "Email lugata.ata@gmail.com or WhatsApp 083134831328.", multiline: false },
    CopySpec { key: "footer.tagline", group: "contact_footer", label: "Footer Role Tagline", default: "Fullstack Developer -\nRust (Proa, Loco, Axum), Laravel, Flutter", multiline: true },
    CopySpec { key: "footer.systems_heading", group: "contact_footer", label: "Footer Stack Heading", default: "Core Stack", multiline: false },
    CopySpec { key: "footer.sys_1", group: "contact_footer", label: "Footer Stack 1", default: "Rust (Proa, Loco, Axum)", multiline: false },
    CopySpec { key: "footer.sys_2", group: "contact_footer", label: "Footer Stack 2", default: "Laravel", multiline: false },
    CopySpec { key: "footer.sys_3", group: "contact_footer", label: "Footer Stack 3", default: "Flutter", multiline: false },
    CopySpec { key: "footer.explore_heading", group: "contact_footer", label: "Footer Explore Heading", default: "Explore", multiline: false },
    CopySpec { key: "footer.touch_heading", group: "contact_footer", label: "Footer Touch Heading", default: "Get in touch", multiline: false },
    CopySpec { key: "footer.copyright", group: "contact_footer", label: "Footer Copyright", default: "© 2026 Dauw Bastha FL - Fullstack Developer", multiline: false },
    CopySpec { key: "footer.marquee", group: "contact_footer", label: "Footer Marquee Ribbon", default: "FULLSTACK DEVELOPER - RUST (PROA, LOCO, AXUM) - LARAVEL - FLUTTER - TAILWIND - POSTGRESQL -", multiline: false },
    CopySpec { key: "footer.see_you", group: "contact_footer", label: "Footer Close Heading", default: "See you around.", multiline: false },
    CopySpec { key: "footer.back_to_top", group: "contact_footer", label: "Back to Top Link", default: "Back to top", multiline: false },
    CopySpec { key: "footer.watermark", group: "contact_footer", label: "Giant Watermark Text", default: "LUGATA", multiline: false },
    CopySpec { key: "footer.speech_bubble", group: "contact_footer", label: "Developer Speech Bubble", default: "Fullstack - Rust, Laravel & Flutter", multiline: false },
    CopySpec { key: "analytics.ga_measurement_id", group: "contact_footer", label: "Google Analytics 4 ID (G-...)", default: "", multiline: false },

    // --- THEME COLORS (MANAGED IN /manage) ---
    CopySpec { key: "theme.dark_bg", group: "theme", label: "Dark Background", default: "#08080a", multiline: false },
    CopySpec { key: "theme.dark_surface", group: "theme", label: "Dark Surface / Card", default: "#111114", multiline: false },
    CopySpec { key: "theme.dark_text", group: "theme", label: "Dark Text", default: "#f5f5f7", multiline: false },
    CopySpec { key: "theme.dark_accent", group: "theme", label: "Dark Accent / Primary", default: "#ffffff", multiline: false },
    CopySpec { key: "theme.light_bg", group: "theme", label: "Light Background", default: "#f7f7f5", multiline: false },
    CopySpec { key: "theme.light_surface", group: "theme", label: "Light Surface / Card", default: "#ffffff", multiline: false },
    CopySpec { key: "theme.light_text", group: "theme", label: "Light Text", default: "#0a0a0c", multiline: false },
    CopySpec { key: "theme.light_accent", group: "theme", label: "Light Accent / Primary", default: "#0a0a0c", multiline: false },
];

pub fn sanitize_hex_color(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.len() == 7
        && trimmed.starts_with('#')
        && trimmed.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
    {
        Some(trimmed.to_ascii_lowercase())
    } else {
        None
    }
}

/// Validates strict `https://` URLs with no whitespace, controls, or attribute-breaking quotes/angles.
pub fn sanitize_https_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.len() <= 512
        && trimmed.starts_with("https://")
        && trimmed.len() > "https://".len()
        && !trimmed
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '<' | '>'))
    {
        Some(trimmed.to_string())
    } else {
        None
    }
}

/// Validates strict Google Analytics 4 Measurement ID (`G-` followed by 6..=20 uppercase alphanumeric chars).
pub fn sanitize_ga_measurement_id(raw: &str) -> Option<String> {
    let clean = raw.trim().to_ascii_uppercase();
    let suffix = clean.strip_prefix("G-")?;
    if (6..=20).contains(&suffix.len())
        && suffix
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    {
        Some(clean)
    } else {
        None
    }
}

/// Validates optional Google Search Console verification token (ASCII alphanumeric, `-`, `_`, 1..=128 chars).
pub fn sanitize_google_site_verification(raw: &str) -> Option<String> {
    let clean = raw.trim();
    if (1..=128).contains(&clean.len())
        && clean
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        Some(clean.to_string())
    } else {
        None
    }
}

pub fn find_spec(key: &str) -> Option<&'static CopySpec> {
    COPY_SPECS.iter().find(|s| s.key == key)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteCopy {
    pub values: BTreeMap<String, String>,
}

impl Default for SiteCopy {
    fn default() -> Self {
        let mut values = BTreeMap::new();
        for spec in COPY_SPECS {
            values.insert(spec.key.to_string(), spec.default.to_string());
        }
        Self { values }
    }
}

impl SiteCopy {
    pub fn get<'a>(&'a self, key: &str) -> &'a str {
        if let Some(v) = self.values.get(key) {
            return v.as_str();
        }
        find_spec(key).map(|s| s.default).unwrap_or("")
    }

    pub fn esc(&self, key: &str) -> String {
        escape_html(self.get(key))
    }

    pub fn esc_lines(&self, key: &str) -> String {
        self.get(key)
            .split('\n')
            .map(escape_html)
            .collect::<Vec<String>>()
            .join("<br>")
    }

    pub fn safe_https_url(&self, key: &str) -> Option<String> {
        sanitize_https_url(self.get(key))
    }

    pub fn safe_ga_id(&self) -> Option<String> {
        sanitize_ga_measurement_id(self.get("analytics.ga_measurement_id"))
    }

    pub fn set_clean(&mut self, key: &str, raw: &str) -> bool {
        let Some(spec) = find_spec(key) else {
            return false;
        };
        if spec.key == "analytics.ga_measurement_id" {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                self.values.insert(spec.key.to_string(), String::new());
                return true;
            }
            let Some(valid_id) = sanitize_ga_measurement_id(trimmed) else {
                return false;
            };
            self.values.insert(spec.key.to_string(), valid_id);
            return true;
        }
        if spec.key.starts_with("theme.") {
            let Some(hex) = sanitize_hex_color(raw) else {
                return false;
            };
            self.values.insert(spec.key.to_string(), hex);
            return true;
        }
        if spec.key.ends_with("_url") {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                if spec.key.starts_with("cred.c") {
                    self.values.insert(spec.key.to_string(), String::new());
                    return true;
                }
                return false;
            }
            let Some(valid_url) = sanitize_https_url(trimmed) else {
                return false;
            };
            self.values.insert(spec.key.to_string(), valid_url);
            return true;
        }
        let max_len = if spec.multiline { 600 } else { 220 };
        let normalized = raw.replace("\r\n", "\n");
        let clean: String = normalized.trim().chars().take(max_len).collect();
        if clean.is_empty() {
            if spec.key.starts_with("cred.c5_") || spec.key.starts_with("cred.c6_") {
                self.values.insert(spec.key.to_string(), String::new());
                return true;
            }
            return false;
        }
        self.values.insert(spec.key.to_string(), clean);
        true
    }

    pub fn update_from_json(&mut self, raw: &str) {
        for (key, val) in json::extract_str_map(raw) {
            self.set_clean(&key, &val);
        }
    }

    pub fn to_values_json(&self) -> String {
        let pairs: Vec<String> = COPY_SPECS
            .iter()
            .map(|spec| format!(r#""{}":"{}""#, spec.key, escape_json(self.get(spec.key))))
            .collect();
        format!("{{{}}}", pairs.join(","))
    }

    pub fn to_api_json(&self) -> String {
        let specs_json: Vec<String> = COPY_SPECS
            .iter()
            .map(|spec| {
                format!(
                    r#"{{"key":"{}","group":"{}","label":"{}","value":"{}","multiline":{}}}"#,
                    spec.key,
                    spec.group,
                    escape_json(spec.label),
                    escape_json(self.get(spec.key)),
                    spec.multiline
                )
            })
            .collect();
        format!(
            r#"{{"values":{},"specs":[{}]}}"#,
            self.to_values_json(),
            specs_json.join(",")
        )
    }
}
