# ADR 0042 — Regras fiscais como dados com data de início (Financeiro 1.1)

**Situação:** aceita (2026-11-15). **Contexto:** ADR 0041 (o complemento Financeiro).

## Decisão

Alíquotas, faixas do Simples, presunções, limites e retenções não ficam no código: ficam em tabelas do schema
`financeiro` (`regime`, `faixa_simples`, `tributo`, `retencao`), cada linha com `vigente_desde`, que o usuário edita
na tela Impostos. A regra de um dia é, para cada chave (o código, ou o anexo e a faixa), a linha de maior
`vigente_desde` até aquele dia (`fiscal::modelo::vigente`). Lei nova = linha nova a partir do dia em que vale; a
antiga continua valendo para os meses de antes. O código só guarda as **fórmulas** gerais: a alíquota efetiva do
Simples (com o fator R e a receita proporcional do início da atividade) e o tributo sobre a receita
(base = receita acima de um valor × presunção − base isenta; × alíquota; mensal ou trimestral).

## Por quê

O Denys pediu que mudança de lei não obrigue versão nova. A reforma tributária (CBS e IBS entrando aos poucos até
2033), a LC 224/2025 e as mudanças de ISS municipal cabem nas fórmulas gerais como linhas novas. Só uma fórmula
nova (um cálculo que não seja "receita × presunção × alíquota" nem a faixa do Simples) pede atualizar o complemento —
e mesmo assim só ele, não o ERP.

## Consequências

- As tabelas vêm com as regras de partida (LC 123/2006 com a LC 155/2016; presumido de serviços; LC 224/2025;
  retenções usuais) e uma observação para conferir com o contador; o ISS, principalmente, é do município.
- A apuração é uma estimativa com a memória do cálculo, para o contador conferir; o programa não emite guia.
- Toda gravação das tabelas é auditada; arquivar tira a linha de cena sem apagar.
