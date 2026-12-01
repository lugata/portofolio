# lugata. Portfolio — Official Proa 0.4.1 Scaffold + Zero-Dep PostgreSQL

Modular Rust SSR portfolio & root-gated softcode CMS mirroring the **`hello-proa`** architecture (`proa 0.4.1` on `axum 0.8.9` + `tokio`), **strictly locked to `hello-proa`'s dependency set** with zero extra crates added, backed by a **pure safe Rust (`std`-only) PostgreSQL Wire Protocol v3.0** persistence layer.

---

## Stack & Dependency Lock Policy

- **Locked `Cargo.toml` (`hello-proa` exact parity)**:
  - Runtime: `proa` (`axum`, `rt-tokio`), `anyhow`, `axum`, `dotenvy`, `serde`, `thiserror`, `tokio`, `tower-http`, `tracing`, `tracing-subscriber`.
  - Dev-only: `http-body-util`, `tower`.
  - **Zero extra database or crypto crates** (no `sqlx`, `tokio-postgres`, `postgres`, `deadpool`, `sha2`, `md5`, `base64`, `serde_json`).
- **PostgreSQL Persistence (`src/db/`, `#![forbid(unsafe_code)]`)**: Pure `std::net::TcpStream` Wire Protocol v3.0 client supporting `Cleartext`, `MD5`, and `SCRAM-SHA-256` auth, idempotent SQL migrations (`0001..0006`), parameterized Extended Queries (`$1..$N`), and graceful `memory-fallback` when PostgreSQL is offline.
- **Multi-Target Rendering**: `RootDocument` (`WebRender`) + `HomePage` (`WebRenderSync` & `MdRenderSync` via `proa::axum::negotiate` with `Vary: Accept` and `Link: </index.md>`).
- **Root-Gated Softcode Studio (`/manage`)**: Live RK4 physics oscilloscope & presets, customizable texts & menu tabs (`/api/texts`), 26 portfolio projects CRUD (`/api/projects`), and portrait/cover uploads up to `8 MiB` (`/api/images/upload/{target}`).

---

## Directory Map

```text
Portofolio/
├── Cargo.toml                         # Exact locked dependency set from hello-proa
├── AGENTS.md                          # Proa + zero-extra-dep PostgreSQL rules
├── proa.config.rs                     # Proa CLI configuration
├── proa.lock.json                     # Source-owned component lock (@proa/badge, button, card)
├── .github/workflows/ci.yml           # fmt, lint, clippy, test & build CI pipeline
├── styles/                            # Tailwind CSS v4 input.css + starter.css
├── public/                            # favicon.svg & base styles.css (/static fallback)
├── database/migrations/               # 0001..0006 SQL schemas & seeds
├── tests/
│   ├── api_tests.rs                   # Dependency lock, layout, portfolio, auth & CMS tests
│   ├── postgres_wire_tests.rs         # RFC crypto vectors, MD5/SCRAM-SHA-256 & Extended Query tests
│   └── representations.rs             # BasePath, asset URLs & HTML/Markdown content negotiation
└── src/
    ├── main.rs / lib.rs / app.rs      # Tokio + proa::axum::serve + AppState
    ├── config.rs / error.rs           # dotenvy config & thiserror IntoResponse
    ├── routes.rs / static_assets.rs   # router_from_spec + FrameworkBuilder + asset serving
    ├── db/                            # Zero-dep PG v3.0 wire client, crypto, migrations & repo
    ├── layouts/root.rs                # // proa:document-root HTML shell
    ├── components/                    # badge, button, card, navbar, footer & RK4 motion runtime
    ├── models/                        # Project, User, Studio, SiteCopy & JSON extractors
    ├── pages/                         # home (+ sections), projects & manage (+ studio panels)
    └── endpoints/                     # health, auth, projects, users, animations, texts & media
```

---

## Development & Verification Commands

```powershell
# Run server (default http://127.0.0.1:3000)
cargo run

# Full verification (same checks as CI)
cargo fmt --all -- --check
proa fmt --check
proa config validate
proa lint --deny warnings
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build
```

---

## Endpoints

| Method | Path | Response |
| :--- | :--- | :--- |
| `GET` | `/` | Portfolio Homepage (`HTML` or `Markdown` via `Accept`) |
| `GET` | `/index.md`, `/portfolio.md` | Multi-target Markdown portfolio overview |
| `GET` | `/projects` | Interactive Project Catalog (Proa SSR) |
| `GET` | `/manage` | Root-gated Studio CMS (`/api/auth/login`) |
| `GET` | `/healthz`, `/readyz` | JSON health & storage mode (`postgresql` or `memory-fallback`) |
| `GET` | `/robots.txt` | Crawl policy rendered via Proa `RobotsTxt` |
| `GET/POST/PUT/DELETE` | `/api/projects*` | Projects catalog JSON API & CRUD |
| `GET/POST` | `/api/animations*`, `/api/texts*`, `/api/profile` | Softcoded RK4 presets, UI copy & profile config |
| `POST` | `/api/images/upload/{target}` | Magic-byte validated image upload (`<= 8 MiB`) |
| `GET` | `/assets/images/{file}` | Allowlisted portrait & project cover assets |
