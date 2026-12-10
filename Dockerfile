# Stage 1: Build web frontend
FROM oven/bun:1.3.1-slim AS builder
WORKDIR /app
COPY package.json bun.lock ./
COPY packages/db/package.json packages/db/
COPY packages/shared/package.json packages/shared/
COPY packages/server/package.json packages/server/
COPY packages/web/package.json packages/web/
COPY packages/watcher/package.json packages/watcher/
RUN bun install --frozen-lockfile
COPY . .
RUN bun run build

# Stage 2 (optional): kcc-rust, the experimental converter engine.
# The source is not part of this repo. Supply it as a build context, e.g.
#   docker build --build-context kcc-rust-src=../kcc .
# Without it this stage produces nothing and the image simply has no bin/kcc-rust.
FROM scratch AS kcc-rust-src
FROM rust:1-slim-bookworm AS kcc-rust-build
RUN apt-get update && apt-get install -y --no-install-recommends g++ make \
    && rm -rf /var/lib/apt/lists/*
RUN --mount=type=bind,from=kcc-rust-src,target=/src \
    mkdir -p /out && if [ -f /src/Cargo.toml ]; then \
      cd /src && CARGO_TARGET_DIR=/build cargo build --release --locked -p kcc-cli \
      && cp /build/release/kcc /out/kcc-rust; \
    fi

# Stage 3: Runtime
FROM oven/bun:1.3.1-slim
WORKDIR /app
COPY package.json bun.lock ./
COPY packages/db/package.json packages/db/
COPY packages/shared/package.json packages/shared/
COPY packages/server/package.json packages/server/
COPY packages/web/package.json packages/web/
COPY packages/watcher/package.json packages/watcher/
RUN bun install --frozen-lockfile --production --ignore-scripts
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    unrar-free \
    libstdc++6 \
    && install -m 0755 -d /etc/apt/keyrings \
    && curl -fsSL https://download.docker.com/linux/debian/gpg -o /etc/apt/keyrings/docker.asc \
    && echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/debian $(. /etc/os-release && echo "$VERSION_CODENAME") stable" > /etc/apt/sources.list.d/docker.list \
    && apt-get update && apt-get install -y --no-install-recommends docker-ce-cli \
    && rm -rf /var/lib/apt/lists/*
COPY packages/db/src packages/db/src
COPY packages/server/src packages/server/src
COPY packages/shared/src packages/shared/src
COPY packages/watcher/src packages/watcher/src
COPY --from=builder /app/packages/web/dist packages/web/dist
# kcc-rust binary (empty unless built with the kcc-rust-src context); default setting: bin/kcc-rust
COPY --from=kcc-rust-build /out/ /app/bin/
EXPOSE 3000
ENV NODE_ENV=production
ENV INKPIPE_DATA_DIR=/data
CMD sh -c "bun run packages/watcher/src/index.ts & bun run packages/server/src/main.ts"
