# ERP Pequenos Negócios

Sistema de gestão para pequenos negócios, construído com [Laravel for Rust](https://laravel.com/rust/docs) e uma interface em Inertia, React, TypeScript e Tailwind. O banco de dados é o PostgreSQL.

## Várias empresas no mesmo sistema

O ERP é multiempresa: cada negócio cria a própria conta em `/cadastro` e só enxerga os próprios clientes, fornecedores, produtos, vendas e lançamentos. Quem cadastra a empresa se torna o responsável por ela e pode:

- adicionar e remover pessoas da equipe, com perfil de responsável ou de equipe;
- redefinir a senha de quem a esqueceu, em Equipe, pelo link "Redefinir senha", o que encerra as sessões abertas com a conta dessa pessoa;
- alterar o nome e o documento da empresa;
- excluir a empresa, em Empresa, digitando o nome dela e a própria senha, o que apaga de vez todos os dados e as contas da equipe.

Quem esquece a senha pede, na tela de login, um link de redefinição pelo e-mail. O link vale por 60 minutos e por um único uso, e a redefinição encerra as sessões abertas com a conta. A resposta ao pedido é a mesma para qualquer e-mail, de modo que o formulário não revela quem tem cadastro.

Cada pessoa troca a própria senha em `/perfil/senha`, pelo link "Alterar senha" no menu. A troca exige a senha atual e encerra as outras sessões abertas com a conta. Por isso, quem recebe uma senha provisória do responsável, ao entrar na equipe ou depois de uma redefinição, deve trocá-la no primeiro acesso.

Todas as consultas filtram pela empresa do usuário conectado. Um registro de outra empresa responde como inexistente, e os formulários recusam clientes, fornecedores e produtos alheios.

## Página de apresentação

A raiz do sistema, `/`, é uma página pública que apresenta o produto, os módulos, os planos e as dúvidas frequentes, com botões para criar a conta e para entrar. Ela serve de página de vendas, inclusive no cadastro do provedor de pagamento. O painel da empresa fica em `/painel`, para onde vão o login e o cadastro.

## Assinatura

Cada empresa assina um plano único, pago por mês, a R$ 59,90, ou por ano, a R$ 599,00 num único pagamento, valores definidos em `BILLING_PRICE` e `BILLING_ANNUAL_PRICE`. A empresa nova começa com um teste gratuito de `BILLING_TRIAL_DAYS` dias, e a página Assinatura mostra a situação, a data de vencimento e o plano. Quando o acesso vence, a empresa tem `BILLING_GRACE_DAYS` dias de tolerância, nos quais tudo funciona e um aviso pede a regularização. Passada a tolerância, o sistema fica somente para consulta: as páginas abrem normalmente, mas nenhum registro novo é aceito até o pagamento. Sair, trocar a senha, excluir a empresa e acessar a página Assinatura continuam liberados.

O responsável pela empresa paga na própria página Assinatura, por Pix, boleto ou cartão de crédito, pela Appmax. O webhook da Appmax, em `/api/webhooks/appmax`, e uma conferência de hora em hora liberam o acesso assim que o pagamento é confirmado, sempre lendo o pedido de volta na API da Appmax. No cartão, a renovação automática cobra o cartão salvo um dia antes do vencimento. O pagamento on-line fica desligado enquanto `APPMAX_CLIENT_ID` e `APPMAX_CLIENT_SECRET` estiverem vazios; o guia de implantação explica como ligá-lo.

Um pagamento recebido por fora, como uma transferência, é registrado no servidor com o comando abaixo, que estende o acesso pelo número de meses informado, a partir do vencimento atual ou de hoje, se o acesso já venceu:

```bash
./target/release/erp-pequenos-negocios subscription:pay <id-da-empresa> --months=1
```

Para um pagamento do plano anual, que cobre 12 meses, use `--annual` no lugar de `--months`:

```bash
./target/release/erp-pequenos-negocios subscription:pay <id-da-empresa> --annual
```

## Módulos

- **Painel**: vendas do dia e do mês, valores em aberto a receber e a pagar, contas vencidas, produtos com estoque baixo e últimas vendas.
- **Clientes e fornecedores**: cadastro com nome, CPF ou CNPJ, contatos, endereço e observações, com busca e paginação.
- **Produtos e estoque**: cadastro com código, unidade, preço, custo e estoque mínimo. As movimentações registram entradas, saídas e ajustes de inventário; uma entrada pode gerar a conta a pagar da compra.
- **Vendas**: venda com vários itens, desconto e forma de pagamento. Ao finalizar, o sistema confere o estoque, dá baixa nos produtos e lança o recebimento, já quitado quando o pagamento é em dinheiro, Pix ou débito. O cancelamento devolve o estoque e remove o recebimento, desde que ele ainda não tenha sido pago.
- **Financeiro**: contas a receber e a pagar, com filtros por situação e período, resumo de valores em aberto e vencidos, registro e estorno de pagamentos.

## Requisitos

- Rust estável e Cargo
- Node.js 22 ou superior
- PostgreSQL 14 ou superior
- CLI do Laravel for Rust (opcional; sem ela, use `cargo run -- <comando>`)

## Instalação

Copie o arquivo de ambiente e ajuste `DATABASE_URL` para o seu servidor PostgreSQL:

```bash
cp .env.example .env
```

Crie o banco de dados indicado em `DATABASE_URL`:

```bash
createdb erp
```

Instale as dependências do frontend:

```bash
npm install
```

Gere a chave da aplicação:

```bash
cargo run -- key:generate
```

Execute as migrações e popule o banco com dados de exemplo:

```bash
cargo run -- migrate
```

```bash
cargo run -- db:seed
```

O seeder cria a empresa "Mercearia Exemplo", com o usuário `admin@example.com` e senha `password`, além de alguns clientes, fornecedores e produtos.

## Desenvolvimento

Suba o servidor, o worker de filas e o Vite de uma só vez:

```bash
npm run dev
```

A aplicação fica disponível em `http://127.0.0.1:8000`.

Em desenvolvimento, `MAIL_MAILER=log` não envia e-mails: o link de recuperação de senha aparece no terminal, na saída do worker de filas.

## Testes e verificações

Os testes recriam o banco a cada execução. Por isso, aponte-os para um banco separado: crie um arquivo `.env.testing`, que substitui o `.env` durante os testes, com outro `DATABASE_URL`.

```bash
cp .env .env.testing
```

```bash
sed -i 's|/erp$|/erp_test|' .env.testing
```

```bash
createdb erp_test
```

```bash
cargo test
```

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
cargo fmt --check
```

```bash
npm run types:check
```

```bash
npm run check
```

## Configuração

| Variável | Padrão | Uso |
| --- | --- | --- |
| `DATABASE_URL` | `postgres://postgres:postgres@127.0.0.1/erp` | Conexão com o PostgreSQL |
| `BUSINESS_TIMEZONE` | `America/Sao_Paulo` | Fuso horário que define "hoje" em vendas, vencimentos e no painel |
| `MAIL_MAILER` | `log` | Envio de e-mails. Use `resend` em produção; com `log`, os e-mails só aparecem no log da aplicação |
| `RESEND_API_KEY` | vazio | Chave da API do Resend |
| `MAIL_FROM_ADDRESS` | `hello@example.com` | Remetente dos e-mails, de um domínio verificado no Resend |
| `BILLING_PRICE` | `59.90` | Preço do plano mensal, em reais, com ponto decimal |
| `BILLING_ANNUAL_PRICE` | `599.00` | Preço do plano anual, pago de uma vez, em reais, com ponto decimal |
| `BILLING_TRIAL_DAYS` | `14` | Dias de teste gratuito de uma empresa nova |
| `BILLING_GRACE_DAYS` | `7` | Dias de tolerância depois do vencimento, antes do modo somente consulta |
| `TRUSTED_PROXIES` | vazio | Endereços dos proxies reversos à frente da aplicação, separados por vírgula, como a rede do Traefik na VPS |

## Implantação

Cada push na `main` que passa no CI é publicado na VPS pelo GitHub Actions, depois da aprovação do dono no ambiente `production`. O sistema roda em contêineres Docker atrás do Traefik que já atende a VPS. O guia [Implantação na VPS](docs/implantacao-vps.md) descreve a publicação, os comandos do dia a dia, os backups, a chave de publicação e a migração futura para o Laravel Cloud. O uso normal não exige entrar na VPS: cada publicação é aprovada no GitHub, e o receptor da chave de publicação, `deploy/receber.sh`, se atualiza junto com as versões.

## Organização do código

- `src/models/`: modelos e factories de empresas, usuários, clientes, fornecedores, produtos, movimentações, vendas e lançamentos financeiros.
- `src/actions/`: regras de negócio compartilhadas, como o registro e o cancelamento de vendas, a movimentação de estoque e o registro de pagamentos da assinatura.
- `src/console/`: comandos de terminal, como o `subscription:pay`.
- `src/http/handlers/`: handlers por recurso, seguindo as ações CRUD padrão.
- `src/routes/web.rs`: rotas da aplicação, com URLs em português.
- `database/migrations/`: migrações do banco.
- `resources/js/pages/`: páginas React do Inertia.
- `tests/`: testes de funcionalidade de cada módulo.

## Observações

O Laravel for Rust ainda está em beta. Este projeto usa a versão 0.2.0 do framework, e atualizações podem exigir ajustes descritos no guia de atualização que acompanha o pacote.
