# Fase 23 — fontes novas no Raio-X dos leads e da obra

**Situação da fase:** feita
**Início:** 449bae9
**Versões:** Eng CRM 2.51.0 e Eng ERP 1.24.0

**Objetivo:** o Raio-X mostra mais sinais da necessidade da empresa e da obra, só com fontes gratuitas.

**Pedido do Denys (12/12):** a lista de fontes gratuitas mandada no chat, com "adicione isso".

**O que o Raio-X dos leads já usa:** CNO, CNES e equipamentos do CNES, Cadastur, Semad, dívida ativa da PGFN,
CEIS e CNEP, licitações do PNCP, Receita, site, busca e Google Maps.

**Aceite do Denys (13/12):** ele marcou os quatro grupos: obras e diários, planta do prédio, bases por setor, vagas
e setores. A ordem de entrega segue essa lista. Esta fase é a primeira entrega: obras e diários, a planta do prédio e o filtro de condomínios. O resto foi para a fase 24.

**Regra:** cada fonte fica numa base local ou num pedido com limite. A fonte que falha não derruba o Raio-X.

### F23-R01 — Obras públicas federais (Obrasgov.br)

**Situação:** aceito

**Requisito:** o Raio-X do lead mostra as obras públicas federais em que a empresa é executora.

**Como fazer:**
1. Consulte a API aberta do Obrasgov.br pelo CNPJ do fornecedor dos contratos.
2. No Raio-X da obra do ERP, mostre as obras federais em execução na mesma cidade.

### F23-R02 — Diários oficiais municipais (Querido Diário)

**Situação:** aceito

**Requisito:** o Raio-X mostra os diários oficiais que citam a empresa: alvarás, habite-se, licitações e notificações.

**Como fazer:**
1. Consulte a API do Querido Diário pelo CNPJ e pela razão social, até 60 pedidos por minuto.
2. Confira se Juiz de Fora está no Querido Diário. Se não estiver, proponha ler o diário da prefeitura.
   Conferido em 13/12: Juiz de Fora não está no Querido Diário (ver F24-R07).
3. No Raio-X da obra, procure pelo endereço e pelo número do CNO.

### F23-R03 — Contratos ganhos no PNCP

**Situação:** retirado. Motivo: o Raio-X já mostra os itens ganhos no PNCP pelo CNPJ (`dossie/licitacoes.rs`).

**Requisito:** o Raio-X do lead mostra os contratos públicos que a empresa ganhou.

**Como fazer:** use o PNCP que o Radar de Licitações já lê, procurando o CNPJ como fornecedor.

### F23-R04 — Contratos federais (Portal da Transparência)

**Situação:** retirado. Motivo: passou para a fase 24 (F24-R01), a segunda entrega.

### F23-R05 — Atividades poluidoras (CTF do IBAMA)

**Situação:** retirado. Motivo: passou para a fase 24 (F24-R02), a segunda entrega.

### F23-R06 — Escolas privadas (Censo Escolar)

**Situação:** retirado. Motivo: passou para a fase 24 (F24-R03), a segunda entrega.

### F23-R07 — Filtro de condomínios

**Situação:** aceito

**Requisito:** as campanhas filtram os condomínios edilícios da base da Receita.

**Como fazer:** use a natureza jurídica de condomínio edilício como filtro novo.

### F23-R08 — A planta do prédio (OpenStreetMap)

**Situação:** aceito

**Requisito:** o Raio-X mostra a planta do prédio no endereço, com a área do telhado e o tipo de edificação.

**Como fazer:**
1. Consulte o Overpass do OpenStreetMap pelo ponto do endereço.
2. Mostre a área do contorno do prédio em metros quadrados.
3. Use no Raio-X do lead e no Raio-X da obra do ERP.

### F23-R09 — Vagas de emprego que mostram equipamento

**Situação:** retirado. Motivo: passou para a fase 24 (F24-R04), a segunda entrega.

### F23-R10 — O site da empresa pelo Common Crawl

**Situação:** retirado. Motivo: passou para a fase 24 (F24-R05), a segunda entrega.

### F23-R11 — Setores com mais acidentes (RAIS, Caged e CAT)

**Situação:** retirado. Motivo: passou para a fase 24 (F24-R06), a segunda entrega.

### F23-R12 — O diário oficial de Juiz de Fora

**Situação:** retirado. Motivo: passou para a fase 24 (F24-R07), a segunda entrega.
