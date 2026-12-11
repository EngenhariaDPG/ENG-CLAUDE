# Fase 18 — as pendências da obra e as do dono do equipamento

**Situação da fase:** feita
**Início:** 64dbf0e
**Versões:** Eng ERP 1.19.0 e Eng Campo 1.8.0

**Objetivo:** cada pendência diz quem resolve: a obra ou o dono do equipamento (a JF Locações, no caso do Denys).

**Pedido do Denys (11/12):** separar no app do celular as pendências da obra das pendências da JF Locação.

**Respostas do Denys (11/12):**
1. Cada pergunta do modelo traz o responsável padrão; na inspeção, o Denys troca com um toque.
2. O relatório da JF é sempre completo. O da obra é completo ou só a parte dela; isso fica no cadastro da obra.
3. As pendências que já estão abertas ficam do dono do equipamento.

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| responsável | Quem resolve a pendência: a obra ou o dono do equipamento. | culpado, dono da pendência |
| dono do equipamento | O cliente do ERP que é dono do equipamento (a JF Locações). | locadora (no código) |
| relatório da obra | O PDF da inspeção que vai para a obra: completo ou só a parte dela. | relatório parcial |

### F18-R01 — O responsável de cada pendência

**Situação:** aceito

**Requisito:** cada pendência tem o responsável: a obra ou o dono do equipamento.

**Como fazer:**
1. Guarde o responsável em cada pendência; a pendência já aberta fica do dono do equipamento.
2. Na pergunta não conforme, mostre o responsável com o padrão do modelo e troque com um toque.
3. Na pendência fora do checklist, peça o responsável também.
4. Nas pendências da última visita, mostre o responsável e deixe trocar.
5. Mostre o nome do dono do equipamento, por exemplo "JF Locações", e "Obra".
6. Faça o mesmo no ERP e no celular, e na correção da inspeção.

**Como conferir:** teste `[F18-R01]` de banco e do front, e ponta a ponta `fase18.py`.

### F18-R02 — O responsável padrão no modelo de checklist

**Situação:** aceito

**Requisito:** cada pergunta do modelo de checklist diz de quem costuma ser a pendência.

**Como fazer:**
1. No editor de perguntas, dê a escolha "Pendência de": dono do equipamento ou obra.
2. Comece cada pergunta com o dono do equipamento, também nos modelos prontos.
3. Use a escolha do modelo como o padrão na inspeção.

**Como conferir:** teste `[F18-R02]` do modelo e do front.

### F18-R03 — O resumo separado no relatório

**Situação:** aceito

**Requisito:** o relatório completo separa as pendências do dono do equipamento das pendências da obra.

**Como fazer:**
1. No resumo das pendências, faça uma lista para o dono do equipamento e outra para a obra.
2. Dê a cada lista o título com o nome: "Pendências de JF Locações" e "Pendências da obra".
3. Na lista das pendências da inspeção, mostre o responsável de cada uma.

**Como conferir:** teste `[F18-R03]` do PDF.

### F18-R04 — O relatório da obra

**Situação:** aceito

**Requisito:** o cadastro da obra diz se o relatório da obra é completo ou só a parte da obra.

**Como fazer:**
1. No cadastro da obra (ERP e celular), dê a escolha "Relatório da obra": completo ou só a parte da obra.
2. Comece toda obra com o relatório completo.
3. Na parte da obra, mostre só as perguntas e as pendências com a obra como responsável.
4. Com "só a parte da obra", dê na inspeção o botão "Relatório da obra" no ERP e no celular.
5. Mantenha o relatório completo de sempre para o dono do equipamento.

**Como conferir:** teste `[F18-R04]` do PDF, de banco e do front, e ponta a ponta `fase18.py`.
