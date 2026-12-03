# Plano da fase 12 — o laudo técnico da inspeção

Requisitos em `fase-12.md` (F12-R01 a F12-R04). Este arquivo diz como fazer, em que ordem, e o que já foi feito.

## Etapas

| Etapa | O que | Requisitos | Situação | Commit |
| --- | --- | --- | --- | --- |
| A | `inspecao-base`: a conclusão (apto, apto com restrição, inapto), a sugestão pela inspeção, o bloco "Conclusão", o laudo padrão, o laudo no modelo, a prévia com a conclusão de exemplo | F12-R02, F12-R03 | feita | de9fc46 |
| B | ERP: a tabela do laudo, o número LAU, os comandos (sugerir, prévia, emitir), o PDF nos documentos do cliente com revisão, os dados do relatório montados de novo a partir da inspeção gravada | F12-R01, F12-R03 | feita | de9fc46 |
| C | ERP, telas: "Fazer o laudo" na inspeção, a tela do laudo com a prévia, o laudo na ficha do modelo e na ficha do equipamento | F12-R01, F12-R02, F12-R04 | feita | f20db62 |
| D | Entrega: ERP 1.14.0, testes (452 no workspace), `fase12.py`, `fase11.py`, `fase8.py`, `revisao.py erp`, instalador | todos | feita | PENDENTE |

## Decisões técnicas

- **O laudo é mais um relatório de blocos**: o mesmo desenhador da fase 11, com o bloco "Conclusão" e as variáveis
  `{laudo}`, `{conclusao}` e `{norma}`. O modelo de checklist guarda o laudo ao lado do relatório; o modelo antigo
  ganha o laudo padrão.
- **O bloco "Conclusão" é só do laudo.** O relatório da inspeção vai para o Eng Campo 1.3, que não conhece o bloco:
  o modelo com a conclusão no relatório é recusado. Assim o celular não precisa de versão nova nesta fase.
- **O laudo nasce ao emitir.** Antes disso a tela guarda a conclusão, o parecer e as recomendações e mostra a prévia.
  Emitir de novo atualiza o laudo e cria a revisão nova do mesmo documento do cliente. Nada é apagado.
- **Os dados do laudo vêm da inspeção gravada** (as respostas, as pendências e as assinaturas dela) e do cadastro de
  hoje (a obra, o equipamento e o RT).

## Como retomar

Leia `fase-12.md`, este plano e o `LEIA-ME.md` do acabamento. Siga a próxima etapa da tabela.
