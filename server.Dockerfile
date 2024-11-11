FROM scratch

ARG TARGETARCH

COPY server.${TARGETARCH} /app

EXPOSE 4000
VOLUME [ "/data" ]
ENTRYPOINT [ "/app" ]
