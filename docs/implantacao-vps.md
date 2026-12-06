# Implantação em uma VPS

Este guia publica o ERP em uma VPS com Ubuntu 24.04. A aplicação roda como um serviço do systemd, o PostgreSQL fica na mesma máquina e o Caddy recebe as requisições, cuida do HTTPS e as repassa para a aplicação.

Os comandos que começam com `sudo` são executados por um usuário administrador. Os demais são executados pelo usuário `erp`, criado no passo 2.

## Requisitos

- VPS com Ubuntu 24.04 e pelo menos 1 GB de memória
- Um domínio, ou subdomínio, apontando para o IP da VPS por um registro DNS do tipo A
- Acesso ao repositório no GitHub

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

Permita que esse usuário reinicie o serviço da aplicação sem senha, o que o script de atualização usa:

```bash
echo 'erp ALL=(root) NOPASSWD: /usr/bin/systemctl restart erp' | sudo tee /etc/sudoers.d/erp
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

Edite o `.env` e ajuste `APP_URL` para o seu domínio e `DATABASE_URL` para a senha escolhida no passo 3. Em seguida, compile a aplicação e gere a chave de criptografia, que fica gravada no `.env`. Guarde uma cópia dessa chave em local seguro: sem ela, as sessões e os dados criptografados se perdem.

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

## 6. Instale o serviço

Como administrador:

```bash
sudo cp /srv/erp/deploy/erp.service /etc/systemd/system/erp.service && sudo systemctl daemon-reload && sudo systemctl enable --now erp
```

Confira se a aplicação respondeu:

```bash
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8000/up
```

## 7. Configure o Caddy

Edite `/srv/erp/deploy/Caddyfile`, troque `erp.seudominio.com.br` pelo seu domínio e instale o arquivo:

```bash
sudo cp /srv/erp/deploy/Caddyfile /etc/caddy/Caddyfile && sudo systemctl reload caddy
```

O Caddy emite o certificado HTTPS no primeiro acesso. A partir daí, o sistema fica disponível no seu domínio, e cada negócio cria a própria conta em `/cadastro`.

## Atualizações

Depois de enviar mudanças para a branch `main`, entre na VPS como usuário `erp` e rode:

```bash
cd /srv/erp && ./deploy/deploy.sh
```

O script baixa o código, compila, aplica as migrações e reinicia o serviço.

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
sudo systemctl status erp
```

## Migração futura para o Laravel Cloud

1. Gere um backup com `pg_dump -Fc` e restaure-o no PostgreSQL do Laravel Cloud com `pg_restore`.
2. No Laravel Cloud, defina as mesmas variáveis do `.env`, exceto `TRUSTED_PROXIES`, `SERVER_HOST` e `SERVER_PORT`, que a plataforma dispensa.
3. Mantenha o mesmo `APP_KEY`, para que as sessões e os dados criptografados continuem válidos.
4. Aponte o domínio para o Laravel Cloud e desligue o serviço na VPS.
