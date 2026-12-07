# Plano da fase 13 — o Eng Campo antes de parear

Requisitos em `fase-13.md` (F13-R01 a F13-R03). Este arquivo diz como fazer, em que ordem, e o que já foi feito.

## Etapas

| Etapa | O que | Requisitos | Situação | Commit |
| --- | --- | --- | --- | --- |
| A | ERP: o equipamento do celular com o modelo pronto (o tipo achado ou criado, com o modelo), a inspeção com o modelo do tipo, os modelos prontos em JSON para o celular | F13-R02, F13-R03 | feita | e705567 |
| B | Eng Campo: "Começar sem o computador", os dados locais com os modelos prontos, o tipo pronto no equipamento novo, o envio logo depois de parear | F13-R01 a F13-R03 | feita | e705567 |
| C | Entrega: Eng Campo 1.4.0, ERP 1.15.0, testes, `fase13.py`, instalador e APK | todos | feita | (este commit) |

## Decisões técnicas

- **Nada novo na sincronia**: o que o Denys faz antes de parear já são as mudanças do celular da fase 8 (cliente,
  obra e equipamento novos, ida para a obra, inspeção), com os ids provisórios. No ERP elas esperam em "Vindos do
  celular" e entram com o "Aceitar tudo", como hoje.
- **O tipo pronto tem id negativo no celular** (-101 a -108) e o equipamento novo leva a chave do modelo pronto
  (`modelo_pronto`). Ao aceitar, o ERP usa o tipo cujo modelo veio desse pronto; sem ele, cria o modelo (com a
  marca do pronto) e o tipo, na mesma transação.
- **Os modelos prontos vão ao celular num JSON gerado do Rust** (`app/src/erp/gerado/modelos_prontos.json`, pelo
  mesmo teste que gera os tipos). O celular e o ERP usam as mesmas perguntas.
- **O celular junta os tipos prontos aos dados do ERP** depois de parear: o equipamento feito antes continua com o
  tipo dele até o ERP aceitar.

## Como retomar

Leia `fase-13.md`, este plano e o `LEIA-ME.md` do acabamento. Siga a próxima etapa da tabela.
