# Fase 16 — o Eng Campo mais independente: o histórico, o laudo e os modelos

**Situação da fase:** em andamento
**Início:** 5a0c7c2
**Versões:** Eng ERP 1.18.0 e Eng Campo 1.7.0

**Objetivo:** o Denys consulta o histórico, emite o laudo e mexe nos modelos sem o computador.

**Pedido do Denys (08/12):** além da fase 15, ele quer no celular os modelos, o laudo e o histórico com os documentos.

**Pedido do Denys (10/12):** na inspeção do mês seguinte, as pendências da última visita aparecem primeiro, para ver se foram resolvidas.

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| histórico | As inspeções, os laudos e os documentos de um equipamento, do mais novo ao mais antigo. | log |
| número provisório | O número do laudo no celular antes de o ERP dar o número definitivo. | rascunho |

### F16-R01 — O histórico e os documentos do equipamento

**Situação:** aceito

**Requisito:** a ficha do equipamento no celular mostra o histórico inteiro e abre os documentos.

**Como fazer:**
1. A cópia do celular leva as inspeções, os laudos e a lista de documentos de cada equipamento.
2. Na ficha, mostre o histórico com a data, o número e a situação de cada item.
3. O PDF desce do ERP na primeira vez que o Denys abre; depois fica no celular.
4. Fora do escritório, o PDF que não desceu diz que abre na próxima sincronia.

**Como conferir:** teste `[F16-R01]` de banco e do front, e ponta a ponta `fase16.py`.

### F16-R02 — O laudo técnico no celular

**Situação:** aceito

**Requisito:** o Denys emite no celular o laudo técnico da inspeção, como no ERP.

**Como fazer:**
1. Na inspeção, dê o botão "Laudo técnico", com a conclusão, o parecer e as recomendações.
2. Comece pela sugestão da inspeção, como no ERP.
3. Gere o PDF no celular com o laudo do modelo, como no ERP.
4. Antes da sincronia, o PDF traz o número provisório.
5. O laudo vai ao ERP como mudança do celular; ao aceitar, o ERP dá o número LAU definitivo.
6. Depois da sincronia, o PDF do celular sai com o número definitivo.

**Como conferir:** teste `[F16-R02]` de banco e do front, e ponta a ponta `fase16.py`.

### F16-R03 — Os modelos de checklist no celular

**Situação:** aceito

**Requisito:** o Denys cria e corrige no celular os modelos de checklist e o relatório deles.

**Como fazer:**
1. Dê o ícone Modelos na tela inicial.
2. Crie o modelo do zero ou de um modelo pronto, com as perguntas, as assinaturas e o relatório.
3. Use no relatório os mesmos blocos e temas do ERP, com a prévia em PDF.
4. Com o modelo novo, crie o tipo de equipamento que o usa.
5. O modelo e o tipo vão ao ERP como mudanças do celular.

**Como conferir:** teste `[F16-R03]` de banco e do front, e ponta a ponta `fase16.py`.

### F16-R04 — As pendências da última visita primeiro

**Situação:** aceito

**Requisito:** a inspeção começa pelas pendências em aberto do equipamento, e cada uma recebe a resposta antes de concluir.

**Como fazer:**
1. Abra a inspeção com a parte "Pendências da última visita", antes do checklist.
2. Mostre todas as pendências em aberto do equipamento, da mais nova para a mais antiga.
3. Em cada uma, mostre o texto, a data em que abriu, a observação e as fotos de quando abriu.
4. Peça "Corrigido" ou "Ainda pendente" em cada uma; o "Concluir" espera todas.
5. No celular, avise quando a última inspeção ainda espera a importação no ERP.
6. Nesse caso, diga que as pendências dela aparecem depois da importação.

**Como conferir:** teste `[F16-R04]` do front e ponta a ponta `fase16.py`.
