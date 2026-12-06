# Quadro do ERP Pequenos Negócios

Sistema de gestão para pequenos negócios, com clientes e fornecedores, produtos e estoque, vendas e financeiro. Cada empresa cria a própria conta e enxerga só os próprios dados. A primeira publicação é numa VPS própria, e a mudança para o Laravel Cloud fica para quando o uso crescer.

## Próximos passos

- você | agora | Criar o subdomínio no Cloudflare | Um registro A de nome erp, apontando para o IP da VPS, com a nuvem cinza.
- você | agora | Publicar o sistema na VPS | Seguir o guia de implantação do repositório, do passo 1 ao 7.
- você | antes de abrir para clientes | Ativar o envio de e-mails | Sem isso, quem esquece a senha não recebe o link de recuperação.
- você | para o pagamento on-line | Abrir a conta no Appmax e liberar o acesso | Sem a conta e a chave de testes, o pagamento on-line não pode ser construído.
- depois | quando o Appmax estiver liberado | Pagamento on-line pelo Appmax | Até lá, cada pagamento é registrado à mão por um comando no servidor.
- depois | quando a VPS não der conta | Mudar para o Laravel Cloud | O guia de implantação já descreve a mudança.

## Depende de você

### Criar o subdomínio no Cloudflare
selo: agora
No painel do Cloudflare, em DNS do domínio anagodados.com, criar um registro do tipo A com o nome erp, apontando para o IP da VPS, com o proxy desligado (nuvem cinza). É o endereço erp.anagodados.com, que o sistema já usa nos arquivos de publicação.

### Publicar o sistema na VPS
selo: a conferir
Entrar na VPS e seguir o guia «Implantação em uma VPS», que está na pasta de documentação do repositório. Ele cobre a instalação, o HTTPS, as atualizações e o backup diário do banco.

- Guarde uma cópia da chave da aplicação, gerada no passo 5, em lugar seguro.
- Se a VPS já estava no ar antes da recuperação de senha, siga também a seção «Atualizações» do guia, que lista os ajustes únicos.

### Ativar o envio de e-mails
selo: antes de abrir
Criar uma conta no Resend, verificar nele o domínio do sistema e gerar uma chave da API. Depois, pôr no arquivo de configuração da VPS a chave e um endereço de remetente desse domínio, como o guia de implantação explica.

Sem esse passo, o pedido de recuperação de senha parece funcionar, mas o e-mail nunca chega.

### Abrir a conta no Appmax e liberar o acesso
selo: decisão
Confirmar que o pagamento on-line será pelo Appmax e abrir a conta de vendedor, informando https://erp.anagodados.com como página de vendas depois que o sistema estiver publicado. Depois, liberar nesta sessão o acesso à documentação e à API do Appmax e informar a chave do ambiente de testes, pelo formulário seguro que o sistema oferece, nunca pela conversa.

## Em andamento

## Falta entregar

### Pagamento on-line pelo Appmax
selo: depende de você
O responsável paga a assinatura pela página Assinatura, por Pix, boleto ou cartão, e a confirmação do Appmax estende o acesso sozinha, pelo mesmo caminho que o comando manual usa hoje.

### Mudança para o Laravel Cloud
selo: futuro
Levar o banco, a configuração e a chave da aplicação para o Laravel Cloud e desligar a VPS. O roteiro já está no fim do guia de implantação.

## Entregue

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
