FROM node:22-bookworm-slim AS styles
WORKDIR /app/apps/ui
COPY apps/ui/package.json apps/ui/package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY apps/ui/tailwind.css ./
COPY apps/ui/src ./src
RUN npm run css:build

FROM rust:1.97.0-bookworm AS builder
RUN rustup target add wasm32-unknown-unknown \
    && curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash \
    && cargo binstall -y --locked dioxus-cli@0.7.9
WORKDIR /app
COPY . .
COPY --from=styles /app/apps/ui/assets/tailwind.css apps/ui/assets/tailwind.css
RUN cd apps/ui && dx bundle --platform web --release --out-dir /out \
    --wasm-split --features split --rustc-args=-Clink-arg=-O0
RUN apt-get update && apt-get install -y --no-install-recommends brotli \
    && find /out -type f \( -name '*.wasm' -o -name '*.js' -o -name '*.css' \) -exec brotli --quality=11 --lgwin=24 {} +

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /out/ ./
ENV IP=0.0.0.0 PORT=8080
EXPOSE 8080
CMD ["./server"]
