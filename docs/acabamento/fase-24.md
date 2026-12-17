# Fase 24 — fontes novas, segunda entrega: bases por setor, vagas e setores

**Situação da fase:** feita (17/12/2026)
**Início:** 2d99987
**Versões:** Eng CRM 2.52.0 e Eng ERP 1.25.0

**Objetivo:** o resto da lista de fontes gratuitas do Denys (12/12), depois da primeira entrega (fase 23).

**Aceite do Denys (13/12):** ele marcou os quatro grupos; a fase 23 entregou os dois primeiros e o filtro de
condomínios. Os requisitos abaixo vieram da fase 23 com o mesmo texto (o código antigo fica no título).

**Regra:** cada fonte fica numa base local ou num pedido com limite. A fonte que falha não derruba o Raio-X.

### F24-R01 — Contratos federais (Portal da Transparência)

**Situação:** aceito

**Requisito:** o Raio-X do lead mostra os contratos federais da empresa.

**Como fazer:** use a API do Portal da Transparência com a chave gratuita, guardada nas configurações.

### F24-R02 — Atividades poluidoras (CTF do IBAMA)

**Situação:** aceito

**Requisito:** o Raio-X do lead mostra as atividades da empresa no Cadastro Técnico Federal do IBAMA.

**Como fazer:** baixe o arquivo aberto do IBAMA para a base local, como as outras bases.

### F24-R03 — Escolas privadas (Censo Escolar)

**Situação:** aceito

**Requisito:** o Raio-X do lead mostra a escola privada e a infraestrutura dela, pelo Censo Escolar do INEP.

**Como fazer:** leia os microdados do INEP na base local, pelo CNPJ da escola e da mantenedora.

### F24-R04 — Vagas de emprego que mostram equipamento

**Situação:** aceito

**Requisito:** o Raio-X mostra as vagas da empresa que citam um equipamento, como caldeira, ponte rolante ou munck.

**Como fazer:**
1. Procure pela busca que o CRM já tem (SearXNG). Não raspe sites que proíbem isso nos termos de uso.
2. Ligue cada vaga a um serviço do catálogo.

### F24-R05 — O site da empresa pelo Common Crawl

**Situação:** aceito

**Requisito:** o Raio-X lê o site da empresa pelo índice do Common Crawl quando o site não responde.

### F24-R06 — Setores com mais acidentes (RAIS, Caged e CAT)

**Situação:** aceito

**Requisito:** uma tela mostra os setores do município com mais empregados e mais acidentes de trabalho.

**Como fazer:** leia os dados abertos da RAIS, do Novo Caged e das CAT por CNAE e município.

### F24-R07 — O diário oficial de Juiz de Fora

**Situação:** aceito (Denys, 13/12: "Sim pode fazer isso e continuar")

**Requisito:** o Raio-X procura a empresa e a obra no diário oficial eletrônico da prefeitura de Juiz de Fora.

**Motivo:** Juiz de Fora não está no Querido Diário (conferido em 13/12).

**Como fazer:**
1. Use a busca dos Atos do Governo (Diário Oficial do Município) no site da prefeitura, um pedido por termo.
2. Procure o CNPJ com a máscara e a razão social; na obra do ERP, o número do CNO.
3. Mostre a data, o tipo do ato, o trecho e o link do ato.
