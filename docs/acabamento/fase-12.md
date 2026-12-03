# Fase 12 — o laudo técnico da inspeção

**Situação da fase:** em andamento
**Início:** 4cfcad1
**Versões:** Eng ERP 1.14.0

**Objetivo:** o Denys emite o laudo técnico de cada equipamento a partir da inspeção, com a conclusão dele.
O laudo sai do modelo de checklist, com os blocos e o tema que o Denys escolher.

**Pedido do Denys (03/12):** o laudo técnico completo, gerado a partir da inspeção, com o modelo que ele edita.

**Escolhas do Denys (03/12):**
1. O laudo sai de uma inspeção concluída, com o checklist, as medições, as fotos e as pendências.
2. Cada laudo é de um equipamento e tem o número próprio.
3. A conclusão é apto, apto com restrição ou inapto, com o parecer e as recomendações do Denys.
4. O laudo é feito só no ERP, e o celular continua com a inspeção.

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| laudo | O documento técnico com a conclusão do responsável técnico sobre um equipamento. | atestado |
| conclusão | A situação do equipamento no laudo: apto, apto com restrição ou inapto. | resultado |
| parecer | O texto do responsável técnico que explica a conclusão. | comentário |
| recomendação | Uma ação que o laudo pede ao cliente. | sugestão |

### F12-R01 — O laudo da inspeção

**Situação:** aceito

**Requisito:** a inspeção concluída gera o laudo técnico do equipamento.

**Como fazer:**
1. Na inspeção concluída, dê a ação "Fazer o laudo".
2. Dê a conclusão em três situações: apto, apto com restrição e inapto.
3. Dê o parecer e as recomendações em texto.
4. Dê o número do laudo no formato LAU-ano-sequência.
5. Ao emitir, guarde o PDF nos documentos do cliente, como o relatório da inspeção.
6. Emitir de novo gera uma revisão nova do documento. Nada é apagado.
7. Cada inspeção tem no máximo um laudo.

**Como conferir:** teste `[F12-R01]` de banco e ponta a ponta `fase12.py`.

### F12-R02 — O modelo do laudo

**Situação:** aceito

**Requisito:** o modelo de checklist guarda o modelo do laudo, com os blocos e o tema.

**Como fazer:**
1. Na ficha do modelo de checklist, dê a parte "Laudo técnico".
2. Monte o laudo com os mesmos blocos do relatório e com o tema.
3. Dê o bloco "Conclusão", com a situação, o parecer e as recomendações.
4. Dê as variáveis do laudo: {laudo}, {conclusao} e {norma}.
5. Sem modelo, use o laudo padrão.
6. Dê a prévia do laudo em PDF, com dados de exemplo.

**Como conferir:** teste `[F12-R02]` do desenho do PDF.

### F12-R03 — A conclusão sugerida

**Situação:** aceito

**Requisito:** o laudo novo começa com a conclusão e as recomendações sugeridas pela inspeção.

**Como fazer:**
1. Sem pendência aberta, sugira "apto".
2. Com pendência aberta, sugira "apto com restrição".
3. Ponha cada pendência aberta como uma recomendação.
4. O Denys muda a sugestão antes de emitir.

**Como conferir:** teste `[F12-R03]` das regras da sugestão.

### F12-R04 — O laudo na ficha do equipamento

**Situação:** aceito

**Requisito:** a ficha do equipamento mostra o laudo de cada inspeção.

**Como fazer:**
1. Na lista das inspeções, mostre o número do laudo e a conclusão.
2. Dê a ação de abrir o laudo e o PDF dele.
3. Mostre a conclusão do último laudo no alto da ficha.

**Como conferir:** ponta a ponta `fase12.py`.
