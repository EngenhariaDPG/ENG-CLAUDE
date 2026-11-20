# Fase 4 — Eng CRM 2.43: acabamento das telas do CRM

**Situação da fase:** feita
**Início:** 0eb48c3
**Entrega:** 20/11/2026, com o ponta a ponta `tools/ponta_a_ponta/fase4.py`
**Versões:** Eng CRM 2.43.0

**Objetivo:** o CRM usa a tela Hoje e o molde de ficha da fase 3. O CRM e o ERP ficam iguais de usar.

**Limites:** esta fase não muda regra de negócio e não mexe na ligação com o Eng ERP.

## Hoje do CRM

### F4-R01 — Uma lista só do que precisa de você

**Situação:** aceito

**Requisito:** a tela Hoje do CRM mostra uma lista só, a mais urgente no alto. Cada linha tem o botão da tela que
resolve.

**Como fazer:**
1. Crie `app/src/modulos/painel/hoje.ts` no molde de `app/src/erp/hoje.ts`.
2. Junte os retornos vencidos, as entradas sem resposta, as respostas de e-mail e as propostas sem retorno.
3. Junte as renovações da carteira.
4. Mostre a lista no lugar dos quadros de hoje.

**Como conferir:** teste do front `[F4-R01]` e o ponta a ponta `fase4.py`.

### F4-R02 — Nenhum número repetido no Hoje

**Situação:** aceito

**Requisito:** cada número aparece uma vez no Hoje do CRM. Hoje "Retornos vencidos" aparece no indicador e no quadro.

**Como fazer:**
1. Tire os indicadores que repetem um item da lista.
2. Mantenha só os números do mês que abrem a lista deles.

**Como conferir:** ponta a ponta `fase4.py` com o código `[F4-R02]`.

### F4-R03 — Sininho e tela inicial no CRM

**Situação:** aceito

**Requisito:** o CRM tem o sininho e a escolha da tela inicial, iguais aos do ERP.

**Como fazer:**
1. Mova o sininho do ERP para `app/src/lib/ui/` e receba a função das pendências.
2. Use o sininho nos dois programas.
3. Crie a página "Tela inicial" nas Configurações do CRM: Hoje, Funil, Empresas ou a última oportunidade aberta.

**Como conferir:** ponta a ponta `fase4.py` com o código `[F4-R03]`.

## Fichas

### F4-R04 — A oportunidade no molde de ficha

**Situação:** aceito

**Requisito:** a oportunidade usa o cabeçalho e a barra de etapas da fase 3. A oportunidade tem as abas Resumo,
Qualificação e visita, Propostas e Atividades.

**Como fazer:**
1. Use `CabecalhoFicha` com o caminho Empresas › empresa › oportunidade.
2. Use `BarraEtapas` com os estágios do funil.
3. Mova a qualificação e o roteiro da visita para a aba deles.
4. Tire as objeções e as perguntas abertas da oportunidade ganha ou perdida.

**Como conferir:** ponta a ponta `fase4.py` com o código `[F4-R04]`.

### F4-R05 — A proposta abre em leitura

**Situação:** aceito

**Requisito:** a proposta enviada abre só para ler. A ação principal muda com a situação.

**Como fazer:**
1. Desligue os campos quando a proposta não é rascunho.
2. Use as ações principais Enviar, Registrar o aceite e Registrar a recusa.

**Como conferir:** ponta a ponta `fase4.py` com o código `[F4-R05]`.

### F4-R06 — Empresa e campanha no molde comum

**Situação:** aceito

**Requisito:** a ficha da empresa e a ficha da campanha usam o cabeçalho da fase 3. O que funciona hoje continua igual.

**Como fazer:**
1. Troque o cabeçalho das duas fichas por `CabecalhoFicha`.
2. Mantenha as abas e as ações que as fichas têm hoje.

**Como conferir:** ponta a ponta `fase4.py` com o código `[F4-R06]`.

## Listas

### F4-R07 — O funil cabe na tela

**Situação:** aceito

**Requisito:** o funil cabe numa tela de 1366 px. As áreas Ganha e Perdida ficam visíveis sem rolar para o lado.

**Como fazer:**
1. Calcule a largura das colunas pela largura da tela.
2. Mostre o próximo passo e a data dele em cada cartão.

**Como conferir:** ponta a ponta `fase4.py` com o código `[F4-R07]`.

### F4-R08 — Os números das listas abrem a lista deles

**Situação:** aceito

**Requisito:** cada número de Entradas e de Resultados abre a lista do número. Um número sem lista sai da tela.

**Como fazer:**
1. Ligue cada indicador ao filtro da lista dele.
2. Tire os indicadores que não têm lista.

**Como conferir:** ponta a ponta `fase4.py` com o código `[F4-R08]`.
