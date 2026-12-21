FROM rust:bookworm AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock* ./
COPY apps/api/Cargo.toml apps/api/Cargo.toml
COPY apps/worker/Cargo.toml apps/worker/Cargo.toml

RUN mkdir -p apps/api/src apps/worker/src \
    && echo "fn main() {}" > apps/api/src/main.rs \
    && echo "pub fn lib() {}" > apps/api/src/lib.rs \
    && echo "fn main() {}" > apps/worker/src/main.rs \
    && cargo build --release --workspace 2>/dev/null || true

COPY . .
RUN touch apps/api/src/main.rs apps/api/src/lib.rs apps/worker/src/main.rs \
    && cargo build --release --bin kilat-api

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/kilat-api /usr/local/bin/
COPY --from=builder /app/apps/api/migrations /app/migrations

WORKDIR /app
ENV RUST_LOG=kilat=info
EXPOSE 3002
CMD ["kilat-api"]
