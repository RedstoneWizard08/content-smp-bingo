FROM oven/bun:alpine AS bun
FROM node:alpine AS node
FROM rust:alpine AS builder

ARG GLIBC_VERSION=2.34-r0
ARG GLIBC_VERSION_AARCH64=2.26-r1

RUN apk update && \
    apk add --no-cache curl && \
    arch="$(apk --print-arch)" && \
    case "${arch##*-}" in \
        x86_64) curl -fsSLO "https://github.com/sgerrand/alpine-pkg-glibc/releases/download/${GLIBC_VERSION}/glibc-${GLIBC_VERSION}.apk" && \
            mv "glibc-${GLIBC_VERSION}.apk" glibc.apk && \
            curl -fsSLO "https://github.com/sgerrand/alpine-pkg-glibc/releases/download/${GLIBC_VERSION}/glibc-bin-${GLIBC_VERSION}.apk" && \
            mv "glibc-bin-${GLIBC_VERSION}.apk" glibc-bin.apk && \
            curl -fsSLO "https://github.com/sgerrand/alpine-pkg-glibc/releases/download/${GLIBC_VERSION}/glibc-dev-${GLIBC_VERSION}.apk" && \
            mv "glibc-dev-${GLIBC_VERSION}.apk" glibc-dev.apk ;; \
        aarch64) curl -fsSLO "https://raw.githubusercontent.com/squishyu/alpine-pkg-glibc-aarch64-bin/master/glibc-${GLIBC_VERSION_AARCH64}.apk" && \
            mv "glibc-${GLIBC_VERSION_AARCH64}.apk" glibc.apk && \
            curl -fsSLO "https://raw.githubusercontent.com/squishyu/alpine-pkg-glibc-aarch64-bin/master/glibc-bin-${GLIBC_VERSION_AARCH64}.apk" && \
            mv "glibc-bin-${GLIBC_VERSION_AARCH64}.apk" glibc-bin.apk && \
            curl -fsSLO "https://raw.githubusercontent.com/squishyu/alpine-pkg-glibc-aarch64-bin/master/glibc-dev-${GLIBC_VERSION_AARCH64}.apk" && \
            mv "glibc-dev-${GLIBC_VERSION_AARCH64}.apk" glibc-dev.apk ;; \
        *) echo "error: unsupported architecture '$arch'"; exit 1 ;; \
    esac

RUN apk update && \
    apk add --no-cache gcc musl-dev openssl openssl-dev alpine-sdk wget git openssl-libs-static && \
    apk --no-cache --force-overwrite --allow-untrusted add glibc.apk glibc-bin.apk glibc-dev.apk && \
    rm -f glibc.apk glibc-bin.apk glibc-dev.apk && \
    mkdir -p /usr/src/app

RUN rustup default nightly
COPY --from=bun /usr/local/bin/bun /usr/local/bin/bun
COPY --from=node /usr/local/bin/node /usr/local/bin/node
WORKDIR /usr/src/app
COPY . /usr/src/app/

RUN bun install && \
    bun svelte-kit sync && \
    bun run build && \
    cargo build --release --target=x86_64-unknown-linux-musl

FROM alpine

COPY --from=builder /usr/src/app/target/x86_64-unknown-linux-musl/release/rfts-bingo /app

EXPOSE 4000
VOLUME [ "/data" ]
ENTRYPOINT [ "/app" ]
