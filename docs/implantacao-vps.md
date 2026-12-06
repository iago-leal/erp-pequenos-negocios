# Implantação em uma VPS

Este guia publica o ERP em uma VPS com Ubuntu 24.04. A aplicação e a fila, que envia os e-mails, rodam como serviços do systemd, o PostgreSQL fica na mesma máquina e o Caddy recebe as requisições, cuida do HTTPS e as repassa para a aplicação.

Os comandos que começam com `sudo` são executados por um usuário administrador. Os demais são executados pelo usuário `erp`, criado no passo 2.

## Requisitos

- VPS com Ubuntu 24.04 e pelo menos 1 GB de memória
- O subdomínio `erp.anagodados.com` apontando para o IP da VPS, como descreve a seção «Domínio no Cloudflare»
- Acesso ao repositório no GitHub
- Uma conta no [Resend](https://resend.com), com o seu domínio verificado, para enviar os e-mails de recuperação de senha

## Domínio no Cloudflare

O sistema fica em `erp.anagodados.com`, e o DNS do domínio `anagodados.com` é gerenciado no Cloudflare. Antes do passo 7, crie o registro no painel do Cloudflare, em DNS, Registros:

| Tipo | Nome | Conteúdo | Status do proxy |
| --- | --- | --- | --- |
| A | `erp` | o IPv4 da VPS | Somente DNS (nuvem cinza) |

Deixe o proxy desligado, com a nuvem cinza. Assim o Caddy emite o certificado HTTPS diretamente, e a aplicação recebe o IP real de cada visitante, que o limite de tentativas de login e de recuperação de senha usa. Para confirmar que o registro já vale, rode `dig +short erp.anagodados.com` em qualquer máquina: a resposta deve ser o IP da VPS.

Para usar outro subdomínio, troque `erp.anagodados.com` no registro, no `APP_URL` do `.env` e no `deploy/Caddyfile`.

## 1. Instale os pacotes do sistema

```bash
sudo apt update && sudo apt install -y build-essential pkg-config git curl postgresql
```

Instale o Node.js 22:

```bash
curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash - && sudo apt install -y nodejs
```

Instale o Caddy pelo repositório oficial:

```bash
sudo apt install -y debian-keyring debian-archive-keyring apt-transport-https && curl -1sLf 'https://dl.cloudsmith.io/public/caddy/stable/gpg.key' | sudo gpg --dearmor -o /usr/share/keyrings/caddy-stable-archive-keyring.gpg && curl -1sLf 'https://dl.cloudsmith.io/public/caddy/stable/debian.deb.txt' | sudo tee /etc/apt/sources.list.d/caddy-stable.list && sudo apt update && sudo apt install -y caddy
```

Em uma VPS com 1 GB de memória, a compilação do Rust pode esgotar a memória. Crie uma área de troca de 2 GB para evitar isso:

```bash
sudo fallocate -l 2G /swapfile && sudo chmod 600 /swapfile && sudo mkswap /swapfile && sudo swapon /swapfile && echo '/swapfile none swap sw 0 0' | sudo tee -a /etc/fstab
```

## 2. Crie o usuário da aplicação

```bash
sudo adduser --system --group --home /srv/erp --shell /bin/bash erp
```

Permita que esse usuário reinicie os serviços da aplicação e da fila sem senha, o que o script de atualização usa:

```bash
printf '%s\n' 'erp ALL=(root) NOPASSWD: /usr/bin/systemctl restart erp' 'erp ALL=(root) NOPASSWD: /usr/bin/systemctl restart erp-queue' | sudo tee /etc/sudoers.d/erp
```

Entre como o usuário `erp` e instale o Rust:

```bash
sudo -iu erp
```

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y && source ~/.cargo/env
```

## 3. Crie o banco de dados

Volte ao usuário administrador e crie o usuário e o banco do PostgreSQL, trocando a senha de exemplo:

```bash
sudo -u postgres psql -c "CREATE ROLE erp LOGIN PASSWORD 'TROQUE_ESTA_SENHA'" -c "CREATE DATABASE erp OWNER erp"
```

## 4. Baixe o código

Como usuário `erp`, clone o repositório para `/srv/erp`. Por ser privado, o repositório exige autenticação: use uma chave de implantação do GitHub, cadastrada em Settings, Deploy keys, ou um token de acesso pessoal.

```bash
cd /srv/erp && git clone git@github.com:iago-leal/erp-pequenos-negocios.git .
```

## 5. Configure o ambiente

```bash
cp .env.production.example .env
```

Edite o `.env`, confira o `APP_URL`, que já vem como `https://erp.anagodados.com`, e ajuste `DATABASE_URL` para a senha escolhida no passo 3. Para o envio de e-mails, preencha `RESEND_API_KEY` com a chave criada no painel do Resend e `MAIL_FROM_ADDRESS` com um endereço do domínio verificado nele. O `APP_URL` precisa ser exatamente o endereço público do sistema, porque os links enviados por e-mail partem dele. Em seguida, compile a aplicação e gere a chave de criptografia, que fica gravada no `.env`. Guarde uma cópia dessa chave em local seguro: sem ela, as sessões e os dados criptografados se perdem.

```bash
npm ci && npm run build && cargo build --release --locked
```

```bash
./target/release/erp-pequenos-negocios key:generate
```

Crie as tabelas:

```bash
./target/release/erp-pequenos-negocios migrate --force
```

## 6. Instale os serviços

Como administrador, instale o serviço da aplicação e o da fila. A fila envia os e-mails em segundo plano; sem ela, os links de recuperação de senha não chegam.

```bash
sudo cp /srv/erp/deploy/erp.service /srv/erp/deploy/erp-queue.service /etc/systemd/system/ && sudo systemctl daemon-reload && sudo systemctl enable --now erp erp-queue
```

Confira se a aplicação respondeu:

```bash
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8000/up
```

## 7. Configure o Caddy

Confirme que o registro do Cloudflare já aponta para a VPS e instale o arquivo do Caddy, que já traz o domínio `erp.anagodados.com`:

```bash
sudo cp /srv/erp/deploy/Caddyfile /etc/caddy/Caddyfile && sudo systemctl reload caddy
```

O Caddy emite o certificado HTTPS no primeiro acesso. A partir daí, `https://erp.anagodados.com` mostra a página de apresentação, e cada negócio cria a própria conta em `/cadastro`.

## Atualizações

Depois de enviar mudanças para a branch `main`, entre na VPS como usuário `erp` e rode:

```bash
cd /srv/erp && ./deploy/deploy.sh
```

O script baixa o código, compila, aplica as migrações e reinicia a aplicação e a fila.

Se a sua VPS foi instalada antes da recuperação de senha por e-mail, faça uma vez, como administrador, os passos que faltam: acrescente ao `.env` as variáveis de e-mail do `.env.production.example`, refaça a permissão de reinício do passo 2 e instale o serviço da fila do passo 6. Só então rode o script de atualização.

A cobrança das empresas usa as variáveis `BILLING_PRICE`, `BILLING_ANNUAL_PRICE`, `BILLING_TRIAL_DAYS` e `BILLING_GRACE_DAYS`. Elas têm valor padrão, de R$ 59,90 por mês e R$ 599,00 por ano, e só precisam ir para o `.env` se algum valor mudar. A migração dessa entrega dá às empresas já cadastradas 14 dias de teste, contados do dia da atualização.

## Pagamentos recebidos por fora

Enquanto o pagamento on-line não existe, registre cada pagamento recebido com o comando abaixo, como usuário `erp`, informando o número da empresa e quantos meses o pagamento cobre. O acesso é estendido a partir do vencimento atual ou de hoje, se já tiver vencido, e o modo somente consulta é liberado na mesma hora:

```bash
cd /srv/erp && ./target/release/erp-pequenos-negocios subscription:pay 12 --months=1
```

Para quem pagou o plano anual, troque `--months=1` por `--annual`, que estende o acesso por 12 meses.

O número da empresa aparece na consulta `SELECT id, name, trial_ends_on, paid_until FROM companies ORDER BY name;`, feita no banco com o `psql`.

## Backups

Agende um backup diário do banco. Como usuário `erp`, crie a pasta de destino:

```bash
mkdir -p /srv/erp/backups
```

Abra o agendador com `crontab -e` e acrescente a linha abaixo, que gera um arquivo por dia às 3h e apaga os arquivos com mais de 14 dias:

```
0 3 * * * pg_dump -Fc "$(grep ^DATABASE_URL= /srv/erp/.env | cut -d= -f2-)" > /srv/erp/backups/erp-$(date +\%F).dump && find /srv/erp/backups -name '*.dump' -mtime +14 -delete
```

Copie os backups para fora da VPS com regularidade, já que um backup guardado na mesma máquina se perde junto com ela.

## Logs e diagnóstico

```bash
sudo journalctl -u erp -f
```

```bash
sudo journalctl -u erp-queue -f
```

```bash
sudo systemctl status erp erp-queue
```

Se um e-mail de recuperação não chegar, confira o log da fila: um erro do Resend, como chave inválida ou domínio não verificado, aparece ali.

## Migração futura para o Laravel Cloud

1. Gere um backup com `pg_dump -Fc` e restaure-o no PostgreSQL do Laravel Cloud com `pg_restore`.
2. No Laravel Cloud, defina as mesmas variáveis do `.env`, exceto `TRUSTED_PROXIES`, `SERVER_HOST` e `SERVER_PORT`, que a plataforma dispensa, e ative um worker de fila para os e-mails.
3. Mantenha o mesmo `APP_KEY`, para que as sessões e os dados criptografados continuem válidos.
4. Aponte o domínio para o Laravel Cloud e desligue o serviço na VPS.
