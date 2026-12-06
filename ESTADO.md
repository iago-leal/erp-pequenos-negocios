# Quadro do ERP Pequenos Negócios

Sistema de gestão para pequenos negócios, com clientes e fornecedores, produtos e estoque, vendas e financeiro. Cada empresa cria a própria conta e enxerga só os próprios dados. A primeira publicação é numa VPS própria, e a mudança para o Laravel Cloud fica para quando o uso crescer.

## Próximos passos

- você | agora | Publicar o sistema na VPS | Seguir o guia de implantação do repositório, do passo 1 ao 7.
- você | antes de abrir para clientes | Ativar o envio de e-mails | Sem isso, quem esquece a senha não recebe o link de recuperação.
- você | antes de abrir para clientes | Decidir quem pode cadastrar empresas | Hoje qualquer pessoa cria uma empresa, sem convite nem cobrança.
- depois | quando houver clientes | Permitir excluir uma empresa | Uma empresa que sai do sistema ainda não tem como apagar os próprios dados.
- depois | quando a VPS não der conta | Mudar para o Laravel Cloud | O guia de implantação já descreve a mudança.

## Depende de você

### Publicar o sistema na VPS
selo: a conferir
Entrar na VPS e seguir o guia «Implantação em uma VPS», que está na pasta de documentação do repositório. Ele cobre a instalação, o HTTPS, as atualizações e o backup diário do banco.

- Guarde uma cópia da chave da aplicação, gerada no passo 5, em lugar seguro.
- Se a VPS já estava no ar antes da recuperação de senha, siga também a seção «Atualizações» do guia, que lista os ajustes únicos.

### Ativar o envio de e-mails
selo: antes de abrir
Criar uma conta no Resend, verificar nele o domínio do sistema e gerar uma chave da API. Depois, pôr no arquivo de configuração da VPS a chave e um endereço de remetente desse domínio, como o guia de implantação explica.

Sem esse passo, o pedido de recuperação de senha parece funcionar, mas o e-mail nunca chega.

### Decidir quem pode cadastrar empresas
selo: decisão
Decidir se o cadastro continua aberto a qualquer pessoa ou se passa a exigir convite, aprovação ou pagamento. A resposta define a próxima entrega: cobrança, convite ou nada.

## Em andamento

## Falta entregar

### Excluir uma empresa
selo: a definir
Permitir que o responsável apague a empresa e todos os dados dela. Hoje não há esse caminho, e o banco impede apagar produtos que já aparecem em vendas, então a exclusão precisa tratar a empresa inteira de uma vez.

### Cobrança das empresas
selo: depende da decisão
Planos e pagamento para as empresas cadastradas, caso a decisão sobre o cadastro aponte para cobrança.

### Mudança para o Laravel Cloud
selo: futuro
Levar o banco, a configuração e a chave da aplicação para o Laravel Cloud e desligar a VPS. O roteiro já está no fim do guia de implantação.

## Entregue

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
