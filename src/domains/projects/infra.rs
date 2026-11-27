// src/apps/projects/store.rs
// Real local projects catalog discovered in c:\Project.
// Keep descriptions crisp and concise — one scannable line per project.

use super::domain::Project;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Clone)]
pub struct ProjectStore {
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
        let initial = vec![
            // Flagship 4 (featured as interactive physical folders)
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
                "Sub-10ms DOCX, XLSX & PDF engine (rlib, C-ABI, CLI).",
                &["Rust", "C-ABI", "PDF"],
            ),
            project(
                4,
                "Surasari Jemput Bola",
                "BPR field savings app with Bluetooth thermal print.",
                &["Flutter", "Firebase", "Core API"],
            ),
            // Complete Local Builds Archive (exact local project names)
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
            // Portofolio 2024 PDF Builds (Dauw Bastha Fiastat Lugata)
            project(
                15,
                "Mosiga App",
                "1st Place Work In Tech · On-demand roadside tire, tow & fuel app.",
                &["Flutter", "Firebase", "Maps"],
            ),
            project(
                16,
                "Bening App",
                "ITB Yadika thesis · One-touch AI photo enhancer.",
                &["Flutter", "Firebase", "AI Vision"],
            ),
            project(
                17,
                "Anti NSFW AI",
                "Google AI Competition · ContentGuardian real-time filter.",
                &["TypeScript", "Firebase", "Google AI"],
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
        ];

        Self {
            data: Arc::new(RwLock::new(initial)),
            images: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn find_all(&self) -> Vec<Project> {
        self.data.read().unwrap().clone()
    }

    pub fn find_by_id(&self, id: u64) -> Option<Project> {
        self.data.read().unwrap().iter().find(|p| p.id == id).cloned()
    }

    pub fn image_for(&self, id: u64) -> Option<String> {
        self.images.read().unwrap().get(&id).cloned()
    }

    pub fn all_images(&self) -> HashMap<u64, String> {
        self.images.read().unwrap().clone()
    }

    pub fn set_image(&self, id: u64, url: &str) -> bool {
        if !self.data.read().unwrap().iter().any(|p| p.id == id) {
            return false;
        }
        let clean = crate::common::sanitize_media_url(url);
        let mut imgs = self.images.write().unwrap();
        if clean.is_empty() {
            imgs.remove(&id);
        } else {
            imgs.insert(id, clean);
        }
        true
    }

    pub fn add(&self, title: &str, description: &str, tech_stack: Vec<String>) -> Project {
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

    pub fn update(
        &self,
        id: u64,
        title: Option<&str>,
        description: Option<&str>,
        tech_stack: Option<Vec<String>>,
    ) -> Option<Project> {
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
        Some(item.clone())
    }

    pub fn delete(&self, id: u64) -> bool {
        let mut list = self.data.write().unwrap();
        let before = list.len();
        list.retain(|p| p.id != id);
        if list.len() < before {
            self.images.write().unwrap().remove(&id);
            true
        } else {
            false
        }
    }
}
