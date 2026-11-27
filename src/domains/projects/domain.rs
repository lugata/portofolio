// src/apps/projects/models.rs
// Project domain model + lightweight derived classification helper.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub tech_stack: Vec<String>,
}

/// Visual & filtering domain derived directly from a project's stack.
/// Keeps `Project` minimal and backwards-compatible with existing tests and SQL schema.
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

    /// Subtle minimal monochrome blueprint glyph rendered inside each folder peeking sheet.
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
