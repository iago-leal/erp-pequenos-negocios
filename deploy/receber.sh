#!/usr/bin/env bash
# Comando forçado da chave de publicação na VPS. Instalado como /usr/local/sbin/erp-receber e ligado à
# chave no authorized_keys com command="/usr/local/sbin/erp-receber",restrict, ele só aceita uma versão
# nova vinda do GitHub Actions: lê a pasta da versão pela entrada padrão e roda o publicar.sh dela.
set -euo pipefail

versao=${SSH_ORIGINAL_COMMAND##* }

if [[ ! $versao =~ ^[0-9a-f]{40}$ ]]; then
    echo "Comando recusado." >&2
    exit 1
fi

pasta=/srv/erp/versoes/$versao
mkdir -p "$pasta"
tar -xf - -C "$pasta"
exec bash "$pasta/publicar.sh" "$versao"
