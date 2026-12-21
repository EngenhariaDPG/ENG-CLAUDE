# Fase 31 — a aba Vistorias do ERP e o relatório do período

**Situação da fase:** feita (21/12/2026)
**Início:** 625687f
**Versões:** Eng ERP 1.26.0

**Objetivo:** juntar as vistorias numa aba só e gerar o relatório de todas as vistorias de um período.

**Pedido do Denys (21/12):** criar uma aba Vistorias que agrupa as vistorias e gera um relatório com todas as
vistorias por período.

**Respostas do Denys (21/12):**
1. A lista agrupa por cliente (a locadora), por obra, por equipamento ou por mês. O Denys troca na tela.
2. O relatório sai só com o resumo ou com o resumo e o relatório completo de cada vistoria. O Denys escolhe na hora.
3. O relatório filtra pelas datas e, se o Denys quiser, por cliente, por obra ou por equipamento.

**Termos:** a vistoria é a inspeção do equipamento (fase 8). O texto da tela diz "vistoria".

### F31-R01 — A aba Vistorias

**Situação:** aceito

**Requisito:** a aba Vistorias de Equipamentos mostra as vistorias do período, agrupadas.

**Como fazer:**
1. Ponha a aba "Vistorias" em Equipamentos, depois de "Calendário".
2. Mostre o período (o mês atual ao abrir) e os filtros: cliente, obra e equipamento.
3. Agrupe por cliente, por obra, por equipamento ou por mês. Mostre a quantidade de vistorias de cada grupo.
4. Em cada vistoria, mostre a data, o código, o equipamento, a obra, o cliente, o RT e os itens.
5. Mostre as pendências que abriram e as que foram corrigidas na vistoria.
6. Ao clicar na vistoria, abra a vistoria (a janela de sempre).
7. Deixe as vistorias arquivadas de fora.

**Como conferir:** os testes `f31_r01_*`.

### F31-R02 — O relatório do período

**Situação:** aceito

**Requisito:** o botão "Relatório do período" gera um PDF com as vistorias do período e dos filtros da tela.

**Como fazer:**
1. Pergunte o tipo: só o resumo, ou o resumo e o relatório completo de cada vistoria.
2. O resumo traz a empresa, o RT, o período, os filtros e os totais.
3. Os totais: vistorias, equipamentos, itens não conformes, pendências abertas e pendências corrigidas.
4. Depois dos totais, o resumo traz uma tabela por grupo, no agrupamento da tela.
5. Com os completos, junte depois do resumo o relatório de cada vistoria, na ordem do resumo.
6. Mostre o PDF na tela, com o botão "Baixar".
7. Sem vistoria no período, diga isso e não gere o PDF.

**Como conferir:** os testes `f31_r02_*` e o PDF aberto na tela.
