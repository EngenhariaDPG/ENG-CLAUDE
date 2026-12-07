# Plano da fase 14 — o resumo das pendências e a pendência fora do checklist

Requisitos: `fase-14.md` (F14-R01 e F14-R02, aceitos em 07/12).

| Etapa | O que | Requisitos | Situação | Commit |
| --- | --- | --- | --- | --- |
| A | O bloco "Resumo das pendências" no PDF, nos layouts padrão e prontos, e a migração dos modelos gravados | F14-R01 | feita | (este commit) |
| B | A pendência fora do checklist: `NovaInspecao.fora_do_checklist`, a abertura no ERP, a tela da inspeção e o PDF do celular | F14-R02 | feita | (este commit) |
| C | Entrega: ERP 1.16.0 e Eng Campo 1.5.0, testes, `fase14.py`, instalador e APK | todos | a fazer | — |

## Decisões

1. **O resumo é um bloco**: o Denys pode mudar de lugar ou tirar no editor do modelo, como os outros.
2. **Os modelos gravados ganham o bloco** por migração (0018), antes das assinaturas; o resto não muda.
3. **A categoria vai no texto da pendência** ("Categoria: texto"): aparece igual no ERP, no PDF e no laudo, sem coluna nova.
4. **O id do item da pendência fora do checklist** começa por "fora-": nunca bate com uma pergunta do checklist.
