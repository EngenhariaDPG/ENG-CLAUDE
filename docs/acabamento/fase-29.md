# Fase 29 — o IBAMA, o Querido Diário e o OpenStreetMap

**Situação da fase:** feita (18/12/2026)
**Início:** efab752
**Versões:** Eng CRM 2.56.1

**Objetivo:** consertar as falhas do relatório do Denys (18/12, 21:32). Elas são dos requisitos aceitos F24-R02
(IBAMA) e das fontes do Raio-X da fase 22 (Querido Diário e OpenStreetMap). O conserto devolve o que já foi aceito.

**O que a investigação mostrou no IBAMA:**
- O relatório diz "o nome do site não foi achado". O endereço `dadosabertos.ibama.gov.br` não existe no DNS hoje.
- O portal passou a entregar um zip com um CSV por UF. O Eng lia só o CSV de uma UF.

**O que a investigação mostrou nas fontes do Raio-X:**
- Querido Diário: "error sending request". O cliente das fontes usava o TLS do Rust e não dizia a causa.
- OpenStreetMap: o servidor `overpass.private.coffee` responde uma página de erro com 200. O Eng mostrava "error
  decoding response body" e perdia o erro do primeiro servidor.

### F29-R01 — O IBAMA fora do ar e o zip novo

**Situação:** aceito

**Requisito:** o Eng lê o zip novo do IBAMA e diz quando o portal está fora do ar.

**Como fazer:**
1. Leia o arquivo baixado: o CSV antigo ou o zip com um CSV por UF.
2. Do zip, leia só os CSVs das UFs da Receita, pela UF no nome do arquivo.
3. Quando o DNS não acha o portal, diga que o portal do IBAMA está fora do ar.

**Como conferir:** os testes `f29_r01_*`.

### F29-R02 — O TLS do Windows e a causa do erro nas fontes do Raio-X

**Situação:** aceito

**Requisito:** as fontes do Raio-X usam o TLS do Windows e dizem a causa do erro de rede.

**Como fazer:**
1. No Windows, o cliente das fontes usa o TLS do Windows.
2. O erro de rede diz a causa em português, como nas bases (F28-R02).

**Como conferir:** o teste `f28_r02_erro_explicado` e o relatório do Denys.

### F29-R03 — Os servidores do OpenStreetMap

**Situação:** aceito

**Requisito:** a planta do prédio usa um servidor que responde e mostra o erro de cada servidor.

**Como fazer:**
1. Ponha o espelho `maps.mail.ru` antes do `overpass.private.coffee`.
2. Leia a resposta como texto. Uma página de erro em HTML vira uma frase curta.
3. Junte o erro de cada servidor na mensagem.

**Como conferir:** o teste `f29_r03_resumo_da_pagina_de_erro`.
