FROM rust:1-bookworm AS builder

ARG HTTP_PROXY
ARG HTTPS_PROXY
ARG http_proxy
ARG https_proxy
ARG CARGO_HTTP_TIMEOUT=30
ARG CARGO_NET_RETRY=2

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim AS runtime

ARG APP_UID=1000
ARG APP_GID=1000

WORKDIR /app

RUN groupadd --gid "$APP_GID" app \
    && useradd --uid "$APP_UID" --gid "$APP_GID" --home-dir /app --shell /usr/sbin/nologin app \
    && mkdir -p /app/uploads /certs \
    && chown -R app:app /app

COPY --from=builder /app/target/release/file-server /usr/local/bin/file-server

ENV PORT=3001
ENV HTTPS_CERT_PATH=/certs/cert.pem
ENV HTTPS_KEY_PATH=/certs/key.pem

EXPOSE 3001

USER app

CMD ["file-server"]
