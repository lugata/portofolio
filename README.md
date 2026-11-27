# lugata. Portfolio — Rust & Axum (Domain-First Clean Architecture)

Modular Rust portfolio server and softcoded studio CMS built strictly with **Axum 0.8**, **Tokio**, and **Tower** + Rust `std`.

---

## Dependency Boundary (Strict 3-Crate Lock)

- **Server crate (`Cargo.toml`)**: Strictly locked to **3 crates** (`axum`, `tokio`, `tower`) + `std` — zero `serde`, zero external DB drivers, zero separate WASM crates.
- **Motion & Physics**: Runs directly via the built-in zero-dependency **RK4 spring solver** in `src/common/components/motion/rk4_spring.rs`.

---

## Directory Map (Zero `mod.rs`, Private Domain Gates)

```text
Portofolio/
├── Cargo.toml                         # Server lock: axum, tokio, tower
├── AGENTS.md                          # Coding & dependency rules
├── database/migrations/               # PostgreSQL SQL schema & seed scripts
├── storage/public/images/             # Uploaded portrait & project images
├── docs/ARCHITECTURE.md               # Architecture guide
├── tests/api_tests.rs                 # Integration, auth & architecture tests
└── src/
    ├── main.rs                        # Thin server entrypoint
    ├── lib.rs                         # Library exports (app, common, domains)
    ├── app.rs                         # Top-level Axum router assembly
    ├── common.rs                      # Shared helpers (escape_html, escape_json, sanitize_media_url)
    ├── common/
    │   ├── app_state.rs               # Dependency Injection state container
    │   ├── config.rs                  # Std-only .env loader
    │   ├── json.rs                    # Zero-dep JSON field extractor
    │   ├── media_assets.rs            # Allowlisted /assets/images/{file} server
    │   ├── text.rs                    # Default error & label constants
    │   └── components/                # Shared SSR layout, navbar, footer & RK4 motion runtime
    ├── domains.rs                     # Combines /api/* domain routers
    └── domains/                       # Encapsulated domains (private api/domain/infra/views)
        ├── home.rs + home/            # Landing page sections & isometric RK4 bench
        ├── projects.rs + projects/    # 26 portfolio projects CRUD API & /projects catalog
        ├── studio.rs + studio/        # Root auth, motion presets, site copy & media CMS (/manage)
        └── users.rs + users/          # Users JSON API
```

---

## Development Commands

```powershell
# Run server (default http://127.0.0.1:3000)
cargo run

# Run all integration, security & architecture tests
cargo test --all-targets
```

---

## Endpoints

| Method | Path | Response |
| :--- | :--- | :--- |
| `GET` | `/` | Modular Portfolio Homepage |
| `GET` | `/projects` | Full Interactive Project Catalog |
| `GET` | `/manage` | Root-gated Studio CMS (`/api/auth/login`) |
| `GET` | `/api/projects` | JSON list of portfolio projects |
| `GET` | `/api/animations` | Softcoded RK4 presets & section configs |
| `GET` | `/api/texts` | Softcoded UI copy & menu tabs registry |
| `GET` | `/assets/images/{file}` | Allowlisted portrait & project images |
