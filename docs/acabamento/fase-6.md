# Fase 6 — o visual dos dois programas

**Situação da fase:** feita
**Início:** c0f0226
**Entrega:** 21/11/2026, com a revisão `tools/ponta_a_ponta/revisao.py` sem nada a apontar e o ponta a ponta `fase6.py`
**Versões:** Eng CRM 2.45.0, Eng ERP 1.7.0 e Financeiro 1.5.0

**Objetivo:** quem aprendeu uma tela sabe usar todas. Regras escritas uma vez e conferidas por uma ferramenta.

**Limites:** esta fase só muda a aparência e a posição das coisas nas telas.

### F6-R01 — Cores de situação únicas

**Situação:** aceito

**Requisito:** as situações usam cinco cores nos dois programas: cinza para rascunho, azul para em andamento,
amarelo para atenção, vermelho para atrasado e verde para concluído.

**Como fazer:**
1. Escreva as cinco cores em `app/src/lib/situacao.ts`.
2. Troque as cores de cada lista de situações pelas cinco cores.
3. Use as mesmas cores nas etiquetas, nos pontos e nos mapas.

**Como conferir:** teste do front `[F6-R01]` que lê todas as listas de situações.

### F6-R02 — Molde de lista

**Situação:** aceito

**Requisito:** toda lista tem o título com uma linha de explicação, a busca à esquerda, as abas de filtro com a
contagem e uma só ação principal à direita. A linha inteira abre a ficha.

**Como fazer:**
1. Crie `app/src/lib/ui/lista/MoldeLista.svelte`.
2. Passe as listas dos dois programas para o molde.

**Como conferir:** a revisão automática das telas com o código `[F6-R02]`.

### F6-R03 — Tamanhos fixos de texto

**Situação:** aceito

**Requisito:** os dois programas usam quatro tamanhos de texto: título de página, título de cartão, texto e legenda.

**Como fazer:**
1. Escreva os quatro tamanhos como classes em `app/src/app.css`.
2. Troque os tamanhos soltos das telas pelas quatro classes.

**Como conferir:** a revisão automática das telas com o código `[F6-R03]`.

### F6-R04 — Criar numa janela curta

**Situação:** aceito

**Requisito:** criar uma coisa nova abre uma janela só com os campos mínimos. O resto se completa na ficha.

**Como fazer:**
1. Use `FormModal` do kit para criar cliente, projeto, orçamento, contrato e OS.
2. Abra a ficha da coisa nova depois de salvar.

**Como conferir:** ponta a ponta `fase6.py` com o código `[F6-R04]`.

### F6-R05 — Claro e escuro revisados

**Situação:** aceito

**Requisito:** todas as telas ficam legíveis no modo claro e no modo escuro, a 1366 px e a 1920 px.

**Como fazer:**
1. Rode a revisão automática nos dois modos e nas duas larguras.
2. Corrija cada tela que a revisão aponta.

**Como conferir:** a revisão automática com o código `[F6-R05]`, sem nada a apontar.

### F6-R06 — A revisão automática confere as regras

**Situação:** aceito

**Requisito:** a revisão automática aponta cor fora das cinco, tamanho de texto fora dos quatro e mais de uma ação
principal na tela.

**Como fazer:**
1. Acrescente as três verificações a `tools/ponta_a_ponta/revisao.py`.
2. Rode a revisão nos dois programas.

**Como conferir:** a própria revisão, com o código `[F6-R06]`.

### F6-R07 — Ícones da mesma família

**Situação:** aceito

**Requisito:** os dois programas usam ícones do mesmo desenho, com o logotipo de cada programa na barra do topo.

**Como fazer:**
1. Compare os ícones dos dois programas.
2. Troque os ícones de desenho diferente.

**Como conferir:** teste do front `[F6-R07]` que compara as listas de ícones.
