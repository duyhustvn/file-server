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

WORKDIR /app

COPY --from=builder /app/target/release/file-server /usr/local/bin/file-server

ENV PORT=3001
ENV HTTPS_CERT_PATH=/certs/cert.pem
ENV HTTPS_KEY_PATH=/certs/key.pem

EXPOSE 3001

CMD ["file-server"]
