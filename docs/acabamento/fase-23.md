# Fase 23 — fontes novas no Raio-X dos leads e da obra

**Situação da fase:** proposta
**Início:** 449bae9
**Versões:** a definir

**Objetivo:** o Raio-X mostra mais sinais da necessidade da empresa e da obra, só com fontes gratuitas.

**Pedido do Denys (12/12):** a lista de fontes gratuitas mandada no chat, com "adicione isso".

**O que o Raio-X dos leads já usa:** CNO, CNES e equipamentos do CNES, Cadastur, Semad, dívida ativa da PGFN,
CEIS e CNEP, licitações do PNCP, Receita, site, busca e Google Maps.

**Regra:** cada fonte fica numa base local ou num pedido com limite. A fonte que falha não derruba o Raio-X.

### F23-R01 — Obras públicas federais (Obrasgov.br)

**Situação:** proposto

**Requisito:** o Raio-X do lead mostra as obras públicas federais em que a empresa é executora.

**Como fazer:**
1. Consulte a API do Obrasgov.br pelo CNPJ.
2. No Raio-X da obra do ERP, mostre a obra federal no mesmo município, quando houver.

### F23-R02 — Diários oficiais municipais (Querido Diário)

**Situação:** proposto

**Requisito:** o Raio-X mostra os diários oficiais que citam a empresa: alvarás, habite-se, licitações e notificações.

**Como fazer:**
1. Consulte a API do Querido Diário pelo CNPJ e pela razão social, até 60 pedidos por minuto.
2. Confira se Juiz de Fora está no Querido Diário. Se não estiver, proponha ler o diário da prefeitura.
3. No Raio-X da obra, procure pelo endereço e pelo número do CNO.

### F23-R03 — Contratos ganhos no PNCP

**Situação:** proposto

**Requisito:** o Raio-X do lead mostra os contratos públicos que a empresa ganhou.

**Como fazer:** use o PNCP que o Radar de Licitações já lê, procurando o CNPJ como fornecedor.

### F23-R04 — Contratos federais (Portal da Transparência)

**Situação:** proposto

**Requisito:** o Raio-X do lead mostra os contratos federais da empresa.

**Como fazer:** use a API do Portal da Transparência com a chave gratuita, guardada nas configurações.

### F23-R05 — Atividades poluidoras (CTF do IBAMA)

**Situação:** proposto

**Requisito:** o Raio-X do lead mostra as atividades da empresa no Cadastro Técnico Federal do IBAMA.

**Como fazer:** baixe o arquivo aberto do IBAMA para a base local, como as outras bases.

### F23-R06 — Escolas privadas (Censo Escolar)

**Situação:** proposto

**Requisito:** o Raio-X do lead mostra a escola privada e a infraestrutura dela, pelo Censo Escolar do INEP.

**Como fazer:** leia os microdados do INEP na base local, pelo CNPJ da escola e da mantenedora.

### F23-R07 — Filtro de condomínios

**Situação:** proposto

**Requisito:** as campanhas filtram os condomínios edilícios da base da Receita.

**Como fazer:** use a natureza jurídica de condomínio edilício como filtro novo.

### F23-R08 — A planta do prédio (OpenStreetMap)

**Situação:** proposto

**Requisito:** o Raio-X mostra a planta do prédio no endereço, com a área do telhado e o tipo de edificação.

**Como fazer:**
1. Consulte o Overpass do OpenStreetMap pelo ponto do endereço.
2. Mostre a área do contorno do prédio em metros quadrados.
3. Use no Raio-X do lead e no Raio-X da obra do ERP.

### F23-R09 — Vagas de emprego que mostram equipamento

**Situação:** proposto

**Requisito:** o Raio-X mostra as vagas da empresa que citam um equipamento, como caldeira, ponte rolante ou munck.

**Como fazer:**
1. Procure pela busca que o CRM já tem (SearXNG). Não raspe sites que proíbem isso nos termos de uso.
2. Ligue cada vaga a um serviço do catálogo.

### F23-R10 — O site da empresa pelo Common Crawl

**Situação:** proposto

**Requisito:** o Raio-X lê o site da empresa pelo índice do Common Crawl quando o site não responde.

### F23-R11 — Setores com mais acidentes (RAIS, Caged e CAT)

**Situação:** proposto

**Requisito:** uma tela mostra os setores do município com mais empregados e mais acidentes de trabalho.

**Como fazer:** leia os dados abertos da RAIS, do Novo Caged e das CAT por CNAE e município.
