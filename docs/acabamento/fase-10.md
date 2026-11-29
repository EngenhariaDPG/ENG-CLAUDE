# Fase 10 — mais bases públicas: prospectar e conferir

**Situação da fase:** em andamento
**Início:** 71b18a2
**Versões:** Eng CRM 2.48.0 e Eng ERP 1.12.0

**Objetivo:** o Denys acha mais clientes de engenharia mecânica e confere a empresa antes de fechar. O Eng CRM ganha
quatro bases públicas novas e usa o CNO no Raio-X. O Eng ERP ganha os preços de referência do SINAPI no orçamento.

**Pedido do Denys (28/11 e 29/11):** "Adicione então aquelas 3 bases no CRM". Na escolha, o Denys marcou "As cinco
juntas". Depois: "Quero a base de obras também" e "Cadastro nacional de obras".

**As bases:**

| Base | Quem publica | O que diz | Serviço |
| --- | --- | --- | --- |
| CEIS e CNEP | CGU (Portal da Transparência) | A empresa está proibida de contratar com o governo ou foi punida. | Conferir antes de fechar |
| RNTRC | ANTT | A empresa é transportadora de carga registrada. | Rigging, munck, guindaste, NR-11 e NR-12 |
| Cadastur | Ministério do Turismo | O hotel, a pousada ou o albergue tem cadastro de turismo. | PMOC e ar-condicionado |
| CNES (equipamentos) | Ministério da Saúde | O estabelecimento de saúde tem ar-condicionado central, gerador ou usina de oxigênio. | PMOC, NR-13, gases medicinais |
| CNO (já no Eng CRM 2.47) | Receita Federal | A empresa é responsável por obras ativas nas cidades escolhidas. | Obra, elevador, PMOC, NR-35 |
| SINAPI | Caixa | O preço de referência de cada insumo e composição, por UF. | Orçamento do Eng ERP |

**Limites:**
1. A fonte é só o arquivo aberto de cada órgão. Nenhuma consulta paga e nenhum login.
2. O Eng guarda as bases como cópia local, refeita a cada importação, como a base da Receita.
3. O Eng guarda só pessoa jurídica (CNPJ). O CPF de autônomo e de pessoa física fica de fora.
4. O SINAPI entra pelo arquivo que o Denys baixa no site da Caixa, que recusa programas.

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| base pública | Uma cópia local de dado aberto do governo, cruzada pelo CNPJ. | integração |
| empresa punida | A empresa no CEIS ou no CNEP com a sanção em vigor. | inidônea (sozinho) |
| preço SINAPI | O preço de referência da Caixa para um insumo ou uma composição, numa UF e num mês. | tabela (sozinho) |

### F10-R01 — Empresa punida (CEIS e CNEP)

**Situação:** aceito

**Requisito:** o Eng CRM avisa quando a empresa está no CEIS ou no CNEP com a sanção em vigor.

**Como fazer:**
1. Dê a base "Empresas punidas (CEIS e CNEP)" na lista de bases públicas das Configurações.
2. Baixe o arquivo do dia no Portal da Transparência. Se ele não existir, use o arquivo dos dias anteriores.
3. Guarde a sanção com o CNPJ, a categoria, o órgão, as datas e o cadastro de origem.
4. Mostre o aviso em vermelho na ficha da empresa quando a sanção está em vigor.
5. Mostre a sanção no Raio-X da empresa.

**Como conferir:** teste do Eng CRM `[F10-R01]` com um arquivo de exemplo e ponta a ponta `fase10.py`.

### F10-R02 — Transportadoras de carga (RNTRC)

**Situação:** aceito

**Requisito:** o Eng CRM mostra quando a empresa é transportadora de carga registrada na ANTT.

**Como fazer:**
1. Dê a base "Transportadoras de carga (RNTRC)" na lista de bases públicas.
2. Baixe o arquivo mais novo do portal de dados abertos da ANTT.
3. Guarde o registro com o CNPJ, o número, a categoria, a situação e o município.
4. Mostre o registro no Raio-X da empresa, com o serviço de rigging.

**Como conferir:** teste do Eng CRM `[F10-R02]` com um arquivo de exemplo.

### F10-R03 — Hotéis e pousadas (Cadastur)

**Situação:** aceito

**Requisito:** o Eng CRM mostra quando a empresa é um meio de hospedagem do Cadastur.

**Como fazer:**
1. Dê a base "Hotéis e pousadas (Cadastur)" na lista de bases públicas.
2. Baixe a planilha mais nova do portal de dados abertos do Turismo.
3. Guarde o cadastro com o CNPJ, o tipo, o município e o contato.
4. Mostre o cadastro no Raio-X da empresa, com o serviço de PMOC.

**Como conferir:** teste do Eng CRM `[F10-R03]` com uma planilha de exemplo.

### F10-R04 — Equipamentos dos estabelecimentos de saúde (CNES)

**Situação:** aceito

**Requisito:** o Eng CRM mostra os equipamentos de infraestrutura de cada estabelecimento de saúde.

**Como fazer:**
1. Dê a base "Equipamentos de saúde (CNES)" na lista de bases públicas.
2. Baixe a base mensal do CNES e leia só os estabelecimentos e os equipamentos.
3. Guarde só os estabelecimentos das UFs da base da Receita.
4. Guarde o ar-condicionado central, o gerador, a usina de oxigênio e os outros equipamentos de engenharia.
5. Mostre os equipamentos no Raio-X da empresa, com a quantidade.

**Como conferir:** teste do Eng CRM `[F10-R04]` com uma base de exemplo.

### F10-R05 — Campanha pelas bases públicas

**Situação:** aceito

**Requisito:** a campanha escolhe as empresas que estão numa base pública.

**Como fazer:**
1. Dê o filtro "Está na base" no público da campanha: SIF, RNTRC, Cadastur, CNES com equipamento e CNO.
2. Cruze a base da Receita com a base escolhida pelo CNPJ.
3. Tire do público as empresas punidas (CEIS e CNEP), com a opção de manter.

**Como conferir:** teste do Eng CRM `[F10-R05]`.

### F10-R06 — Obras da Prefeitura de Juiz de Fora

**Situação:** retirado

**Motivo:** o Denys disse que a base de obras é o Cadastro Nacional de Obras (29/11). O F10-R08 entra no lugar.

**Requisito:** o Eng CRM mostra as certidões e os projetos aprovados da Prefeitura de Juiz de Fora.

**Como conferir:** nada a conferir.

### F10-R07 — Preços SINAPI no orçamento do Eng ERP

**Situação:** aceito

**Requisito:** o Eng ERP usa o preço SINAPI na composição do serviço e do orçamento.

**Como fazer:**
1. Dê a ação "Importar o SINAPI" no Catálogo, com o arquivo da Caixa (planilha ou zip).
2. Leia os insumos e as composições, desonerados e não desonerados, de todas as UFs.
3. Dê a busca pelo código ou pela descrição, com a UF e a desoneração escolhidas.
4. Dê a ação "Buscar no SINAPI" na composição do serviço e do item do orçamento.
5. Escreva na linha da composição o código, a descrição, a unidade e o preço SINAPI.
6. Mostre o mês de referência do preço na linha.

**Como conferir:** teste do ERP `[F10-R07]` com uma planilha de exemplo e ponta a ponta `fase10.py`.

### F10-R08 — Obras do CNO no Raio-X e na campanha

**Situação:** aceito

**Requisito:** o Raio-X e a campanha usam as obras do CNO que o Eng CRM já guarda.

**Como fazer:**
1. Mostre no Raio-X as obras do CNO em que a empresa é a responsável.
2. Mostre o nome, a situação, o início e a área de cada obra.
3. Dê o CNO no filtro "Está na base" da campanha: só as empresas com obra ativa.

**Como conferir:** teste do Eng CRM `[F10-R08]`.
