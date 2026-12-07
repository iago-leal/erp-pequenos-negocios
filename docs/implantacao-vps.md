# Implantação na VPS

O ERP roda na VPS em contêineres Docker, no mesmo padrão dos outros sistemas dela. A aplicação, a fila, que envia os e-mails, e um PostgreSQL só do ERP formam o projeto `erp` do Docker Compose, em `/srv/erp`. O Traefik que já atende a VPS encontra a aplicação pelas labels, na rede `root_default`, emite o certificado HTTPS e repassa as requisições. As labels também ligam o HSTS, que obriga o navegador a usar sempre HTTPS em erp.anagodados.com por um ano, só no roteador do ERP. Nada mais na VPS é alterado: nem o Traefik, nem os outros contêineres, nem os serviços do sistema.

## Como uma versão chega à VPS

Cada push na `main` que passa no CI dispara o fluxo [Publicação](../.github/workflows/publicar.yml). Ele também pode ser disparado à mão, na aba Actions do GitHub. O job usa o ambiente `production`, que guarda os segredos `VPS_HOST`, `VPS_USER` e `VPS_SSH_KEY`, só aceita a `main` e espera a aprovação do dono antes de cada publicação. Depois de aprovado, ele:

1. compila o frontend e o binário no próprio GitHub, já que a VPS não tem o Rust instalado, e monta a imagem Docker a partir do [Dockerfile](../Dockerfile) com o resultado. O cache do Cargo guarda as dependências já compiladas entre publicações, e por isso só o código que mudou é recompilado;
2. confere a impressão digital da chave da VPS antes de se conectar;
3. envia a imagem, o [compose.yml](../deploy/compose.yml) e o [publicar.sh](../deploy/publicar.sh) pela única conexão SSH que a chave permite, com o comando `publicar <commit>`; na VPS, o receptor descrito em «Chave de publicação e receptor» os extrai em `/srv/erp/versoes/<commit>` e roda o script.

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

## Pagamento on-line pela Appmax

O responsável pela empresa paga a assinatura na página Assinatura, por Pix, boleto ou cartão de crédito. No cartão, ele pode ligar a renovação automática: o ERP guarda só o código que a Appmax devolve para o cartão e os 4 últimos dígitos, nunca o número.

O pagamento fica desligado enquanto o `.env` não tiver `APPMAX_CLIENT_ID` e `APPMAX_CLIENT_SECRET`. Para ligar:

1. Escreva as credenciais da loja no `.env` da VPS, editando o arquivo direto no servidor. Elas não passam pelo GitHub nem pela conversa com o Claude. Para o ambiente de testes da Appmax, deixe `APPMAX_AUTH_URL` e `APPMAX_API_URL` de fora; para cobrar de verdade, use os endereços de produção do `.env.production.example`.
2. Gere um segredo para o webhook e grave-o em `APPMAX_WEBHOOK_TOKEN`:

   ```bash
   openssl rand -hex 24
   ```

3. No painel da Appmax, cadastre o webhook `https://erp.anagodados.com/api/webhooks/appmax?token=SEGREDO`, com os eventos de pedido pago, aprovado, Pix pago, Pix expirado, boleto vencido e estorno.
4. Recrie os contêineres:

   ```bash
   cd /srv/erp && docker compose up -d
   ```

A Appmax não assina os avisos do webhook. Por isso, o aviso só diz qual pedido conferir: o ERP lê o pedido na API da Appmax e só libera o acesso se ela disser que está pago. Cada pagamento estende o acesso uma única vez, mesmo que o aviso chegue repetido.

O contêiner `scheduler` roda duas tarefas. Todo dia, às 8h de Brasília, ele cobra o cartão salvo das empresas cujo acesso acaba no dia seguinte, com no máximo uma tentativa por dia. A cada hora, ele confere na Appmax as cobranças ainda pendentes, para o caso de um aviso do webhook se perder. Para rodar as duas na mão:

```bash
docker compose run --rm cli erp subscription:renew
docker compose run --rm cli erp subscription:reconcile
```

## Comandos do dia a dia

Todos os comandos abaixo rodam como root, dentro de `/srv/erp`. A versão no ar fica em `ERP_TAG`, no `.env`, e por isso o Compose sempre usa a mesma imagem.

Situação dos contêineres:

```bash
docker compose ps
```

Logs da aplicação, da fila e das tarefas agendadas:

```bash
docker compose logs -f app queue scheduler
```

## Pagamentos recebidos por fora

Para um pagamento que não passou pela Appmax, como uma transferência, registre-o informando o número da empresa e quantos meses o pagamento cobre. O acesso é estendido a partir do vencimento atual ou de hoje, se já tiver vencido, e o modo somente consulta é liberado na mesma hora:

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

## Chave de publicação e receptor

A chave `github-actions-erp`, no `/root/.ssh/authorized_keys` da VPS, está presa ao receptor com `command="/usr/local/sbin/erp-receber",restrict`. Por isso ela não abre terminal, não aloca pseudoterminal, não encaminha portas e não aceita scp, rsync nem comandos avulsos. O receptor é o [receber.sh](../deploy/receber.sh): ele só aceita o comando exato `publicar <commit>`, com os 40 caracteres do commit em minúsculas, que é o que o fluxo Publicação envia, e recusa qualquer outro com «Comando recusado.». Ele extrai a versão recebida pela entrada padrão em `/srv/erp/versoes/<commit>`, passa todos os arquivos para o root, tira a permissão de escrita do grupo e dos outros e roda o `publicar.sh` dela.

O teste [deploy/testes/receber.sh](../deploy/testes/receber.sh) cobre esses casos e roda no CI. Para rodá-lo à mão, use uma máquina descartável, porque ele grava em `/srv/erp/versoes`:

```bash
sudo bash deploy/testes/receber.sh
```

### Atualização do receptor

O receptor instalado em `/usr/local/sbin/erp-receber` se atualiza sozinho. Cada versão traz o `receber.sh`, e o `publicar.sh` o instala no lugar do atual quando ele muda, com o root como dono. Por isso, o uso normal não exige entrar na VPS: basta aprovar cada publicação no GitHub.

O receptor novo vale a partir da publicação seguinte, porque a versão que o traz já foi recebida pelo anterior. Para não depender do receptor anterior, o `publicar.sh` também passa a pasta da versão para o root antes de qualquer outro passo.

### O que protege a publicação

Quem tiver a chave privada consegue executar comandos como root na VPS: basta enviar uma versão com qualquer `publicar.sh`. O receptor limita a forma da entrega, mas não o conteúdo. A proteção real é o ambiente `production` do GitHub, o único lugar onde a chave existe. Mantenha nele, em Settings, Environments, `production`:

- **Required reviewers:** só o dono, para que nenhuma publicação comece sem aprovação.
- **Deployment branches and tags:** só a `main`.
- **Allow administrators to bypass configured protection rules:** desmarcado.
- **Secrets:** `VPS_HOST`, `VPS_USER` e `VPS_SSH_KEY` só no ambiente, nunca nos segredos do repositório.

Na `main`, uma regra de proteção que exija pull request e o CI verde, e que proíba push forçado, completa a proteção, porque tudo o que chega à `main` pode ser publicado. A conta do GitHub do dono deve ter a verificação em duas etapas ativa.

Se a chave vazar, apague a linha dela do `authorized_keys`, gere outra e troque o segredo `VPS_SSH_KEY` no ambiente `production`.

## Migração futura para o Laravel Cloud

1. Gere um backup com `pg_dump -Fc` e restaure-o no PostgreSQL do Laravel Cloud com `pg_restore`.
2. No Laravel Cloud, defina as mesmas variáveis do `.env`, exceto `TRUSTED_PROXIES`, `TRAEFIK_CERTRESOLVER`, `DB_PASSWORD` e `ERP_TAG`, que a plataforma dispensa, e ative um worker de fila para os e-mails.
3. Mantenha o mesmo `APP_KEY`, para que as sessões e os dados criptografados continuem válidos.
4. Aponte o domínio para o Laravel Cloud e desligue os contêineres na VPS com `docker compose down`.
