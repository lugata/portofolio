# Cetak Biru Arsitektur & Peta Domain (`lugata.` Portfolio)

Panduan ringkas struktur **Domain-First Clean Architecture** di atas **Rust + Axum 0.8 + Tokio + Tower** (single-crate modular monolith, tanpa `mod.rs`).

---

## 1. Aturan Dependensi & Enkapsulasi

- **Root server (`Cargo.toml`)**: Terkunci ketat hanya **3 crate** (`axum`, `tokio`, `tower`) + `std`.
- **Zero `mod.rs`**: Semua modul memakai file `<nama>.rs` + folder `<nama>/`.
- **Private Domain Gate**: Di tiap `src/domains/<feature>.rs`, layer internal (`mod api; mod domain; mod infra; mod views;`) bersifat **private** — domain lain hanya boleh mengakses kontrak yang di-`pub use` di gerbang domain.

---

## 2. Peta Direktori `src/`

```text
src/
├── main.rs                      # Bootstrap server & TcpListener
├── lib.rs                       # Ekspor app, common, domains + AppState & build_router
├── app.rs                       # Merakit router SSR (/ , /projects , /manage), /assets/images, /api
├── common.rs                    # Helper XSS/JSON & deklarasi common/
├── common/
│   ├── app_state.rs             # Container DI AppState
│   ├── config.rs                # Parser .env murni std
│   ├── json.rs                  # Parser JSON ringan tanpa serde
│   ├── media_assets.rs          # Endpoint /assets/images/{file} (allowlist ketat)
│   ├── text.rs                  # Konstanta teks & pesan error
│   └── components/              # Layout shell, navbar, footer & motion/
│       └── motion/              # CSS tokens, rk4_spring.rs, bench_runtime.rs, scroll_engine.rs, ui_controls.rs, studio_runtime.rs
├── domains.rs                   # Agregator api_router() untuk /api/*
└── domains/
    ├── home.rs + home/          # api.rs + views/ (hero, spring_bench, projects_section, stack, timeline, contact)
    ├── projects.rs + projects/  # api/{routes,handlers}, domain.rs, infra.rs, views.rs
    ├── studio.rs + studio/      # api/{routes,handlers/*}, domain/{copy,motion,profile}, infra/{auth,store}, views/*
    └── users.rs + users/        # api.rs, domain.rs, infra.rs
```

---

## 3. Verifikasi

```powershell
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build
```
