#!/usr/bin/env bash
# Atualiza a aplicação na VPS: baixa o código novo, compila, migra o banco e reinicia.
# Rode como o usuário erp, dentro de /srv/erp: ./deploy/deploy.sh
set -euo pipefail

cd "$(dirname "$0")/.."

git pull --ff-only

npm ci
npm run build

cargo build --release --locked

./target/release/erp-pequenos-negocios migrate --force

sudo systemctl restart erp
sudo systemctl restart erp-queue

echo "Aplicação atualizada."
