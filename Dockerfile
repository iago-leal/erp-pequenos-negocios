# Imagem de produção do ERP: compila o frontend e o binário e os junta numa imagem enxuta.

FROM node:22-trixie-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build

FROM rust:1-trixie AS binary
WORKDIR /app
COPY . .
RUN cargo build --release --locked && cp target/release/erp-pequenos-negocios /usr/local/bin/erp

FROM debian:trixie-slim
RUN useradd --system --home-dir /app --shell /usr/sbin/nologin erp
# Os certificados servem para o envio de e-mails pelo Resend; os fusos, para o horário do negócio.
COPY --from=binary /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=binary /usr/share/zoneinfo /usr/share/zoneinfo
WORKDIR /app
COPY --from=binary /usr/local/bin/erp /usr/local/bin/erp
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
COPY --chown=erp:erp storage ./storage
USER erp
ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000
EXPOSE 8000
# O Docker espera por SIGTERM o tempo de stop_grace_period do compose.
CMD ["erp"]
