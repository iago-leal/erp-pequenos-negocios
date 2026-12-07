# Quadro do ERP Pequenos Negócios

Sistema de gestão para pequenos negócios, com clientes e fornecedores, produtos e estoque, vendas e financeiro. Cada empresa cria a própria conta e enxerga só os próprios dados. A primeira publicação é numa VPS própria, e a mudança para o Laravel Cloud fica para quando o uso crescer.

## Próximos passos

- você | uma vez | Conferir a proteção do ambiente production e da main | É ela que impede uma publicação sem a sua aprovação.
- você | antes de abrir para clientes | Ativar o envio de e-mails | Sem isso, quem esquece a senha não recebe o link de recuperação.
- você | para ligar o pagamento on-line | Obter da Appmax as credenciais da API e do sandbox | O código do pagamento já está pronto e testado com uma Appmax simulada.
- eu | quando as credenciais chegarem | Testar o pagamento no sandbox da Appmax | Confirma os formatos da API que a documentação deixa em aberto.
- depois | quando a VPS não der conta | Mudar para o Laravel Cloud | O guia de implantação já descreve a mudança.

## Depende de você

### Conferir a proteção do ambiente production e da main
selo: uma vez
Quem tem a chave de publicação consegue rodar comandos como root na VPS, e por isso a proteção real é o ambiente production. Conferir no GitHub: aprovação obrigatória só sua, só a main, administradores sem atalho para pular as regras e os segredos VPS_* só no ambiente. Na main, exigir pull request e CI verde e proibir push forçado.

### Ativar o envio de e-mails
selo: antes de abrir
Criar uma conta no Resend, verificar nele o domínio do sistema e gerar uma chave da API. Depois, pôr no arquivo de configuração da VPS a chave e um endereço de remetente desse domínio, como o guia de implantação explica.

Sem esse passo, o pedido de recuperação de senha parece funcionar, mas o e-mail nunca chega.

### Obter da Appmax as credenciais da API e do sandbox
selo: decisão
O cadastro de vendedor já foi feito. Falta saber, com a Appmax, como gerar o client_id e o client_secret da própria loja, como acessar o ambiente de testes e se o código do cartão devolvido pela tokenização pode ser cobrado de novo nas renovações. A chave de testes chega por formulário seguro, nunca pela conversa, e a de produção vai direto no arquivo de configuração da VPS.

## Em andamento

### Pagamento on-line pela Appmax
selo: em revisão
id: PR #16
O responsável paga a assinatura na página Assinatura, por Pix, boleto ou cartão, e a confirmação da Appmax estende o acesso sozinha. No cartão, a renovação automática cobra o cartão salvo um dia antes do vencimento. O pagamento fica desligado até as credenciais da Appmax entrarem no arquivo de configuração da VPS.

## Falta entregar

### Mudança para o Laravel Cloud
selo: futuro
Levar o banco, a configuração e a chave da aplicação para o Laravel Cloud e desligar a VPS. O roteiro já está no fim do guia de implantação.

## Entregue

### Cadeado garantido no navegador
selo: 07/12/2026
id: PR #15
O endereço do sistema passa a avisar aos navegadores que só deve ser aberto com conexão segura, o que evita a abertura sem o cadeado.

### Publicação mais rápida
selo: 07/12/2026
id: PR #14
A publicação compila com o cache do Cargo e recompila só o que mudou. O tempo caiu de cerca de 7 minutos para menos de 2.

### Receptor seguro na VPS
selo: 06/12/2026
id: PR #13
O receptor da chave de publicação deixa tudo o que recebe com o root como dono, aceita só o comando exato do fluxo de publicação e se atualiza sozinho a cada versão. O uso normal não exige entrar na VPS.

### Publicação automática na VPS
selo: 06/12/2026
id: PR #12
O sistema está no ar em erp.anagodados.com. Cada push na main que passa no CI é publicado na VPS depois da sua aprovação, em contêineres Docker atrás do Traefik que já atende a VPS, com um banco só dele e sem mexer nos outros sistemas. A chave de publicação só entrega versões.

### Página pública de apresentação
selo: 06/12/2026
id: PR #10
O endereço principal do sistema passou a apresentar o produto a quem ainda não tem conta, com os módulos, os planos, as dúvidas frequentes e botões para testar grátis e para entrar. O painel da empresa mudou para /painel. Os arquivos de publicação já usam erp.anagodados.com.

### Preços de R$ 59,90 por mês e R$ 599,00 por ano
selo: 06/12/2026
id: PR #9
A página Assinatura mostra os dois planos lado a lado, com a economia do anual. O comando de pagamento manual ganhou a opção do plano anual, que libera 12 meses.

### Assinatura com teste gratuito e modo somente consulta
selo: 06/12/2026
id: PR #8
Toda empresa nova começa com 14 dias de teste, e a página Assinatura mostra o plano, a situação e o vencimento. Vencido o acesso, há 7 dias de tolerância com aviso; depois, o sistema fica somente para consulta até o pagamento, sem perder dados. Por ora, o pagamento recebido por fora é registrado com um comando no servidor.

### Exclusão da empresa
selo: 06/12/2026
id: PR #7
O responsável exclui a empresa na página Empresa, digitando o nome dela e a própria senha. Tudo o que a empresa registrou e as contas da equipe são apagados de vez, e as outras empresas não são afetadas.

### Recuperação de senha por e-mail
selo: 06/12/2026
id: PR #5
Quem esquece a senha pede um link na tela de login. O link vale por 60 minutos e por um único uso, e a resposta é a mesma para qualquer e-mail, para não revelar quem tem cadastro. Na VPS, o envio depende do Resend e de um serviço novo para a fila de e-mails.

### Redefinição de senha pelo responsável
selo: 06/12/2026
id: PR #4
Na página da equipe, o responsável define uma nova senha para quem a esqueceu, e as sessões abertas dessa pessoa são encerradas.

### Troca da própria senha
selo: 06/12/2026
id: PR #3
Cada pessoa troca a senha pelo link «Alterar senha» do menu, informando a senha atual.

### Várias empresas no mesmo sistema
selo: 06/12/2026
id: PR #2
Cada negócio cria a própria conta, convida a equipe e só enxerga os próprios dados. A mesma entrega trouxe o guia e os arquivos para publicar na VPS.

### Primeira versão do ERP
selo: 06/12/2026
id: PR #1
Painel, clientes e fornecedores, produtos e estoque, vendas com baixa no estoque e lançamento do recebimento, e financeiro com contas a receber e a pagar.
