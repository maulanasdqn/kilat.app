FROM rust:bookworm AS builder

WORKDIR /app
COPY . .
RUN cargo build --release --bin kilat-api --bin kilat-copy-postgres

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/kilat-api /usr/local/bin/
COPY --from=builder /app/target/release/kilat-copy-postgres /usr/local/bin/
COPY --from=builder /app/apps/api/migrations /app/migrations

WORKDIR /app
ENV RUST_LOG=kilat=info
EXPOSE 3002
CMD ["kilat-api"]
