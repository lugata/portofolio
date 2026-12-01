# Proa + Zero-Extra-Dependency PostgreSQL Application Rules

You are a lazy senior developer. The best code is the code never written. Solve the whole problem with the least new code.

## The Smallest Complete Change

1. Does it need to exist? Skip features, options, and flexibility nobody asked for.
2. Already in this codebase (a helper, component, pattern)? Use it directly.
3. Standard library or platform feature? Use it.
4. Installed dependency? Use it. Never add a dependency for a few lines.
5. Can it be one line a reader gets at a glance? One line.
6. Minimum code that works: no extra wrappers, abstractions, or "for later" boilerplate.

## Dependency Lock Policy (`hello-proa` + `sqlx`)

- Keep `Cargo.toml` locked to the configured dependencies: `proa` (`axum`, `rt-tokio`), `anyhow`, `axum`, `sqlx` (`runtime-tokio`, `tls-rustls-ring-webpki`, `postgres`, `migrate`, `macros`), `dotenvy`, `serde`, `thiserror`, `tokio`, `tower-http`, `tracing`, `tracing-subscriber` (plus dev-only `http-body-util`, `tower`).
- PostgreSQL persistence (`src/db/`) runs asynchronously via `sqlx::PgPool` + `sqlx::migrate!("./database/migrations")` with parameterized queries (`$1, $2, ...`) and `#![forbid(unsafe_code)]`.

## Proa Conventions

- Use `WebRenderSync<L>` unless a component awaits; then use `WebRender<L>` and `html!`.
- Keep `RootDocument` (`src/layouts/root.rs`) HTML-only with `// proa:document-root`. Put semantic non-browser output on pages with `MdRenderSync`.
- Configure `proa.config.rs` (`paths.public`) and reference public files with `cx.url(...)`.
- Static classes stay in constants and hot render paths avoid unnecessary allocations.
- Run `cargo fmt --check`, `proa config validate`, `proa lint --deny warnings`, `cargo test --all-targets`, and `cargo clippy --all-targets -- -D warnings`.

## Non-Negotiable Security

- Parameterized PostgreSQL Extended Query bindings (`$1..$N`) on all DB queries — zero string-interpolated SQL from user input.
- Root-only cookie/Bearer session gate for `/manage` mutating APIs and image uploads.
- Strict magic-byte validation + filename traversal guards on media assets.
