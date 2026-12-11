use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::db::repo;
use crate::db::DbPool;
use crate::models::sanitize_media_url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub tech_stack: Vec<String>,
}

/// Public links associated with flagship or published projects.
pub fn project_links(title: &str) -> &'static [(&'static str, &'static str)] {
    if title.eq_ignore_ascii_case("doc-template-engine") {
        &[
            (
                "Live Playground",
                "https://lugata.github.io/doc-template-engine-demo/",
            ),
            ("crates.io", "https://crates.io/crates/doc-template-engine"),
            ("docs.rs", "https://docs.rs/doc-template-engine"),
            ("GitHub", "https://github.com/lugata/doc-template-engine"),
        ]
    } else if title.eq_ignore_ascii_case("Bening App") {
        &[("GitHub", "https://github.com/lugata/unblurapp")]
    } else if title.eq_ignore_ascii_case("Mosiga App") {
        &[("GitHub", "https://github.com/lugata/mosiga_user")]
    } else if title.eq_ignore_ascii_case("Anti NSFW AI") {
        &[("Live App", "https://contentguardian-ai.web.app/")]
    } else {
        &[]
    }
}

/// Visual & filtering domain derived directly from a project's stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectDomain {
    Rust,
    Fullstack,
    Ai,
    Mobile,
    Design,
    Ops,
}

impl ProjectDomain {
    pub fn from_project(project: &Project) -> Self {
        let joined = project
            .tech_stack
            .iter()
            .map(|s| s.to_ascii_lowercase())
            .collect::<Vec<_>>()
            .join(" ");
        let title = project.title.to_ascii_lowercase();

        if joined.contains("rust") || joined.contains("wasm") || joined.contains("std-only") {
            Self::Rust
        } else if joined.contains("laravel")
            || joined.contains("php")
            || joined.contains("mysql")
            || joined.contains("vb.net")
            || joined.contains("fullstack")
        {
            Self::Fullstack
        } else if joined.contains("python")
            || joined.contains("onnx")
            || joined.contains("sdxl")
            || joined.contains("demucs")
            || joined.contains("paddleocr")
            || joined.contains("phash")
            || joined.contains("google ai")
            || joined.contains("ai vision")
            || title.contains("ocr")
            || title.contains("batik")
            || title.contains("ssim")
        {
            Self::Ai
        } else if joined.contains("flutter")
            || joined.contains("dart")
            || joined.contains("bloc")
            || joined.contains("android")
            || joined.contains("java")
        {
            Self::Mobile
        } else if joined.contains("brand")
            || joined.contains("logo")
            || joined.contains("vector")
            || joined.contains("typography")
        {
            Self::Design
        } else {
            Self::Ops
        }
    }

    pub const fn slug(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Fullstack => "fullstack",
            Self::Ai => "ai",
            Self::Mobile => "mobile",
            Self::Design => "design",
            Self::Ops => "ops",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Fullstack => "Fullstack",
            Self::Ai => "AI / Vision",
            Self::Mobile => "Mobile",
            Self::Design => "Design",
            Self::Ops => "Automation",
        }
    }

    pub const fn motif_svg(self) -> &'static str {
        match self {
            Self::Rust => {
                r###"<svg class="w-4 h-4 shrink-0 opacity-75" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><polygon points="12 2 21 7 21 17 12 22 3 17 3 7"/><path d="M12 22V12M21 7l-9 5-9-5"/></svg>"###
            }
            Self::Fullstack => {
                r###"<svg class="w-4 h-4 shrink-0 opacity-75" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><rect x="3" y="4" width="18" height="6" rx="1.5"/><rect x="3" y="14" width="18" height="6" rx="1.5"/><line x1="7" y1="7" x2="7.01" y2="7"/><line x1="7" y1="17" x2="7.01" y2="17"/></svg>"###
            }
            Self::Ai => {
                r###"<svg class="w-4 h-4 shrink-0 opacity-75" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><circle cx="12" cy="12" r="3"/><path d="M12 2v4M12 18v4M4.93 4.93l2.83 2.83M16.24 16.24l2.83 2.83M2 12h4M18 12h4M4.93 19.07l2.83-2.83M16.24 7.76l2.83-2.83"/></svg>"###
            }
            Self::Mobile => {
                r###"<svg class="w-4 h-4 shrink-0 opacity-75" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><rect x="6" y="2" width="12" height="20" rx="2.5"/><line x1="10" y1="18" x2="14" y2="18"/></svg>"###
            }
            Self::Design => {
                r###"<svg class="w-4 h-4 shrink-0 opacity-75" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><path d="M12 19l7-7 3 3-7 7-3-3z"/><path d="M18 13l-1.5-7.5L2 2l3.5 14.5L13 18l5-5z"/></svg>"###
            }
            Self::Ops => {
                r###"<svg class="w-4 h-4 shrink-0 opacity-75" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><path d="M4 17l6-6-6-6M12 19h8"/></svg>"###
            }
        }
    }
}

#[derive(Clone)]
pub struct ProjectStore {
    db: DbPool,
    data: Arc<RwLock<Vec<Project>>>,
    images: Arc<RwLock<HashMap<u64, String>>>,
}

impl Default for ProjectStore {
    fn default() -> Self {
        Self::new()
    }
}

fn project(id: u64, title: &str, description: &str, stack: &[&str]) -> Project {
    Project {
        id,
        title: title.to_string(),
        description: description.to_string(),
        tech_stack: stack.iter().map(|s| (*s).to_string()).collect(),
    }
}

impl ProjectStore {
    pub fn new() -> Self {
        Self {
            db: DbPool::disabled(),
            data: Arc::new(RwLock::new(seed_projects())),
            images: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn with_db(db: DbPool) -> Self {
        let mut loaded_images = HashMap::new();
        let projects_data = if let Some(pool) = db.pg() {
            match repo::load_projects(pool).await {
                Ok((rows, imgs)) if !rows.is_empty() => {
                    loaded_images = imgs;
                    rows
                }
                Ok((_, imgs)) => {
                    loaded_images = imgs;
                    seed_projects()
                }
                Err(err) => {
                    tracing::warn!(error = %err, "failed to load projects from PostgreSQL; using seed list");
                    seed_projects()
                }
            }
        } else {
            seed_projects()
        };

        Self {
            db,
            data: Arc::new(RwLock::new(projects_data)),
            images: Arc::new(RwLock::new(loaded_images)),
        }
    }
}

fn seed_projects() -> Vec<Project> {
    vec![
        project(
            1,
            "core_banking_system",
            "Modular Rust core banking, ledger & trial balance.",
            &["Rust", "Axum", "WASM", "PostgreSQL"],
        ),
        project(
            2,
            "AutoPasFotoWeb",
            "Client-side Rust WASM ID photo & 4R studio.",
            &["Rust", "WASM", "ONNX"],
        ),
        project(
            3,
            "doc-template-engine",
            "Pure-Rust DOCX, XLSX, TXT/CSV/XML & lossless PDF engine on crates.io (rlib, C-ABI, CLI) with interactive Live Playground.",
            &["Rust", "crates.io", "C-ABI", "PDF", "WASM Demo"],
        ),
        project(
            4,
            "Surasari Jemput Bola",
            "BPR field savings app with Bluetooth thermal print.",
            &["Flutter", "Firebase", "Core API"],
        ),
        project(
            5,
            "AutoPasFoto",
            "Offline Rust CLI ID photo via RetinaFace & MODNet.",
            &["Rust", "ONNX", "CLI"],
        ),
        project(
            6,
            "TemplateFileEngine",
            "Zero-dependency std-only Rust document processor.",
            &["Rust", "Std-Only"],
        ),
        project(
            7,
            "KTP OCR",
            "Indonesian e-KTP NIK extractor and validator.",
            &["Python", "PaddleOCR", "OpenCV"],
        ),
        project(
            8,
            "Batik Generator",
            "Real-time Batik synthesis via SDXL-Lightning.",
            &["Python", "SDXL", "PyTorch"],
        ),
        project(
            9,
            "music-separation",
            "AI multi-stem audio separation with Demucs v4.",
            &["Python", "Demucs", "Gradio"],
        ),
        project(
            10,
            "Mobile Engine Review CV",
            "Mobile CV scoring & review platform (mercv).",
            &["Flutter", "Firebase", "Gemini"],
        ),
        project(
            11,
            "Andal Project",
            "Cross-platform Flutter suite (andal_app, andal_web, bening_app).",
            &["Flutter", "Dart", "Web"],
        ),
        project(
            12,
            "botwa_broadcast",
            "Automated WhatsApp broadcast & scheduling service.",
            &["TypeScript", "Baileys", "Express"],
        ),
        project(
            13,
            "ImageScrollMagic",
            "Reactive Flutter BLoC image scroll motion engine.",
            &["Flutter", "BLoC"],
        ),
        project(
            14,
            "SSIM",
            "Parallel perceptual-hash image similarity deduplicator.",
            &["Python", "pHash", "BK-Tree"],
        ),
        project(
            15,
            "Mosiga App",
            "1st Place Work In Tech - On-demand roadside tire, tow & fuel app.",
            &["Flutter", "Firebase", "Maps"],
        ),
        project(
            16,
            "Bening App",
            "Top Project Juara Android 2024 (Google Nest 2) & ITB Yadika thesis - Mobile app + Python GAN face upscaling.",
            &["Flutter", "Firebase", "Python", "GAN", "AI Vision"],
        ),
        project(
            17,
            "Anti NSFW AI",
            "Gemini API Developer Competition - Multimodal NSFW chat & image moderation (contentguardian-ai.web.app).",
            &["TypeScript", "Firebase", "Gemini API", "Google AI"],
        ),
        project(
            18,
            "RT Sejahtera App",
            "Kelurahan Krapyakrejo smart citizen & letter workflow.",
            &["Flutter", "Google Script", "Firebase"],
        ),
        project(
            19,
            "Web Car CRUD",
            "Multi-criteria vehicle marketplace & search platform.",
            &["Laravel 11", "PHP", "MySQL"],
        ),
        project(
            20,
            "Web SPMI App",
            "Academic quality assurance & Kaprodi verification portal.",
            &["PHP", "MySQL", "Fullstack"],
        ),
        project(
            21,
            "Chat Wae App",
            "Native Android real-time room & user messaging app.",
            &["Java", "Android", "Mobile"],
        ),
        project(
            22,
            "Dealer App",
            "Desktop vehicle dealer, inventory & payment suite.",
            &["VB.Net", "MySQL", "Desktop"],
        ),
        project(
            23,
            "Perpus App",
            "Desktop library circulation & borrowing system.",
            &["VB.Net", "MySQL", "Desktop"],
        ),
        project(
            24,
            "HIMATEKLIS 13th Brand Kit",
            "Politeknik Negeri Madiun 13th anniversary poster & stationery.",
            &["Brand Design", "Typography", "Vector"],
        ),
        project(
            25,
            "LTWOND E-Sport Identity",
            "Competitive gaming emblem & blue-stone visual identity.",
            &["Logo Design", "Branding", "Vector"],
        ),
        project(
            26,
            "Logo FTI ITB Yadika",
            "Official Faculty of IT emblem & stationery system.",
            &["Brand Identity", "Academic", "Vector"],
        ),
    ]
}

impl ProjectStore {
    pub fn find_all(&self) -> Vec<Project> {
        self.data.read().unwrap().clone()
    }

    pub fn find_by_id(&self, id: u64) -> Option<Project> {
        self.data
            .read()
            .unwrap()
            .iter()
            .find(|p| p.id == id)
            .cloned()
    }

    pub fn image_for(&self, id: u64) -> Option<String> {
        self.images.read().unwrap().get(&id).cloned()
    }

    pub fn all_images(&self) -> HashMap<u64, String> {
        self.images.read().unwrap().clone()
    }

    pub async fn set_image(&self, id: u64, url: &str) -> bool {
        if !self.data.read().unwrap().iter().any(|p| p.id == id) {
            return false;
        }
        let clean = sanitize_media_url(url);
        {
            let mut imgs = self.images.write().unwrap();
            if clean.is_empty() {
                imgs.remove(&id);
            } else {
                imgs.insert(id, clean.clone());
            }
        }
        if let Some(pool) = self.db.pg() {
            if let Err(err) = repo::set_project_image(pool, id, &clean).await {
                tracing::warn!(error = %err, id, "failed to persist project image in PostgreSQL");
            }
        }
        true
    }

    pub async fn add(&self, title: &str, description: &str, tech_stack: Vec<String>) -> Project {
        if let Some(pool) = self.db.pg() {
            match repo::insert_project(pool, title, description, &tech_stack).await {
                Ok(created) => {
                    self.data.write().unwrap().push(created.clone());
                    return created;
                }
                Err(err) => {
                    tracing::warn!(error = %err, "PostgreSQL insert_project failed; adding in memory");
                }
            }
        }

        let mut list = self.data.write().unwrap();
        let new_id = list.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        let project = Project {
            id: new_id,
            title: title.to_string(),
            description: description.to_string(),
            tech_stack,
        };
        list.push(project.clone());
        project
    }

    pub async fn update(
        &self,
        id: u64,
        title: Option<&str>,
        description: Option<&str>,
        tech_stack: Option<Vec<String>>,
    ) -> Option<Project> {
        let updated = {
            let mut list = self.data.write().unwrap();
            let item = list.iter_mut().find(|p| p.id == id)?;
            if let Some(t) = title {
                item.title = t.to_string();
            }
            if let Some(d) = description {
                item.description = d.to_string();
            }
            if let Some(stack) = tech_stack {
                item.tech_stack = stack;
            }
            item.clone()
        };

        if let Some(pool) = self.db.pg() {
            if let Err(err) = repo::update_project(pool, &updated).await {
                tracing::warn!(error = %err, id, "failed to persist project update in PostgreSQL");
            }
        }
        Some(updated)
    }

    pub async fn delete(&self, id: u64) -> bool {
        let deleted = {
            let mut list = self.data.write().unwrap();
            let before = list.len();
            list.retain(|p| p.id != id);
            if list.len() < before {
                self.images.write().unwrap().remove(&id);
                true
            } else {
                false
            }
        };

        if deleted {
            if let Some(pool) = self.db.pg() {
                if let Err(err) = repo::delete_project(pool, id).await {
                    tracing::warn!(error = %err, id, "failed to delete project in PostgreSQL");
                }
            }
        }
        deleted
    }
}
