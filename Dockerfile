# Stage 1: Build the real Rust `spotuify` binary
FROM rust:1-bookworm AS rust-builder
WORKDIR /app

COPY Cargo.toml Cargo.lock logo.png ./
COPY assets ./assets
COPY locales ./locales
COPY src ./src

RUN cargo build --profile dist --locked

# Stage 2: Build the Astro landing page
FROM oven/bun:1-debian AS web-builder
WORKDIR /app/landing

COPY landing/package.json landing/bun.lock* ./
RUN bun install --frozen-lockfile

COPY landing ./
ENV ASTRO_TELEMETRY_DISABLED=1
RUN bun run build

# Stage 3: Minimal runtime (Bun HTTP + WebSocket PTY server + spotuify binary)
FROM oven/bun:1-slim AS runtime
WORKDIR /app

# Runtime libs needed by Rust binary (libgcc/glibc are already in debian slim)
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=rust-builder /app/target/dist/spotuify /usr/local/bin/spotuify
COPY --from=web-builder /app/landing/dist /app/dist
COPY landing/server.ts /app/server.ts

ENV NODE_ENV=production
ENV HOST=0.0.0.0
ENV PORT=3000
ENV SPOTUIFY_BIN=/usr/local/bin/spotuify
ENV MAX_SESSIONS=24
ENV IDLE_TIMEOUT_MS=300000

EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s \
  CMD bun -e "fetch('http://127.0.0.1:3000/health').then(r => process.exit(r.ok ? 0 : 1)).catch(() => process.exit(1))"

USER bun

CMD ["bun", "run", "/app/server.ts"]
