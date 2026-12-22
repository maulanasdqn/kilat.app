FROM rust:1.85 AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY apps/ apps/
COPY packages/ packages/

RUN cargo build --release --package kilat-api --package kilat-worker

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libpq5 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/kilat-api /usr/local/bin/
COPY --from=builder /app/target/release/kilat-worker /usr/local/bin/

EXPOSE 3002

CMD ["kilat-api"]
