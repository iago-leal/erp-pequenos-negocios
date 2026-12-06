#!/usr/bin/env bash
# Junta em artefatos/ o que a imagem precisa quando é montada com ORIGEM=pronto: o binário de
# target/release, os arquivos do frontend de public/, os certificados e os fusos desta máquina.
# Rode depois de npm run build e cargo build --release, da raiz do projeto.
set -euo pipefail

cd "$(dirname "$0")/.."
rm -rf artefatos
mkdir -p artefatos/usr/local/bin artefatos/app artefatos/etc/ssl/certs artefatos/usr/share
cp target/release/erp-pequenos-negocios artefatos/usr/local/bin/erp
cp -a public artefatos/app/public
cp -L /etc/ssl/certs/ca-certificates.crt artefatos/etc/ssl/certs/ca-certificates.crt
cp -a /usr/share/zoneinfo artefatos/usr/share/zoneinfo
