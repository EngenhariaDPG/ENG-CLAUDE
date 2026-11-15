# Changelog do Eng ERP Financeiro

## 1.0.0 — 2026-11-14

Primeira versão do complemento (ADR 0041), com o Eng ERP 0.6.

- **A receber**: as parcelas dos contratos e as OS concluídas a faturar chegam sozinhas do ERP (com o que o cliente
  retém na nota), e dá para lançar à mão. Em aberto, vencidos, pagos e cancelados, com busca.
- **A pagar**: lançadas à mão e as **despesas fixas** (aluguel, contador), que geram o título de cada mês sozinhas.
- **Baixa** total ou parcial, com juros, multa e desconto, na conta escolhida; **estornar** (a baixa fica, marcada);
  **cancelar** com o motivo. Nada é apagado e tudo fica na auditoria.
- **Contas e caixa** com o saldo de partida e o saldo de agora.
- **Plano de contas** de partida de um escritório de engenharia, cada categoria numa linha do DRE.
- **Resumo**: saldo das contas, a receber e a pagar vencidos e dos próximos 30 dias, e o **fluxo de caixa** mês a mês
  (realizado e previsto).
