FROM rust:1-slim-bookworm AS builder

WORKDIR /app
ENV CARGO_INCREMENTAL=0

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY database ./database
COPY ["Dauw Bastha Fiastat Lugata.png", "./"]

RUN cargo build --release --locked --bin portfolio-api \
    && strip /app/target/release/portfolio-api

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 app

WORKDIR /app

COPY --from=builder /app/target/release/portfolio-api /app/portfolio-api
COPY public /app/public
COPY storage /app/storage

RUN mkdir -p /app/storage/public/images /app/storage/private/images /app/storage/private/certs \
    && chown -R app:app /app

USER app

ENV PROA_HOST=0.0.0.0 \
    PORT=10000 \
    APP_ENV=production \
    RUST_LOG=portfolio_api=info,tower_http=info

EXPOSE 10000

CMD ["/app/portfolio-api"]
