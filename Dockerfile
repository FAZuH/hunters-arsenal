# Build stage
FROM rust:1.88-slim-trixie AS build
LABEL org.opencontainers.image.source="https://github.com/FAZuH/hunters-arsenal"

# Install system dependencies
RUN apt-get update && \
    apt-get install -y pkg-config libssl-dev curl ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# Install Tailwind CSS standalone binary
RUN curl -fsSL --retry 3 --retry-delay 2 \
    https://github.com/tailwindlabs/tailwindcss/releases/download/v4.3.3/tailwindcss-linux-x64 \
    -o /usr/local/bin/tailwindcss && \
    chmod +x /usr/local/bin/tailwindcss

# Install Dioxus CLI
RUN rustup target add wasm32-unknown-unknown && \
    curl -fsSL --retry 3 --retry-delay 2 \
    https://github.com/DioxusLabs/dioxus/releases/download/v0.7.10/dx-x86_64-unknown-linux-gnu.tar.gz \
    -o /tmp/dx.tar.gz && \
    tar -xzf /tmp/dx.tar.gz -C /usr/local/bin dx && \
    chmod +x /usr/local/bin/dx && \
    rm /tmp/dx.tar.gz

WORKDIR /app

# Cache build dependencies with a throwaway dx build. A plain `cargo build`
# would produce artifacts dx can't reuse (dx bakes RUSTC_WORKSPACE_WRAPPER and
# target/profile flags into fingerprints), so we mirror the real build exactly.
COPY Cargo.toml ./
COPY assets/ ./assets/
COPY input.css ./
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    mkdir -p src && \
    printf '%s\n' \
      'use dioxus::prelude::*;' \
      '' \
      'fn App() -> Element {' \
      '    rsx! { div { "dummy" } }' \
      '}' \
      '' \
      'fn main() {' \
      '    dioxus::launch(App);' \
      '}' \
      > src/main.rs && \
    tailwindcss -i input.css -o assets/tailwind.css && \
    dx build --release --debug-symbols=false 2>/dev/null || true && \
    rm -rf src target/dx \
        target/x86_64-unknown-linux-gnu/server-release/.fingerprint/hunters-arsenal-* \
        target/x86_64-unknown-linux-gnu/server-release/hunters-arsenal* \
        target/wasm32-unknown-unknown/wasm-release/.fingerprint/hunters-arsenal-* \
        target/wasm32-unknown-unknown/wasm-release/hunters-arsenal*

COPY src/ ./src/

# Build app
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    tailwindcss -i input.css -o assets/tailwind.css && \
    dx build --release --debug-symbols=false

# Runtime stage
FROM debian:trixie-slim
RUN apt-get update && apt-get install -y libssl3 ca-certificates adduser && rm -rf /var/lib/apt/lists/*
RUN adduser --system --group --home /app --shell /sbin/nologin app

COPY --from=build /app/target/dx/hunters-arsenal/release/web/public /app/public
COPY --from=build /app/target/dx/hunters-arsenal/release/web/server /app/server

RUN chown -R app:app /app

# Dioxus binds to localhost inside the container by default;
# override via the IP env var to expose it on the container's network.
ENV IP=0.0.0.0
ENV PORT=8080

USER app
WORKDIR /app
CMD ["./server"]
