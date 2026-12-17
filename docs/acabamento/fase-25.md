# Fase 25 — filtros e faixas na base da Receita e nas obras do CNO

**Situação da fase:** feita (17/12/2026)
**Início:** 8b6751d
**Versões:** Eng CRM 2.53.0

**Objetivo:** levar ao Eng CRM os filtros que o JF Obras ganhou em 17/12 e aplicar a mesma ideia à base de CNPJ.

**Aceite do Denys (17/12):** ele pediu os filtros de m² e de pessoa física ou jurídica nas obras. Para a base de
CNPJ, ele marcou capital social em faixas, porte, idade e filiais. Ele pediu também "tudo da base que possa separar
dados para uma procura ou uma listagem". O Eng CRM não tem validade de uso.

**Regra:** os filtros novos não mudam os filtros que já existem. Campanha antiga abre com o mesmo público.

### F25-R01 — Tamanho e pessoa nas obras do CNO

**Situação:** aceito

**Requisito:** a lista Obras do CNO filtra pela área em m² e pela pessoa responsável, e ordena pela escolha.

**Como fazer:**
1. Guarde as faixas de tamanho em m² na configuração das obras. O padrão é até 500, até 2.000 e acima.
2. Mostre o filtro de tamanho: todas, uma faixa ou os limites digitados.
3. Mostre o filtro de pessoa: jurídica (com CNPJ no CNO), física (sem CNPJ) ou as duas.
4. Mostre a ordem: mais novas, maior área, menor área, início, responsável, jurídica primeiro, física primeiro.

**Como conferir:** os testes `f25_r01_*` e a parte das obras do `fase25.py`.

### F25-R02 — Mais filtros da base da Receita na campanha

**Situação:** aceito

**Requisito:** a campanha nova separa as empresas por mais dados da base da Receita.

**Como fazer:**
1. Acrescente o capital social máximo ao lado do mínimo.
2. Guarde as faixas de capital social nas configurações, como as faixas de m².
3. Acrescente o número de estabelecimentos da empresa: mínimo e máximo.
4. Acrescente a natureza jurídica: limitada, sociedade anônima, individual, cooperativa, associação ou condomínio.
5. Acrescente o bairro e o começo do CEP.

**Como conferir:** os testes `f25_r02_*` e a campanha nova no `fase25.py`.

### F25-R03 — A lista da base da Receita

**Situação:** aceito

**Requisito:** uma tela lista as empresas da base da Receita com os filtros da campanha e a ordem escolhida.

**Como fazer:**
1. Use os mesmos filtros da campanha nova.
2. Mostre o porte, o capital social, a idade, os estabelecimentos e o contato de cada empresa.
3. Ordene pela prioridade, pelo capital, pela idade, pelos estabelecimentos ou pelo nome.
4. Mostre 100 empresas por página.
5. Exporte a lista inteira em CSV.
6. Crie a campanha com os filtros da lista.

**Como conferir:** os testes `f25_r03_*` e a tela Base da Receita no `fase25.py`.
