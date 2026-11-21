# Fase 7 — instaladores e primeira abertura

**Situação da fase:** feita
**Início:** 1d96a57
**Entrega:** 21/11/2026, com `tools/ponta_a_ponta/instaladores.py --wine` (as fotos de cada página) e `fase7.py`
**Versões:** Eng CRM 2.46.0, Eng ERP 1.8.0 e Financeiro 1.6.0

**Objetivo:** os três instaladores têm a mesma aparência e textos curtos. A primeira abertura tem um assistente.

**Limites:** os três instaladores continuam separados (decisão do Denys em 16/11). A identidade de cada produto não
muda (ADR 0011 e ADR 0040).

### F7-R01 — A mesma aparência nos três instaladores

**Situação:** aceito

**Requisito:** os três instaladores usam imagens do mesmo desenho, com o cubo da marca e a cor de cada programa.

**Como fazer:**
1. Gere as imagens com `erp/instalador/gerar_imagens.py` para os três.
2. Use os tamanhos que o NSIS pede: 164 × 314 e 150 × 57.

**Como conferir:** teste `[F7-R01]` que lê o tamanho e a cor das imagens.

### F7-R02 — O nome certo em todo lugar

**Situação:** aceito

**Requisito:** os instaladores usam os nomes Eng CRM, Eng ERP e Eng ERP Financeiro.

**Como fazer:**
1. Procure os nomes antigos nos três arquivos `.nsi`.
2. Troque cada nome antigo pelo nome certo.

**Como conferir:** teste `[F7-R02]` que procura os nomes antigos nos arquivos `.nsi`.

### F7-R03 — Textos curtos e progresso legível

**Situação:** aceito

**Requisito:** a boas-vindas tem no máximo três linhas. O progresso mostra o nome e o número de cada etapa.

**Como fazer:**
1. Escreva a boas-vindas com no máximo três linhas.
2. Mostre cada etapa como "Baixando o banco de dados, 2 de 4".

**Como conferir:** instalação no Wine com a foto das páginas e o código `[F7-R03]`.

### F7-R04 — O fim da instalação e a desinstalação

**Situação:** aceito

**Requisito:** o fim da instalação tem "Abrir o programa" marcado. A desinstalação diz o que acontece com os dados e
onde eles ficam.

**Como fazer:**
1. Marque "Abrir o programa" na última página.
2. Escreva na desinstalação a pasta dos dados e o que fica nela.

**Como conferir:** instalação e desinstalação no Wine com o código `[F7-R04]`.

### F7-R05 — Assistente da primeira abertura no ERP

**Situação:** aceito

**Requisito:** a primeira abertura do ERP abre um assistente. O assistente pede a empresa, o custo da hora, o
catálogo, os clientes e a tela inicial.

**Como fazer:**
1. Use os dados do Eng CRM na empresa, quando a integração está ligada.
2. Ofereça o catálogo a partir dos modelos.
3. Deixe pular o assistente e refazer pela engrenagem.

**Como conferir:** ponta a ponta `fase7.py` com o código `[F7-R05]`.

### F7-R06 — Assistente da primeira abertura no CRM

**Situação:** aceito

**Requisito:** a primeira abertura do CRM abre um assistente. O assistente pede o escritório, o catálogo, o e-mail e
a IA local. O e-mail e a IA local são opcionais.

**Como fazer:**
1. Use o molde do assistente do ERP.
2. Deixe pular o assistente e refazer pela engrenagem.

**Como conferir:** ponta a ponta `fase7.py` com o código `[F7-R06]`.

### F7-R07 — Tela de abertura igual nos dois

**Situação:** aceito

**Requisito:** a tela de abertura mostra o nome do programa e a etapa em que está, igual nos dois programas.

**Como fazer:**
1. Use o componente `Abertura` nos dois programas.
2. Mostre a etapa com o mesmo texto nos dois.

**Como conferir:** teste do front `[F7-R07]`.
