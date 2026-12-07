#!/usr/bin/env bash
# Coloca no ar uma versão nova do ERP na VPS. O GitHub Actions envia a pasta desta versão, com a
# imagem Docker, o compose.yml e este script, e o executa como root: publicar.sh <commit>.
# Só mexe em /srv/erp, no receptor /usr/local/sbin/erp-receber e nos contêineres do projeto "erp";
# o Traefik e os outros serviços não mudam.
set -euo pipefail

versao=${1:?informe o commit publicado}
release=$(cd "$(dirname "$0")" && pwd)
base=/srv/erp
dominio=erp.anagodados.com

cd "$base"

# O receptor atual já entrega a versão com o root como dono; isto garante o mesmo se um receptor
# antigo a tiver extraído com o dono do runner do GitHub.
chown -R root:root "$release"
chmod -R go-w "$release"

# O receptor da chave de publicação se atualiza a cada versão, para nunca exigir acesso manual à VPS.
if ! cmp -s "$release/receber.sh" /usr/local/sbin/erp-receber; then
    install -o root -g root -m 755 "$release/receber.sh" /usr/local/sbin/erp-receber.novo
    mv -f /usr/local/sbin/erp-receber.novo /usr/local/sbin/erp-receber
    echo "Receptor da chave de publicação atualizado."
fi

gunzip -c "$release/imagem.tar.gz" | docker load
install -m 644 "$release/compose.yml" "$base/compose.yml"

if [ ! -f "$base/.env" ]; then
    echo "Primeira publicação: criando $base/.env com senhas novas."

    rede=$(docker network inspect root_default --format '{{range .IPAM.Config}}{{.Subnet}} {{end}}' | awk '{print $1}')
    # O resolvedor de certificados do Traefik é o mesmo que os outros sites da VPS já usam.
    # shellcheck disable=SC2016 # as chaves são de um modelo do docker inspect
    resolvedor=$(docker ps -q | xargs -r docker inspect --format '{{range $k, $v := .Config.Labels}}{{$k}}={{$v}}{{"\n"}}{{end}}' \
        | grep -E '^traefik\.http\.routers\.[^.]+\.tls\.certresolver=' | cut -d= -f2 | sort | uniq -c | sort -rn | awk 'NR==1 {print $2}')

    if [ -z "$rede" ] || [ -z "$resolvedor" ]; then
        echo "Não encontrei a rede root_default ou o resolvedor de certificados do Traefik." >&2
        exit 1
    fi

    senha=$(head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n')
    chave=$(docker run --rm "erp-pequenos-negocios:$versao" erp key:generate --show)

    umask 077
    cat > "$base/.env" <<ENV
APP_NAME="ERP Pequenos Negócios"
APP_URL=https://$dominio
# Guarde uma cópia desta chave fora da VPS: sem ela, as sessões e os dados criptografados se perdem.
APP_KEY=$chave
LOG_LEVEL=info

DB_CONNECTION=postgres
DB_PASSWORD=$senha
DATABASE_URL=postgres://erp:$senha@db/erp

BUSINESS_TIMEZONE=America/Sao_Paulo

# O Traefik repassa as requisições pela rede root_default.
TRUSTED_PROXIES=$rede
TRAEFIK_CERTRESOLVER=$resolvedor

SESSION_DRIVER=database
SESSION_LIFETIME=120
CACHE_STORE=database
QUEUE_CONNECTION=database

# Enquanto a chave do Resend não estiver aqui, os e-mails vão só para o log da fila.
# Para enviá-los de verdade, troque para MAIL_MAILER=resend e preencha RESEND_API_KEY.
MAIL_MAILER=log
RESEND_API_KEY=
MAIL_FROM_ADDRESS=nao-responda@anagodados.com
MAIL_FROM_NAME="ERP Pequenos Negócios"
ENV
fi

# A versão no ar fica no .env, para que os comandos manuais do docker compose usem a mesma imagem.
sed -i '/^ERP_TAG=/d' "$base/.env"
echo "ERP_TAG=$versao" >> "$base/.env"

docker compose up -d --wait db
docker compose run --rm cli
docker compose up -d --wait --remove-orphans app queue scheduler

# Mantém as três imagens e as cinco versões mais recentes, para poder voltar atrás.
docker images erp-pequenos-negocios --format '{{.CreatedAt}}\t{{.Repository}}:{{.Tag}}' | sort -r | cut -f2 \
    | grep -vxF "erp-pequenos-negocios:$versao" | tail -n +3 | xargs -r docker rmi 2>/dev/null || true
[ -d "$base/versoes" ] && find "$base/versoes" -mindepth 1 -maxdepth 1 -type d -printf '%T@ %p\n' | sort -rn | tail -n +6 | cut -d' ' -f2- \
    | xargs -r rm -rf

echo "Versão $versao publicada em https://$dominio"
