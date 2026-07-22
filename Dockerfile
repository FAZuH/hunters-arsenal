# Build stage
FROM rust:1.88-slim-trixie AS build
LABEL org.opencontainers.image.source="https://github.com/FAZuH/fazuh-wynn-site"

# Install system dependencies
RUN apt-get update && \
    apt-get install -y pkg-config libssl-dev curl ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# Install Tailwind CSS standalone binary
RUN curl -fsSL --retry 3 --retry-delay 2 \
    https://github.com/tailwindlabs/tailwindcss/releases/latest/download/tailwindcss-linux-x64 \
    -o /usr/local/bin/tailwindcss && \
    chmod +x /usr/local/bin/tailwindcss

# Install Dioxus CLI
RUN rustup target add wasm32-unknown-unknown && \
    curl -fsSL --retry 3 --retry-delay 2 \
    https://github.com/DioxusLabs/dioxus/releases/download/v0.7.9/dx-x86_64-unknown-linux-gnu.tar.gz \
    -o /tmp/dx.tar.gz && \
    tar -xzf /tmp/dx.tar.gz -C /usr/local/bin dx && \
    chmod +x /usr/local/bin/dx && \
    rm /tmp/dx.tar.gz

WORKDIR /app

# Cache build dependencies
COPY Cargo.toml Cargo.lock ./
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    mkdir -p src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release 2>/dev/null || true && \
    rm -rf src

COPY src/ ./src/
COPY assets/ ./assets/
COPY input.css ./

# Build app
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    tailwindcss -i input.css -o assets/tailwind.css && \
    dx build --release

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
