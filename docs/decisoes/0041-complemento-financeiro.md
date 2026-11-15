# ADR 0041 — O complemento Financeiro do Eng ERP (ERP 0.6, Financeiro 1.0)

**Estado:** aceita (14/11/2026). Vem da definição do ERP (ADR 0040): "o módulo financeiro tem que ser feito à parte e
instalado via add-on (sem interface própria e funcionando dentro do ERP) pra facilitar a alteração devido a mudanças
em regimes tributários e mudança de leis".

**Decisão.**

1. **Um programa à parte, sem janela.** O complemento é o `eng-erp-financeiro.exe` (crate
   `erp/complementos/financeiro`), com instalador e versão próprios ("Eng ERP Financeiro"). Instala em
   `%LOCALAPPDATA%\Programs\Eng ERP\complementos\financeiro` e só funciona com o ERP instalado. Atualizar o
   complemento (uma regra fiscal nova) não reinstala o ERP nem mexe em contratos e OS.
2. **Pacote assinado.** A pasta do complemento tem o `manifesto.json` (nome, versão, versão do contrato com o ERP e o
   SHA-256 de cada arquivo) e o `manifesto.sig` (assinatura Ed25519 do manifesto). O ERP só liga o complemento se a
   assinatura bater com a chave pública gravada nele (`eng_erp_complemento::CHAVE_PUBLICA`), se cada arquivo bater
   com o manifesto e se a versão do contrato for a que ele fala. A chave privada fica fora do repositório, com o
   Denys; sem ela não sai atualização do complemento.
3. **O contrato v1 entre os dois** (crate `eng-erp-complemento`, usado pelos dois lados): o ERP abre o programa e
   conversa pela entrada e saída padrão, uma linha JSON por mensagem (`Pedido { id, cmd, args }` →
   `Resposta { id, ok | erro }`). Os comandos do complemento começam com `fin_` e são os mesmos comandos tipados do
   Eng: a tela chama `fin_...` no ERP e o ERP repassa. O primeiro pedido é `iniciar`, com a conexão do banco.
4. **Isolado do resto do ERP.** O complemento entra no banco com um usuário só dele (`<banco>_financeiro`), dono do
   schema `financeiro` e sem acesso aos outros schemas: as regras dele não leem nem gravam contrato, OS ou cadastro.
   O que cobrar vem do ERP: o ERP manda as **origens** (parcelas previstas dos contratos e OS concluídas a faturar,
   com o cliente) em `fin_sincronizar`; o complemento cria ou acerta os títulos a receber pela chave da origem e
   cancela os de origem cancelada (o que já recebeu não muda). O ERP pergunta a situação das origens
   (`fin_situacao_origens`) para mostrar o que já foi recebido.
5. **Migrações próprias.** O complemento aplica as dele no schema `financeiro`, com a tabela de controle
   `financeiro.migracao`. Nada é apagado e toda gravação é auditada em `financeiro.auditoria`, como no ERP.
6. **As telas vêm no pacote** (`telas/financeiro.js` e `telas/financeiro.css`, construídas de
   `app/src/complementos/financeiro` com o mesmo kit de telas do ERP). O ERP lê do pacote verificado, carrega o
   módulo e chama `montar(elemento, contexto)` dentro da sua janela, no menu Financeiro. Sem o complemento, o menu
   mostra o que está a faturar (do próprio ERP) e o convite para instalar.

**Etapas.** Financeiro 1.0 (com o ERP 0.6): contas a receber (das origens do ERP e avulsas) e a pagar (avulsas e
despesas fixas que se repetem), baixa total ou parcial com juros, multa e desconto, contas bancárias e caixa, plano de
contas, fluxo de caixa realizado e previsto. Financeiro 1.1: conciliação pelo extrato OFX, DRE gerencial, impostos do
regime e retenções com data de início, pacote do contador, cobrança da inadimplência.

**Consequências.** Mudança de lei = versão nova só do complemento. O ERP funciona sem ele. Um pacote mexido (ou de
outra origem) não liga: o ERP mostra o motivo. A versão do contrato sobe só quando um lado precisar de algo que o
outro não entende; os dois conferem.
