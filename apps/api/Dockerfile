FROM rust:1.97.0-bookworm AS builder

WORKDIR /app
COPY . .
RUN cargo build --release --bin kilat-api

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/kilat-api /usr/local/bin/

WORKDIR /app
ENV RUST_LOG=kilat=info
EXPOSE 3002
CMD ["kilat-api"]
