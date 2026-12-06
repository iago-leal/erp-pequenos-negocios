# Implantação na VPS

O ERP roda na VPS em contêineres Docker, no mesmo padrão dos outros sistemas dela. A aplicação, a fila, que envia os e-mails, e um PostgreSQL só do ERP formam o projeto `erp` do Docker Compose, em `/srv/erp`. O Traefik que já atende a VPS encontra a aplicação pelas labels, na rede `root_default`, emite o certificado HTTPS e repassa as requisições. Nada mais na VPS é alterado: nem o Traefik, nem os outros contêineres, nem os serviços do sistema.

## Como uma versão chega à VPS

Cada push na `main` que passa no CI dispara o fluxo [Publicação](../.github/workflows/publicar.yml). Ele também pode ser disparado à mão, na aba Actions do GitHub. O job usa o ambiente `production`, que guarda os segredos `VPS_HOST`, `VPS_USER` e `VPS_SSH_KEY`, só aceita a `main` e espera a aprovação do dono antes de cada publicação. Depois de aprovado, ele:

1. compila a imagem Docker a partir do [Dockerfile](../Dockerfile), já que a VPS não tem o Rust instalado;
2. confere a impressão digital da chave da VPS antes de se conectar;
3. envia a imagem, o [compose.yml](../deploy/compose.yml) e o [publicar.sh](../deploy/publicar.sh) para `/srv/erp/versoes/<commit>` e roda o script.

O `publicar.sh` carrega a imagem, aplica as migrações e troca os contêineres da aplicação e da fila, esperando que a aplicação responda em `/up`. Ele guarda as três imagens e as cinco versões mais recentes, para permitir voltar atrás.

## Primeira publicação

Antes da primeira publicação, o registro `A` de `erp` no Cloudflare precisa apontar para o IP da VPS, com o proxy desligado (nuvem cinza), para que o Traefik emita o certificado. Para confirmar, rode `dig +short erp.anagodados.com`: a resposta deve ser o IP da VPS.

Na primeira vez, o `publicar.sh` cria o `/srv/erp/.env`, legível só pelo root, com uma senha nova para o banco e uma `APP_KEY` nova. Ele descobre sozinho a faixa de endereços da rede `root_default`, que vai para `TRUSTED_PROXIES`, e o resolvedor de certificados que os outros sites do Traefik já usam. As publicações seguintes nunca reescrevem esse arquivo.

Guarde uma cópia da `APP_KEY` fora da VPS: sem ela, as sessões e os dados criptografados se perdem.

## Envio de e-mails

O `.env` começa com `MAIL_MAILER=log`, e os e-mails, como o link de recuperação de senha, só aparecem no log da fila. Para enviá-los de verdade, crie uma chave no [Resend](https://resend.com) com o domínio verificado, troque para `MAIL_MAILER=resend`, preencha `RESEND_API_KEY` e recrie os contêineres:

```bash
cd /srv/erp && docker compose up -d
```

## Comandos do dia a dia

Todos os comandos abaixo rodam como root, dentro de `/srv/erp`. A versão no ar fica em `ERP_TAG`, no `.env`, e por isso o Compose sempre usa a mesma imagem.

Situação dos contêineres:

```bash
docker compose ps
```

Logs da aplicação e da fila:

```bash
docker compose logs -f app queue
```

## Pagamentos recebidos por fora

Enquanto o pagamento on-line não existe, registre cada pagamento recebido informando o número da empresa e quantos meses o pagamento cobre. O acesso é estendido a partir do vencimento atual ou de hoje, se já tiver vencido, e o modo somente consulta é liberado na mesma hora:

```bash
docker compose run --rm cli erp subscription:pay 12 --months=1
```

Para quem pagou o plano anual, troque `--months=1` por `--annual`, que estende o acesso por 12 meses. O número da empresa aparece nesta consulta:

```bash
docker compose exec db psql -U erp -c 'SELECT id, name, trial_ends_on, paid_until FROM companies ORDER BY name'
```

A cobrança usa as variáveis `BILLING_PRICE`, `BILLING_ANNUAL_PRICE`, `BILLING_TRIAL_DAYS` e `BILLING_GRACE_DAYS`. Elas têm valor padrão, de R$ 59,90 por mês e R$ 599,00 por ano, e só precisam ir para o `.env` se algum valor mudar.

## Voltar para uma versão anterior

Troque `ERP_TAG` no `.env` pelo commit de uma das imagens guardadas, listadas por `docker images erp-pequenos-negocios`, e recrie os contêineres com `docker compose up -d`. As migrações só avançam: uma versão anterior continua funcionando enquanto nenhuma migração nova tiver removido algo de que ela dependa.

## Backups

O banco fica no volume `erp_db`. Um backup diário pode ser agendado no cron do root, com a linha abaixo, que gera um arquivo por dia às 3h e apaga os arquivos com mais de 14 dias:

```
0 3 * * * mkdir -p /srv/erp/backups && cd /srv/erp && docker compose exec -T db pg_dump -U erp -Fc erp > /srv/erp/backups/erp-$(date +\%F).dump && find /srv/erp/backups -name '*.dump' -mtime +14 -delete
```

Copie os backups para fora da VPS com regularidade, já que um backup guardado na mesma máquina se perde junto com ela.

## Restringir a chave de publicação

A chave usada pelo GitHub Actions pode ficar limitada ao recebimento de versões. Cada versão enviada traz o [receber.sh](../deploy/receber.sh). Depois da primeira publicação, instale-o na VPS, trocando `<commit>` pelo de uma versão em `/srv/erp/versoes`:

```bash
install -m 755 /srv/erp/versoes/<commit>/receber.sh /usr/local/sbin/erp-receber
```

Em seguida, no `/root/.ssh/authorized_keys`, ponha `command="/usr/local/sbin/erp-receber",restrict` no início da linha da chave `github-actions-erp`. Com isso, a chave só consegue entregar uma versão nova, identificada pelo commit, e não abre mais um terminal na VPS. Ela continua podendo rodar o `publicar.sh` que vem na versão, como root, e por isso a aprovação de cada publicação no ambiente `production` segue indispensável.

## Migração futura para o Laravel Cloud

1. Gere um backup com `pg_dump -Fc` e restaure-o no PostgreSQL do Laravel Cloud com `pg_restore`.
2. No Laravel Cloud, defina as mesmas variáveis do `.env`, exceto `TRUSTED_PROXIES`, `TRAEFIK_CERTRESOLVER`, `DB_PASSWORD` e `ERP_TAG`, que a plataforma dispensa, e ative um worker de fila para os e-mails.
3. Mantenha o mesmo `APP_KEY`, para que as sessões e os dados criptografados continuem válidos.
4. Aponte o domínio para o Laravel Cloud e desligue os contêineres na VPS com `docker compose down`.
