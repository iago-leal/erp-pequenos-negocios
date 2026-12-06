#!/usr/bin/env bash
# Comando forçado da chave de publicação na VPS, instalado como /usr/local/sbin/erp-receber e ligado à
# chave no authorized_keys com command="/usr/local/sbin/erp-receber",restrict. Só aceita o comando
# exato que o fluxo Publicação envia, "publicar <commit>", lê a pasta da versão pela entrada padrão e
# roda o publicar.sh dela. Esta cópia não se atualiza sozinha: veja docs/implantacao-vps.md.
set -euo pipefail
umask 022

comando=${SSH_ORIGINAL_COMMAND:-}

if [[ ! $comando =~ ^publicar\ ([0-9a-f]{40})$ ]]; then
    echo "Comando recusado." >&2
    exit 1
fi

versao=${BASH_REMATCH[1]}
pasta=/srv/erp/versoes/$versao

mkdir -p "$pasta"
# O tar vem do runner do GitHub, cujo uid existe na VPS como outro usuário. Tudo o que o root executa
# precisa ser do root e não pode ser gravável por mais ninguém.
tar --no-same-owner --no-same-permissions -xf - -C "$pasta"
chown -R root:root "$pasta"
chmod -R go-w "$pasta"

exec bash "$pasta/publicar.sh" "$versao"
