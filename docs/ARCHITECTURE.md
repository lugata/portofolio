# Arsitektur `lugata.` Portfolio (`hello-proa` Scaffold + `sqlx` PostgreSQL)

Proyek ini meniru penuh struktur resmi **`hello-proa`** berbasis **Rust (Edition 2021, MSRV 1.98)**, **Proa (`0.4.1`)** di atas **Axum (`0.8.9`)** dan **Tokio**, dengan persistensi **PostgreSQL asinkron via `sqlx 0.8`** (`runtime-tokio`, `tls-rustls-ring-webpki`, `postgres`, `migrate`, `macros`) dan `#![forbid(unsafe_code)]`.

---

## 1. Alur Request (Request Lifecycle)

```text
HTTP Request
  └─▶ main.rs (Tokio + proa::axum::serve, graceful shutdown 30s)
        └─▶ routes.rs (TraceLayer → FrameworkBuilder + base_path + 8 MiB limit + RobotsTxt + CSRF)
              ├─▶ GET /          → pages::home::handler
              │                      ├─ Accept: text/markdown → HomePage (MdRenderSync)
              │                      └─ Default (browser)     → RootDocument<HomePage> (HTML)
              │                                                 + Vary: Accept & Link: </index.md>
              ├─▶ GET /index.md  → pages::home::markdown      → HomePage (MdRenderSync)
              ├─▶ GET /portfolio.md → pages::home::markdown   → HomePage (MdRenderSync)
              ├─▶ GET /projects  → pages::projects::handler   → RootDocument<ProjectsPage>
              ├─▶ GET /manage    → pages::manage::handler     → Root Login Gate / CMS Studio
              ├─▶ GET /healthz   → endpoints::health::live    → JSON { status, database }
              ├─▶ GET /readyz    → endpoints::health::ready   → JSON { status, database }
              ├─▶ /api/*         → endpoints::{auth,projects,users,animations,texts,media}
              │                      └─ AppState stores ↔ src/db/repo.rs (Extended Query $1..$N)
              └─▶ Assets         → PublicAssets fingerprinted (/_proa/immutable/...)
                                   atau fallback /static via static_assets.rs + /assets/images/{file}
```

---

## 2. Lapisan & Modul Utama

### A. Bootstrap, Konfigurasi & Error Handling

- **[src/main.rs](file:///c:/Project/Portofolio/src/main.rs)**: Entry point async (`#[tokio::main]`), menyalakan `tracing_subscriber`, memuat `Config::from_env()`, menginisialisasi `AppState::connect` (PostgreSQL + migrasi idempoten dengan `memory-fallback` aman), merakit router, lalu menjalankan `proa::axum::serve`.
- **[src/config.rs](file:///c:/Project/Portofolio/src/config.rs)** & **[.env.example](file:///c:/Project/Portofolio/.env.example)**: Membaca `PROA_HOST`/`APP_HOST`, `PORT`/`APP_PORT`, `PROA_BASE_PATH`, `DB_*`, `REDIS_*`, dan `ROOT_*` lewat `dotenvy`.
- **[src/app.rs](file:///c:/Project/Portofolio/src/app.rs)**: `AppState` menyimpan `Arc<Config>`, `DbPool`, `ProjectStore`, `UserStore`, `StudioStore`, dan `AuthStore`.
- **[src/error.rs](file:///c:/Project/Portofolio/src/error.rs)**: `AppError` (`thiserror`) membungkus `proa::WriteError`, error validasi, auth (`401`), dan not found (`404`) lewat `IntoResponse`.
- **[proa.config.rs](file:///c:/Project/Portofolio/proa.config.rs)**: Konfigurasi Proa CLI (`binary = "portfolio-api"`).

### B. Persistensi PostgreSQL via `sqlx::PgPool` (`src/db/`)

- **[src/db/mod.rs](file:///c:/Project/Portofolio/src/db/mod.rs)**: `DbPool` membungkus `Option<sqlx::PgPool>`, melakukan auto-create DB saat SQLSTATE `3D000`, menjalankan migrasi otomatis `sqlx::migrate!("./database/migrations")`, dan jatuh ke mode `memory-fallback` dengan aman bila PostgreSQL tidak terjangkau.
- **[src/db/repo.rs](file:///c:/Project/Portofolio/src/db/repo.rs)**: Query asinkron terparameter (`$1..$N`) melalui `sqlx::query` / `sqlx::query_scalar` (termasuk transaksi `save_texts` dan decoding native `TEXT[]`) untuk seluruh tabel portofolio (`users`, `projects`, `site_profile`, `animation_presets`, `section_animations`, `studio_global`, `site_texts`).

### C. Routing & Manajemen Aset

- **[src/routes.rs](file:///c:/Project/Portofolio/src/routes.rs)**: `router_from_spec(...)` (`// proa:route-specs:*`), explicit routes (`// proa:explicit-routes:*`), `FrameworkBuilder` (`base_path`, body limit `8 MiB`, `RobotsTxt`, security headers, CSRF), dan `TraceLayer`.
- **[src/static_assets.rs](file:///c:/Project/Portofolio/src/static_assets.rs)**: Fallback `/static` (`ServeDir::new("public")`) ketika `PublicAssets` belum dipublikasikan, serta endpoint `/assets/images/{file}` dengan allowlist nama file dan embedded default `portrait.png` & `favicon.svg`.

### D. Layout, Pages & Source-Owned Components

- **[src/layouts/root.rs](file:///c:/Project/Portofolio/src/layouts/root.rs)**: `RootDocument<C>` (`// proa:document-root`, `WebRender<L>`) + `PortfolioDocument` (`WebRenderSync<L>`). Memisahkan navbar (`src/components/navbar.rs`), drawer studio, animasi RK4 (`src/components/motion.rs`), dan cityscape footer (`src/components/footer.rs`).
- **[src/components/](file:///c:/Project/Portofolio/src/components/mod.rs)**: Komponen resmi `@proa/badge`, `@proa/button`, `@proa/card` dilacak di [proa.lock.json](file:///c:/Project/Portofolio/proa.lock.json), ditambah navbar, footer, dan mesin fisika RK4.
- **[src/pages/home.rs](file:///c:/Project/Portofolio/src/pages/home.rs)**: Multi-target rendering (`WebRenderSync` + `MdRenderSync` via `proa::axum::negotiate`).

---

## 3. Verifikasi Standar

```powershell
cargo fmt --all -- --check
proa fmt --check
proa config validate
proa lint --deny warnings
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build
```
