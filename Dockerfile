# Imagem de produção do ERP. Por padrão compila o frontend e o binário aqui dentro. A publicação
# compila antes, no GitHub Actions, com o cache do Cargo, e passa ORIGEM=pronto com o resultado em
# artefatos/, para recompilar só o que mudou.
ARG ORIGEM=compilado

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

# As duas origens têm o mesmo formato: o binário, os arquivos do frontend, os certificados, que servem
# para o envio de e-mails pelo Resend, e os fusos, que servem para o horário do negócio.
FROM scratch AS origem-compilado
COPY --from=binary /usr/local/bin/erp /usr/local/bin/erp
COPY --from=binary /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=binary /usr/share/zoneinfo /usr/share/zoneinfo
COPY --from=assets /app/public /app/public

FROM scratch AS origem-pronto
COPY artefatos/ /

FROM origem-${ORIGEM} AS origem

FROM debian:trixie-slim
RUN useradd --system --home-dir /app --shell /usr/sbin/nologin erp
COPY --from=origem / /
WORKDIR /app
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
