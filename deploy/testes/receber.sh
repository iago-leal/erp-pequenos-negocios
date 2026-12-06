#!/usr/bin/env bash
# Testa o deploy/receber.sh como a VPS o usa: como root, com o comando em SSH_ORIGINAL_COMMAND e a
# versão pela entrada padrão. Usa /srv/erp/versoes de verdade, então rode só numa máquina descartável:
# sudo bash deploy/testes/receber.sh
set -euo pipefail

if [ "$(id -u)" -ne 0 ]; then
    echo "Rode como root: sudo bash $0" >&2
    exit 1
fi

receber=$(cd "$(dirname "$0")/.." && pwd)/receber.sh
sha=0123456789abcdef0123456789abcdef01234567
pasta=/srv/erp/versoes/$sha
temp=$(mktemp -d)
marca=$temp/marca
trap 'rm -rf "$temp" "$pasta"' EXIT
falhas=0

ok() { echo "ok - $1"; }
falha() { echo "FALHOU - $1" >&2; falhas=$((falhas + 1)); }

recusa() {
    local nome=$1 saida
    shift
    if saida=$(env "$@" bash "$receber" </dev/null 2>&1); then
        falha "$nome: deveria ter saído com erro"
    elif [ "$saida" != "Comando recusado." ]; then
        falha "$nome: saída inesperada: $saida"
    else
        ok "$nome"
    fi
}

recusa "sem comando" -u SSH_ORIGINAL_COMMAND
recusa "comando vazio" SSH_ORIGINAL_COMMAND=
recusa "ls /" "SSH_ORIGINAL_COMMAND=ls /"
recusa "SHA curto" "SSH_ORIGINAL_COMMAND=publicar abc123"
recusa "SHA com maiúsculas" "SSH_ORIGINAL_COMMAND=publicar ${sha^^}"
recusa "outro comando terminado num SHA" "SSH_ORIGINAL_COMMAND=rm -rf /tmp/x; echo $sha"
recusa "SHA seguido de mais texto" "SSH_ORIGINAL_COMMAND=publicar $sha; ls"
recusa "formato antigo do fluxo" "SSH_ORIGINAL_COMMAND=set -e; d=/srv/erp/versoes/$sha; bash \$d/publicar.sh $sha"

# Uma versão como o runner do GitHub a envia: arquivos do uid 1001, um deles gravável por todos.
mkdir "$temp/versao"
# shellcheck disable=SC2016 # o $1 é do publicar.sh falso, não deste script
printf '#!/usr/bin/env bash\necho "$1" > %q\n' "$marca" > "$temp/versao/publicar.sh"
echo conteudo > "$temp/versao/compose.yml"
chmod 777 "$temp/versao/publicar.sh"
tar -cf "$temp/versao.tar" --owner=1001 --group=1001 -C "$temp/versao" .

if SSH_ORIGINAL_COMMAND="publicar $sha" bash "$receber" <"$temp/versao.tar"; then
    ok "SHA válido com tar: publicar.sh executado"
else
    falha "SHA válido com tar: saiu com erro"
fi

confere() {
    if [ "$2" ]; then ok "$1"; else falha "$1"; fi
}

confere "publicar.sh recebeu o commit" "$([ "$(cat "$marca" 2>/dev/null)" = "$sha" ] && echo sim)"
confere "arquivos extraídos são do root" "$([ -z "$(find "$pasta" -not -user root -o -not -group root)" ] && echo sim)"
confere "nada gravável pelo grupo ou por outros" "$([ -z "$(find "$pasta" -perm /022)" ] && echo sim)"

if [ "$falhas" -gt 0 ]; then
    echo "$falhas teste(s) falharam." >&2
    exit 1
fi
echo "Todos os testes passaram."
