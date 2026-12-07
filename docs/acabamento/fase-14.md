# Fase 14 — o resumo das pendências e a pendência fora do checklist

**Situação da fase:** em andamento
**Início:** 7caf0bc
**Versões:** Eng ERP 1.16.0 e Eng Campo 1.5.0

**Objetivo:** o relatório fecha com a lista do que ficou pendente.
Na inspeção, o Denys abre uma pendência que o checklist não tem.

**Pedido do Denys (07/12):** o relatório tem de resumir no fim o que ficou como pendência.
Na inspeção, tem de dar para criar uma pendência que não está no checklist, numa categoria.

**Respostas do Denys (07/12):** o resumo é uma lista curta no fim, só com as pendências em aberto.
A pendência nova é um botão na inspeção, com o texto, a categoria, a observação e as fotos.

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| pendência em aberto | A pendência nova desta inspeção ou a que continua de antes. | pendência ativa |
| pendência fora do checklist | A pendência que o Denys escreve na inspeção, sem pergunta do checklist. | pendência avulsa |
| categoria | A seção do checklist onde a pendência entra, ou uma seção nova escrita na hora. | grupo |

### F14-R01 — O resumo das pendências no fim

**Situação:** aceito

**Requisito:** o relatório da inspeção termina com a lista das pendências em aberto.

**Como fazer:**
1. Crie o bloco "Resumo das pendências" no relatório em blocos.
2. Liste numeradas as pendências novas e as que continuam, só com o texto.
3. Na que continua, mostre desde quando está aberta.
4. Sem pendência em aberto, escreva "Nenhuma pendência em aberto."
5. Ponha o bloco antes das assinaturas no relatório padrão e nos modelos prontos.
6. Acrescente o bloco nos modelos já gravados, antes das assinaturas.

**Como conferir:** teste `[F14-R01]` do PDF e de banco, e ponta a ponta `fase14.py`.

### F14-R02 — A pendência fora do checklist

**Situação:** aceito

**Requisito:** na inspeção, o Denys abre uma pendência que o checklist não tem.

**Como fazer:**
1. Na inspeção, dê o botão "Acrescentar pendência".
2. Peça o texto, a categoria, a observação e as fotos.
3. A categoria é uma seção do checklist ou uma categoria nova escrita na hora.
4. A pendência abre com a inspeção, como a de uma pergunta não conforme.
5. A categoria aparece antes do texto, na tela e no relatório.
6. Na inspeção seguinte, ela aparece entre as pendências abertas.

**Como conferir:** teste `[F14-R02]` de banco e do front, e ponta a ponta `fase14.py`.
