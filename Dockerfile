FROM node:24-bookworm-slim AS frontend
WORKDIR /build
COPY package.json package-lock.json ./
RUN npm ci --include=dev
COPY tsconfig.json vite.config.ts ./
COPY resources ./resources
RUN npm run build

FROM rust:1.99-bookworm AS backend
WORKDIR /build
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
RUN cargo build --locked --release --bin taskboard \
    && install -s target/release/taskboard /usr/local/bin/taskboard

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates tini \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 taskboard \
    && useradd --uid 10001 --gid taskboard --no-create-home taskboard \
    && install -d -o taskboard -g taskboard /app/storage/app /app/storage/logs

WORKDIR /app
COPY --from=backend /usr/local/bin/taskboard ./taskboard
COPY --from=frontend /build/public/build ./public/build
COPY --from=frontend /build/resources/views ./resources/views
COPY public/favicon.ico ./public/favicon.ico
COPY --chmod=0755 docker/entrypoint.sh /usr/local/bin/taskboard-start

ENV APP_NAME=Taskboard \
    APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SESSION_DRIVER=database \
    CACHE_STORE=database \
    INERTIA_SSR=false \
    PORT=10000
EXPOSE 10000
USER taskboard
ENTRYPOINT ["/usr/bin/tini", "--", "/usr/local/bin/taskboard-start"]
