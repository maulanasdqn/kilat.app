FROM rust:1.97.0-bookworm AS builder

WORKDIR /app
COPY . .
RUN cargo build --release --bin kilat-worker

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates ffmpeg fonts-inter fonts-noto-core && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/kilat-worker /usr/local/bin/

ENV RUST_LOG=kilat=info
CMD ["kilat-worker"]
