# ADR 0043 — O Eng CRM e o Eng ERP conversando (ERP 0.7, Eng CRM 2.38)

**Situação:** aceita (2026-11-15). **Contexto:** ADR 0039 (o contrato de integração v1, do lado do Comercial),
ADR 0040 (o Eng ERP como produto), ADR 0041 (o complemento Financeiro).

## Decisão

1. **O Eng Comercial passa a se chamar Eng CRM** (pedido do Denys). Só o nome que a pessoa vê muda: janela, atalho,
   instalador, telas e o `produto` do `/info`. A identidade fica: `HKCU\Software\Eng`, desinstalação "Eng",
   `Programs\Eng`, `Eng.exe`, banco e porta. Quem tem a 2.37 instala a 2.38 por cima e só o atalho muda de nome.
2. **Os tipos do contrato v1 moram em `eng-protocolo`** (`integracao_v1.rs`), usados pelos dois lados: trocar um
   campo num lado é erro de compilação no outro. O v1 cresce só com campos e tipos novos opcionais.
3. **O ERP é quem chama** (o Eng CRM só abre a porta, como no ADR 0039). Um módulo próprio, `eng-erp-integracao`
   (schema `integracao`: `conexao`, `vinculo`, `entrada`, `saida`), sem depender do núcleo: o núcleo liga a tarefa
   de 1 minuto e repassa as contas do Gestão ao Financeiro.
   - **Carga inicial**: clientes (só os marcados como cliente ou fornecedor; contato de prospecção fica no CRM) e
     serviços. O cliente é achado pelo vínculo ou pelo CNPJ; campos que só o ERP tem não são apagados. Um cliente
     com dado inválido não para a carga (é anotado e o resto segue).
   - **A primeira leitura vai desde o começo** dos avisos (o "Orçar no ERP" e a venda feitos antes de ligar o ERP
     não se perdem), mas pedidos de mais de 30 dias antes da primeira conversa ficam de fora: o antigo já foi feito
     ou está no Gestão. Achado no teste de ponta a ponta com os dois programas.
   - **Caixa de entrada**: venda, perda e o novo `orcar` ("Orçar no ERP" na oportunidade). **Nada vira documento
     sozinho**: a venda vira contrato (rascunho) ou OS, o pedido vira orçamento (rascunho; o serviço sem preço no catálogo começa pelo valor estimado), a perda é "Ciente" —
     sempre por um clique do engenheiro. A venda de uma oportunidade orçada no ERP se resolve sozinha (`ja_orcado`).
   - **Avisos de volta**, só dos clientes ligados: `proposta` (novo: enviada/aceita/recusada move a oportunidade no
     funil do CRM), `contrato`, `os`, `fatura` (atrasada, e paga depois de atrasar — a situação vem do Financeiro).
     Cada aviso tem um id que não se repete (`os-OS-2026-0003-concluida`); a fila guarda o que não foi entregue.
4. **O Eng Gestão antigo** (contratos e contas que ficaram, só leitura, no banco do Eng CRM) é lido por um
   `GET /integracao/v1/legado` e importado uma vez, por botão: contrato ativo que ainda não acabou vira contrato do
   ERP em **rascunho** continuando do mês que vem (o engenheiro confere e ativa); conta em aberto vai para o
   Financeiro (sem o complemento, fica de fora e é contada). Cada importado fica ligado ao de origem: importar de
   novo não repete.
5. **Competência da parcela**: a origem que o ERP manda ao Financeiro leva a competência da parcela (antes o
   Financeiro usava o mês do vencimento). Financeiro 1.1.1, sem mudança de tela.
6. **A porta própria do ERP para o Eng Projetos fica para quando o Eng Projetos existir.** O ADR 0040 previa, na 0.7,
   a porta do ERP aceitando mais de um programa com uma chave cada. Sem nenhum programa do outro lado, seria código
   sem uso e sem teste de verdade. O que o Eng Projetos vai precisar já está pronto: códigos estáveis, a auditoria
   de tudo e o padrão de conversa deste ADR (o mesmo contrato tipado, ids que não se repetem, fila). Entra na versão
   em que o Eng Projetos for escrito.

## Por quê

O engenheiro vende no CRM e executa no ERP; cadastrar o cliente e a venda duas vezes é o erro que a integração
resolve. Deixar a criação do contrato no clique (e não automática) segue a regra permanente "tudo funciona à mão;
nada vira documento sem a pessoa decidir". Importar o Gestão como rascunho a partir do mês que vem evita cobrar em
dobro o que o Gestão já cobrou.

## Consequências

- Os dois programas precisam estar abertos (ou o servidor do CRM no ar) para conversar; o ERP tenta de novo a cada
  minuto e nada se perde.
- O contrato v1 está em `docs/integracao/eng-erp-v1.md`; o que quebrar vira `/integracao/v2`.
- A desinstalação do Eng CRM avisa que o Eng ERP pode estar usando o mesmo modelo de IA (e vice-versa).
