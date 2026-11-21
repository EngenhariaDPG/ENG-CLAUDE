# Changelog do Eng ERP Financeiro

## 1.6.0 — 2026-11-21

- **Instalador com a mesma cara do Eng CRM e do Eng ERP** (com o Eng ERP 1.8, fase 7 do acabamento): imagens
  próprias (as camadas verdes), boas-vindas em três linhas, as etapas numeradas, "Abrir o Eng ERP" no fim e a
  desinstalação dizendo que as contas ficam no banco do Eng ERP.
- As telas e o banco não mudam.

## 1.5.0 — 2026-11-20

- **A receber e A pagar no molde de lista** (com o Eng ERP 1.7, fase 6 do acabamento): uma linha de explicação, a
  busca à esquerda, "Nova conta" à direita e as abas Em aberto · Vencidos · Pagos · Cancelados · Todos com a contagem.
  O saldo da aba fica à direita das abas.
- Nenhuma migração; o banco do complemento não muda.

## 1.4.0 — 2026-11-20

- **Seis abas** (com o Eng ERP 1.5, ADR 0049): Resumo · A receber · A pagar · Conciliação · Cobrança · Relatórios.
  A pagar junta Contas a pagar e Despesas fixas; Relatórios junta Impostos, DRE e Contador.
- **Contas e plano de contas na engrenagem do ERP** (Configurações → Financeiro): são ajustes de uma vez, então saíram
  das abas do dia a dia. O complemento recebe a página `cadastros` no `montar` e o contexto `configuracoes`.
- Nenhuma migração; o banco do complemento não muda.

## 1.3.0 — 2026-11-16

- **Projeto na conta** (com o Eng ERP 1.2): a conta a pagar ou a receber pode ser de um projeto (campo Projeto). A
  despesa lançada no projeto — material, laboratório, deslocamento, taxa da ART — entra no financeiro e no resultado
  dele. As contas que vêm do ERP (parcelas do contrato, OS) entram no projeto sozinhas, pela origem.
- Comando `fin_projeto` para a aba Financeiro do projeto no ERP. Migração 3 (o projeto no título).

## 1.2.1 — 2026-11-15

- A busca de A receber e A pagar não corta mais o texto de ajuda; o mês da DRE e da receita anterior aparece como
  "Novembro de 2026" (não "Novembro De 2026").

## 1.2.0 — 2026-11-15

- **Ler a nota (XML ou PDF)** na conta nova (com o Eng ERP 0.8): o XML da NF-e ou da NFS-e preenche quem emitiu, o
  CNPJ, o número, o valor, o vencimento e a competência; do PDF sai o que as regras e a IA acharem. Confira e salve.
  Foto ou PDF escaneado não dá para ler.

## 1.1.2 — 2026-11-15

- As telas do Financeiro ocupam a janela inteira do ERP (antes, uma coluna estreita no meio).

## 1.1.1 — 2026-11-15

- Com o Eng ERP 0.7, a conta a receber de uma parcela de contrato fica na **competência do serviço** (o mês que o
  contrato diz), não mais no mês do vencimento: a parcela de novembro que vence em dezembro conta para novembro na
  apuração e no DRE. As que já estavam em aberto se acertam na próxima sincronização; as recebidas ficam como estão.
  Com o ERP 0.6, nada muda.

## 1.1.0 — 2026-11-15

Funciona com o Eng ERP 0.6.0 como está (o ERP não muda). As regras fiscais viram **dados com data de início**
(ADR 0042): lei nova é uma linha nova na tela, sem programa novo.

- **Impostos**: o regime da empresa a partir de um mês (Simples com anexo e fator R, ou lucro presumido; receita pela
  competência ou pelo caixa); as **faixas do Simples** (Anexos III, IV e V da LC 123/2006, desde 2018); os
  **tributos sobre a receita** do presumido (PIS, COFINS, ISS, IRPJ e CSLL com a presunção de 32 %, o adicional do
  IRPJ e o acréscimo da LC 224/2025) e os de todo regime (a CBS e o IBS, quando vierem, entram como linha nova); a
  **receita anterior** (os 12 meses de antes do programa). A **apuração do mês** mostra cada imposto com a memória
  do cálculo e o vencimento, e o que os clientes retiveram; **lançar a pagar** cria uma conta por imposto (de novo
  acerta o que mudou e não duplica).
- **Retenções na nota** com data de início (ISS, INSS, IR e PIS/COFINS/CSLL; dispensada até o mínimo; o que não vale
  para o Simples): no título a receber lançado à mão, "Calcular" preenche o retido com o detalhe.
- **Conciliação pelo extrato OFX** (SGML ou XML, UTF-8 ou Windows-1252): importar de novo não repete; cada
  lançamento com as sugestões (o título em aberto do mesmo valor e vencimento perto, ou a baixa já lançada) e um
  clique para dar baixa, ligar, lançar um título novo já pago (a tarifa) ou pôr de lado; desfazer; estornar a baixa
  volta o lançamento a pendente; o saldo do programa ao lado do saldo do banco.
- **Cobrança**: os atrasados por cliente, quem cobrar hoje primeiro, a mensagem pronta para o WhatsApp e o e-mail
  (pelo link), o registro de cada contato com o próximo combinado; o resumo avisa quantos cobrar hoje.
- **DRE gerencial** do mês e do ano, pela competência ou pelo caixa, pelas linhas do plano de contas.
- **Nota fiscal anexada** ao título (PDF, XML ou imagem, até 10 MB), aberta dentro do ERP.
- **Pacote do contador**: pasta e .zip em Documentos\Eng ERP\Pacote do contador com receitas, despesas, movimento
  das contas (e se o extrato comprovou), impostos com a memória, DRE e as notas anexadas; as planilhas abrem no Excel.
- Plano de contas: categorias da **folha** (pró-labore, salários e encargos) para o fator R; "Pró-labore e
  retiradas" vira "Distribuição de lucros e retiradas" (se não foi renomeada).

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
