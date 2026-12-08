# Plano da fase 15 — o Eng Campo mais independente: a navegação, os cadastros e as correções

Requisitos: `fase-15.md` (F15-R01 a F15-R05, aceitos em 08/12).

| Etapa | O que | Requisitos | Situação | Commit |
| --- | --- | --- | --- | --- |
| A | ERP: o contato do cliente e a correção dele, o ponto do GPS da obra, a troca do dono do equipamento, a correção da inspeção (pendências e PDF novo) e a cópia do celular com os clientes e as últimas inspeções | F15-R02 a F15-R05 | feita | 60587ef |
| B | Eng Campo: a tela de ícones, Clientes, Obras com o GPS, Equipamentos, Inspeções com a correção | F15-R01 a F15-R05 | feita | fedb0fb |
| C | Entrega: ERP 1.17.0 e Eng Campo 1.6.0, testes, `fase15.py`, instalador e APK | todos | feita | (este commit) |

## Decisões

1. **Tudo continua passando por "Vindos do celular"**: a correção do cliente e a da inspeção são mudanças novas
   (`cliente_editado` e `inspecao_corrigida`); a troca do dono vai na correção do equipamento (`cliente`).
2. **A versão anterior da inspeção fica na auditoria** (o antes e o depois da ação "corrigir") e o PDF anterior fica
   como a revisão de antes do mesmo documento. Nada é apagado.
3. **A correção não mexe nas respostas às pendências de antes** (corrigida, ainda pendente): só nas que a própria
   inspeção abriu. A pendência que abriu e fechou na mesma inspeção some das listas e do PDF.
4. **O celular recebe as três últimas inspeções de cada equipamento**, inteiras e sem as fotos (vão os endereços).
5. **O ponto do GPS mora na obra** (latitude e longitude, migração 0019); o endereço pela internet é do celular
   (OpenStreetMap), e o Denys confere antes de salvar.
