# Plano da fase 16 — o Eng Campo mais independente: o histórico, o laudo e os modelos

Requisitos: `fase-16.md` (F16-R01 a F16-R03 aceitos em 08/12; F16-R04 pedido em 10/12).

| Etapa | O que | Requisitos | Situação | Commit |
| --- | --- | --- | --- | --- |
| A | As pendências da última visita primeiro, com a resposta obrigatória (a tela da inspeção, no ERP e no celular) | F16-R04 | feito | este commit |
| B | ERP: a cópia do celular com o histórico, os laudos, todos os modelos e os temas; as mudanças `laudo`, `modelo_novo`, `modelo_editado` e `tipo_novo` | F16-R01 a F16-R03 | feito | este commit |
| C | Eng Campo: o histórico na ficha do equipamento e os PDFs que descem do ERP na primeira vez | F16-R01 | feito | este commit |
| D | Eng Campo: o laudo técnico da inspeção, com o PDF no celular e o número provisório | F16-R02 | feito | este commit |
| E | Eng Campo: o ícone Modelos, o editor de perguntas, assinaturas e relatório, a prévia e o tipo novo | F16-R03 | feito | este commit |
| F | Entrega: ERP 1.18.0 e Eng Campo 1.7.0, testes, `fase16.py`, instalador e APK | todos | feito | este commit |

## Decisões

1. **Tudo o que o celular cria passa por "Vindos do celular"**, como nas fases 8, 13 e 15: o laudo, o modelo, a
   correção do modelo e o tipo novo são mudanças novas.
2. **O número do laudo é do ERP**: no celular, o PDF sai com "número provisório" até o ERP aceitar; depois da
   sincronia, sai com o LAU definitivo. Emitir de novo no celular faz a revisão nova, como no ERP.
3. **Os PDFs do histórico descem sob pedido** (`GET /campo/arquivo/{revisão}`, que já existe) e ficam guardados com
   a chave `doc-<revisão>`, à parte dos arquivos do equipamento (que a sincronia apaga quando saem do ERP).
4. **O editor de modelos do celular é o mesmo do ERP** (`EditorPerguntas`, `EditorRelatorio`). No celular, ele usa
   os temas e as imagens que vieram do ERP: guardar tema novo e subir imagem nova ficam só no ERP.
5. **A prévia do modelo no celular é feita no próprio aparelho** (o mesmo gerador de PDF e os dados de exemplo do ERP).
6. **As pendências da última visita são todas as abertas do equipamento** (a da última visita e as de antes que
   continuam), e cada uma pede "Corrigido" ou "Ainda pendente" antes de concluir.
