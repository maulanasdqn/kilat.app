FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p parallax-server -p parallax-api

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 parallax
COPY --from=build /src/target/release/parallax-server /usr/local/bin/parallax-server
COPY --from=build /src/target/release/parallax-api /usr/local/bin/parallax-api
USER 10001
