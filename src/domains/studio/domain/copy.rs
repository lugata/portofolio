// src/apps/studio/models/copy.rs
// Central softcoded registry for all visible portfolio copy, navigation drawer items,
// filter tabs, bench station tabs, studio workspace tabs, tech stack & footer strings.

use std::collections::BTreeMap;

use crate::common::{escape_html, escape_json, json};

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

pub const COPY_GROUPS: [CopyGroup; 6] = [
    CopyGroup { slug: "menus", label: "Menus & Tabs" },
    CopyGroup { slug: "hero", label: "Hero & About" },
    CopyGroup { slug: "bench", label: "Systems & Bench" },
    CopyGroup { slug: "projects", label: "Projects & Catalog" },
    CopyGroup { slug: "stack_track", label: "Stack & Build Track" },
    CopyGroup { slug: "contact_footer", label: "Contact, Ask & Footer" },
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
    CopySpec { key: "tab.stop_0", group: "menus", label: "Station Tab 1", default: "Axum · Laravel", multiline: false },
    CopySpec { key: "tab.stop_1", group: "menus", label: "Station Tab 2", default: "Flutter · Tailwind", multiline: false },
    CopySpec { key: "tab.stop_2", group: "menus", label: "Station Tab 3", default: "PostgreSQL · Redis", multiline: false },
    CopySpec { key: "tab.stop_3", group: "menus", label: "Station Tab 4", default: "ONNX · PyTorch", multiline: false },
    CopySpec { key: "tab.ask_banking", group: "menus", label: "Ask Tab: Banking", default: "Core Banking & Jemput Bola", multiline: false },
    CopySpec { key: "tab.ask_doc", group: "menus", label: "Ask Tab: Doc Engine", default: "Document Engine", multiline: false },
    CopySpec { key: "tab.ask_projects", group: "menus", label: "Ask Tab: Projects", default: "All Projects", multiline: false },
    CopySpec { key: "tab.ask_stack", group: "menus", label: "Ask Tab: Stack", default: "Stack", multiline: false },
    CopySpec { key: "tab.ask_contact", group: "menus", label: "Ask Tab: Contact", default: "Contact", multiline: false },
    CopySpec { key: "conn.c1", group: "menus", label: "Connector 01 Label", default: "Core Systems", multiline: false },
    CopySpec { key: "conn.c2", group: "menus", label: "Connector 02 Label", default: "Projects", multiline: false },
    CopySpec { key: "conn.c3", group: "menus", label: "Connector 03 Label", default: "Stack", multiline: false },
    CopySpec { key: "conn.c4", group: "menus", label: "Connector 04 Label", default: "Track", multiline: false },
    CopySpec { key: "conn.c5", group: "menus", label: "Connector 05 Label", default: "Contact", multiline: false },
    CopySpec { key: "conn.c6", group: "menus", label: "Connector 06 Label", default: "Close", multiline: false },
    CopySpec { key: "manage.eyebrow", group: "menus", label: "Studio Eyebrow", default: "Softcode Database Studio", multiline: false },
    CopySpec { key: "manage.heading", group: "menus", label: "Studio Heading", default: "Motion & Portfolio Manager", multiline: false },
    CopySpec { key: "tab.manage_all", group: "menus", label: "Studio Tab: All", default: "All Panels", multiline: false },
    CopySpec { key: "tab.manage_motion", group: "menus", label: "Studio Tab: Motion", default: "Motion & Physics", multiline: false },
    CopySpec { key: "tab.manage_texts", group: "menus", label: "Studio Tab: Texts", default: "Texts & Menu Tabs", multiline: false },
    CopySpec { key: "tab.manage_projects", group: "menus", label: "Studio Tab: Projects", default: "Projects DB", multiline: false },
    CopySpec { key: "tab.manage_media", group: "menus", label: "Studio Tab: Media", default: "Media & Profile", multiline: false },

    // --- HERO & ABOUT ---
    CopySpec { key: "brand.app_title", group: "hero", label: "Navbar / Page Brand", default: "lugata", multiline: false },
    CopySpec { key: "brand.name", group: "hero", label: "Display Wordmark", default: "lugata.", multiline: false },
    CopySpec { key: "hero.role_tag", group: "hero", label: "Hero Big Title (2 words)", default: "FULLSTACK DEVELOPER", multiline: false },
    CopySpec { key: "hero.period", group: "hero", label: "Hero Period", default: "2018 — 2026", multiline: false },
    CopySpec { key: "hero.sub_badge", group: "hero", label: "Hero Sub Badge", default: "{ CORE BANKING · JEMPUT BOLA · DOC ENGINE · FULLSTACK }", multiline: false },
    CopySpec { key: "hero.scroll_cue", group: "hero", label: "Hero Scroll Cue", default: "Scroll", multiline: false },
    CopySpec { key: "hero.eyebrow", group: "hero", label: "About Role Eyebrow", default: "Fullstack Developer", multiline: false },
    CopySpec { key: "hero.display_name", group: "hero", label: "About Display Name", default: "Dauw Bastha FL", multiline: false },
    CopySpec { key: "hero.quote", group: "hero", label: "Personal Quote", default: "Pleasure in the job puts perfection in the work.", multiline: false },
    CopySpec { key: "hero.core_line", group: "hero", label: "Core Highlight Line", default: "Core Banking · Jemput Bola · Doc Engine", multiline: false },
    CopySpec { key: "hero.campus", group: "hero", label: "Education / Affiliation", default: "ITB Yadika Pasuruan · Fakultas Teknologi Informasi", multiline: false },
    CopySpec { key: "hero.portrait_badge", group: "hero", label: "Portrait Corner Badge", default: "LUGATA // FULLSTACK", multiline: false },
    CopySpec { key: "hero.back_subtitle", group: "hero", label: "3D Back Card Subtitle", default: "Fullstack · Systems", multiline: false },
    CopySpec { key: "hero.bio", group: "hero", label: "About Bio Paragraph", default: "Fullstack developer building Core Banking Systems, BPR Jemput Bola mobile apps, and high-speed Document Engines.", multiline: true },
    CopySpec { key: "hero.cta_projects", group: "hero", label: "Hero CTA 1", default: "Projects", multiline: false },
    CopySpec { key: "hero.cta_systems", group: "hero", label: "Hero CTA 2", default: "Core Systems", multiline: false },
    CopySpec { key: "hero.cta_catalog", group: "hero", label: "Hero CTA 3", default: "All Work", multiline: false },

    // --- SYSTEMS & BENCH ---
    CopySpec { key: "bench.heading", group: "bench", label: "Systems Heading", default: "Systems\nArchitecture.", multiline: true },
    CopySpec { key: "bench.subtitle", group: "bench", label: "Systems Subtitle", default: "Production engineering across Core Banking, BPR Jemput Bola, and sub-10ms Document Engines.", multiline: true },
    CopySpec { key: "bench.physics_label", group: "bench", label: "Bench Presets Label", default: "Physics feel", multiline: false },
    CopySpec { key: "bench.station_label", group: "bench", label: "Bench Station Label", default: "Tech stack station", multiline: false },
    CopySpec { key: "bench.plate_fig", group: "bench", label: "Bench Plate Fig", default: "FIG 01", multiline: false },
    CopySpec { key: "bench.plate_title", group: "bench", label: "Bench Plate Title", default: "Animato RK4 Bench", multiline: false },
    CopySpec { key: "bench.plate_hint", group: "bench", label: "Bench Plate Hint", default: "Drag · Presets · Arrows", multiline: false },
    CopySpec { key: "bench.skill_0", group: "bench", label: "Station 1 Skills Readout", default: "Backend · Axum, Tokio, Laravel, Express, .NET", multiline: false },
    CopySpec { key: "bench.skill_1", group: "bench", label: "Station 2 Skills Readout", default: "Mobile & Frontend · Flutter, BLoC, Tailwind CSS, Android SDK", multiline: false },
    CopySpec { key: "bench.skill_2", group: "bench", label: "Station 3 Skills Readout", default: "Database & Cloud · PostgreSQL, MySQL, Firebase, Redis", multiline: false },
    CopySpec { key: "bench.skill_3", group: "bench", label: "Station 4 Skills Readout", default: "AI & Vision · ONNX Runtime, PyTorch, OpenCV, PaddleOCR", multiline: false },
    CopySpec { key: "bench.exp1_tag", group: "bench", label: "Experience Card 1 Tag", default: "01 // Banking", multiline: false },
    CopySpec { key: "bench.exp1_title", group: "bench", label: "Experience Card 1 Title", default: "Core Banking System", multiline: false },
    CopySpec { key: "bench.exp1_desc", group: "bench", label: "Experience Card 1 Desc", default: "Double-entry ledger, chart of accounts, journal engine & real-time trial balance in Rust, Axum & PostgreSQL.", multiline: true },
    CopySpec { key: "bench.exp2_tag", group: "bench", label: "Experience Card 2 Tag", default: "02 // Field Mobile", multiline: false },
    CopySpec { key: "bench.exp2_title", group: "bench", label: "Experience Card 2 Title", default: "Surasari Jemput Bola", multiline: false },
    CopySpec { key: "bench.exp2_desc", group: "bench", label: "Experience Card 2 Desc", default: "BPR field savings pickup app with live core API sync, offline queue & Bluetooth thermal receipt printing.", multiline: true },
    CopySpec { key: "bench.exp3_tag", group: "bench", label: "Experience Card 3 Tag", default: "03 // Engine", multiline: false },
    CopySpec { key: "bench.exp3_title", group: "bench", label: "Experience Card 3 Title", default: "Document Template Engine", multiline: false },
    CopySpec { key: "bench.exp3_desc", group: "bench", label: "Experience Card 3 Desc", default: "Sub-10ms DOCX, XLSX & PDF generator built in zero-bloat Rust (rlib, C-ABI, CLI).", multiline: true },

    // --- PROJECTS & CATALOG ---
    CopySpec { key: "projects.heading", group: "projects", label: "Projects Heading", default: "Selected\nProjects", multiline: true },
    CopySpec { key: "projects.subtitle", group: "projects", label: "Projects Subtitle Suffix", default: "builds across Rust, Fullstack, AI, Mobile & Design.", multiline: false },
    CopySpec { key: "projects.all_link", group: "projects", label: "All Work Link", default: "All Work", multiline: false },
    CopySpec { key: "projects.archive_heading", group: "projects", label: "Archive Index Heading", default: "Local Builds Index", multiline: false },
    CopySpec { key: "projects.archive_badge", group: "projects", label: "Archive Badge", default: "Spec · JSON", multiline: false },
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
    CopySpec { key: "stack.col1_tags", group: "stack_track", label: "Stack Col 1 Tags (* primary)", default: "Axum*, Tokio, Laravel*, Express, .NET", multiline: false },
    CopySpec { key: "stack.col2_title", group: "stack_track", label: "Stack Column 2 Title", default: "Mobile & Frontend", multiline: false },
    CopySpec { key: "stack.col2_desc", group: "stack_track", label: "Stack Column 2 Desc", default: "Cross-platform & reactive interfaces.", multiline: false },
    CopySpec { key: "stack.col2_tags", group: "stack_track", label: "Stack Col 2 Tags (* primary)", default: "Flutter*, BLoC, Tailwind CSS*, Android SDK, Gradio", multiline: false },
    CopySpec { key: "stack.col3_title", group: "stack_track", label: "Stack Column 3 Title", default: "Database & Cloud", multiline: false },
    CopySpec { key: "stack.col3_desc", group: "stack_track", label: "Stack Column 3 Desc", default: "Relational storage, caching & realtime BaaS.", multiline: false },
    CopySpec { key: "stack.col3_tags", group: "stack_track", label: "Stack Col 3 Tags (* primary)", default: "PostgreSQL*, MySQL*, Firebase, Redis", multiline: false },
    CopySpec { key: "stack.col4_title", group: "stack_track", label: "Stack Column 4 Title", default: "AI & Vision Frameworks", multiline: false },
    CopySpec { key: "stack.col4_desc", group: "stack_track", label: "Stack Column 4 Desc", default: "Inference runtimes, OCR & deep learning.", multiline: false },
    CopySpec { key: "stack.col4_tags", group: "stack_track", label: "Stack Col 4 Tags (* primary)", default: "ONNX Runtime*, PyTorch*, OpenCV, PaddleOCR, Demucs", multiline: false },
    CopySpec { key: "track.heading", group: "stack_track", label: "Build Track Heading", default: "Build Track.", multiline: false },
    CopySpec { key: "track.subtitle", group: "stack_track", label: "Build Track Subtitle", default: "Recent systems to mobile roots.", multiline: false },
    CopySpec { key: "track.m1_period", group: "stack_track", label: "Track 1 Period", default: "Core Banking", multiline: false },
    CopySpec { key: "track.m1_role", group: "stack_track", label: "Track 1 Role", default: "Fullstack Systems", multiline: false },
    CopySpec { key: "track.m1_focus", group: "stack_track", label: "Track 1 Focus", default: "Ledger · Trial Balance", multiline: false },
    CopySpec { key: "track.m1_desc", group: "stack_track", label: "Track 1 Desc", default: "core_banking_system with double-entry accounting, PostgreSQL & Axum API.", multiline: true },
    CopySpec { key: "track.m2_period", group: "stack_track", label: "Track 2 Period", default: "Jemput Bola", multiline: false },
    CopySpec { key: "track.m2_role", group: "stack_track", label: "Track 2 Role", default: "Field Banking Mobile", multiline: false },
    CopySpec { key: "track.m2_focus", group: "stack_track", label: "Track 2 Focus", default: "Flutter · Thermal Print", multiline: false },
    CopySpec { key: "track.m2_desc", group: "stack_track", label: "Track 2 Desc", default: "Surasari Jemput Bola for BPR field collection, live API sync & receipt print.", multiline: true },
    CopySpec { key: "track.m3_period", group: "stack_track", label: "Track 3 Period", default: "Document Engine", multiline: false },
    CopySpec { key: "track.m3_role", group: "stack_track", label: "Track 3 Role", default: "Sub-10ms Office & PDF", multiline: false },
    CopySpec { key: "track.m3_focus", group: "stack_track", label: "Track 3 Focus", default: "DOCX · XLSX · C-ABI", multiline: false },
    CopySpec { key: "track.m3_desc", group: "stack_track", label: "Track 3 Desc", default: "doc-template-engine & TemplateFileEngine for high-throughput documents.", multiline: true },
    CopySpec { key: "track.m4_period", group: "stack_track", label: "Track 4 Period", default: "2018–2025", multiline: false },
    CopySpec { key: "track.m4_role", group: "stack_track", label: "Track 4 Role", default: "Fullstack, AI & Awards", multiline: false },
    CopySpec { key: "track.m4_focus", group: "stack_track", label: "Track 4 Focus", default: "1st Work In Tech · Skripsi", multiline: false },
    CopySpec { key: "track.m4_desc", group: "stack_track", label: "Track 4 Desc", default: "Mosiga App, Bening App, AutoPasFotoWeb, Web Car CRUD & SPMI.", multiline: true },

    // --- CONTACT, ASK & FOOTER ---
    CopySpec { key: "contact.heading", group: "contact_footer", label: "Contact Heading", default: "Let's talk.", multiline: false },
    CopySpec { key: "contact.subtitle", group: "contact_footer", label: "Contact Subtitle", default: "Systems, AI, or mobile builds.", multiline: false },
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
    CopySpec { key: "contact.submit_btn", group: "contact_footer", label: "Contact Submit Button", default: "Draft email", multiline: false },
    CopySpec { key: "ask.toggle_label", group: "contact_footer", label: "Ask Widget Button", default: "Ask lugata.", multiline: false },
    CopySpec { key: "ask.drawer_title", group: "contact_footer", label: "Ask Drawer Header", default: "lugata. Quick Info", multiline: false },
    CopySpec { key: "ask.prompt", group: "contact_footer", label: "Ask Intro Prompt", default: "Pick a topic or ask briefly.", multiline: false },
    CopySpec { key: "ask.input_ph", group: "contact_footer", label: "Ask Input Placeholder", default: "Ask about projects...", multiline: false },
    CopySpec { key: "ask.ans_banking", group: "contact_footer", label: "Ask Answer: Banking", default: "Developed Core Banking System (double-entry ledger, trial balance in Rust/Axum/PostgreSQL) and Surasari Jemput Bola (BPR field savings app with Bluetooth thermal print).", multiline: true },
    CopySpec { key: "ask.ans_doc", group: "contact_footer", label: "Ask Answer: Doc Engine", default: "Built sub-10ms Document Template Engine (doc-template-engine & TemplateFileEngine) supporting DOCX, XLSX & PDF across Rust rlib, C-ABI, and CLI.", multiline: true },
    CopySpec { key: "ask.ans_projects", group: "contact_footer", label: "Ask Answer: Projects", default: "26 fullstack, mobile, AI, desktop, and brand builds including core_banking_system, Surasari Jemput Bola, doc-template-engine, Mosiga App, Bening App & Web Car CRUD.", multiline: true },
    CopySpec { key: "ask.ans_stack", group: "contact_footer", label: "Ask Answer: Stack", default: "Frameworks & Tech: Axum, Tokio, Laravel, Express, .NET, Flutter, BLoC, Tailwind CSS, Android SDK, Gradio, PostgreSQL, MySQL, Firebase, Redis, ONNX Runtime, PyTorch, OpenCV, PaddleOCR, Demucs.", multiline: true },
    CopySpec { key: "ask.ans_contact", group: "contact_footer", label: "Ask Answer: Contact", default: "Email lugata.ata@gmail.com or WhatsApp 083134831328.", multiline: false },
    CopySpec { key: "footer.tagline", group: "contact_footer", label: "Footer Role Tagline", default: "Fullstack Developer ·\nCore Banking, Jemput Bola & Doc Engine", multiline: true },
    CopySpec { key: "footer.systems_heading", group: "contact_footer", label: "Footer Systems Heading", default: "Systems Built", multiline: false },
    CopySpec { key: "footer.sys_1", group: "contact_footer", label: "Footer System 1", default: "Core Banking System", multiline: false },
    CopySpec { key: "footer.sys_2", group: "contact_footer", label: "Footer System 2", default: "Surasari Jemput Bola", multiline: false },
    CopySpec { key: "footer.sys_3", group: "contact_footer", label: "Footer System 3", default: "Document Template Engine", multiline: false },
    CopySpec { key: "footer.explore_heading", group: "contact_footer", label: "Footer Explore Heading", default: "Explore", multiline: false },
    CopySpec { key: "footer.touch_heading", group: "contact_footer", label: "Footer Touch Heading", default: "Get in touch", multiline: false },
    CopySpec { key: "footer.copyright", group: "contact_footer", label: "Footer Copyright", default: "© 2026 Dauw Bastha FL • Fullstack Developer", multiline: false },
    CopySpec { key: "footer.marquee", group: "contact_footer", label: "Footer Marquee Ribbon", default: "FULLSTACK DEVELOPER • CORE BANKING • JEMPUT BOLA • DOC ENGINE • AXUM • LARAVEL • FLUTTER • TAILWIND • POSTGRESQL •", multiline: false },
    CopySpec { key: "footer.see_you", group: "contact_footer", label: "Footer Close Heading", default: "See you around.", multiline: false },
    CopySpec { key: "footer.back_to_top", group: "contact_footer", label: "Back to Top Link", default: "Back to top", multiline: false },
    CopySpec { key: "footer.watermark", group: "contact_footer", label: "Giant Watermark Text", default: "LUGATA", multiline: false },
    CopySpec { key: "footer.speech_bubble", group: "contact_footer", label: "Developer Speech Bubble", default: "Fullstack · Core Banking & Jemput Bola", multiline: false },
];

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

    pub fn set_clean(&mut self, key: &str, raw: &str) -> bool {
        let Some(spec) = find_spec(key) else {
            return false;
        };
        let max_len = if spec.multiline { 600 } else { 220 };
        let normalized = raw.replace("\r\n", "\n");
        let clean: String = normalized.trim().chars().take(max_len).collect();
        if clean.is_empty() {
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

