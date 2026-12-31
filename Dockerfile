# syntax=docker/dockerfile:1.7

# -----------------------------------------------------------------------------
# Stage 1: Build WebGPU Observatory static bundle (client-observatory/dist)
# -----------------------------------------------------------------------------
FROM node:22-bookworm-slim AS observatory-builder

WORKDIR /build/client-observatory

COPY client-observatory/package*.json ./
RUN if [ -f package-lock.json ]; then \
        npm ci --no-audit --no-fund; \
    else \
        npm install --no-audit --no-fund; \
    fi

COPY client-observatory/ ./
RUN npm run build

# -----------------------------------------------------------------------------
# Stage 2: Build Rust authoritative server binary (civ192-server)
#   client-observatory/dist is placed before cargo build so compile-time
#   static embedding picks up the compiled observatory bundle.
# -----------------------------------------------------------------------------
FROM rust:1.85-bookworm AS server-builder

RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential \
        m4 \
        pkg-config \
        ca-certificates \
        diffutils \
        file \
        patch \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /build

# Make protocol schema and compiled observatory bundle available at build time.
COPY protocol/ ./protocol/
COPY --from=observatory-builder /build/client-observatory/dist ./client-observatory/dist

WORKDIR /build/server
COPY server/Cargo.toml server/Cargo.lock ./
COPY server/crates ./crates

ENV CIV192_STATIC_DIR=/build/client-observatory/dist

RUN cargo build --release -p net-ws --bin civ192-server \
    && strip /build/server/target/release/civ192-server

# -----------------------------------------------------------------------------
# Stage 3: Minimal non-root runtime image
# -----------------------------------------------------------------------------
FROM debian:bookworm-slim AS runtime

LABEL org.opencontainers.image.title="civ192-server" \
      org.opencontainers.image.description="Civilization No. 192 authoritative 512-bit three-body simulation server with embedded WebGPU observatory" \
      org.opencontainers.image.source="https://github.com/Minorli/civ-192" \
      org.opencontainers.image.licenses="MIT"

RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates \
        curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 civ192 \
    && useradd --system --uid 10001 --gid civ192 --home-dir /var/lib/civ192 --shell /usr/sbin/nologin civ192 \
    && mkdir -p /var/lib/civ192 /usr/share/civ192/observatory-dist \
    && chown -R civ192:civ192 /var/lib/civ192 /usr/share/civ192

COPY --from=server-builder /build/server/target/release/civ192-server /usr/local/bin/civ192-server
COPY --from=observatory-builder --chown=civ192:civ192 /build/client-observatory/dist /usr/share/civ192/observatory-dist

ENV CIV192_BIND_ADDR=0.0.0.0:9192 \
    CIV192_DB_PATH=/var/lib/civ192/universe.db \
    CIV192_STATIC_DIR=/usr/share/civ192/observatory-dist \
    CIV192_RUST_LOG=info

USER civ192
WORKDIR /var/lib/civ192

VOLUME ["/var/lib/civ192"]
EXPOSE 9192

STOPSIGNAL SIGTERM

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD ["curl", "-fsS", "http://127.0.0.1:9192/api/status"]

ENTRYPOINT ["civ192-server"]
