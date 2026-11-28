# Fase 9 — o Cadastro Nacional de Obras (CNO)

**Situação da fase:** em andamento
**Início:** 390c21c
**Versões:** Eng CRM 2.47.0, Eng ERP 1.11.0 e Eng Campo 1.2.0

**Objetivo:** o Denys usa o Cadastro Nacional de Obras (CNO) da Receita Federal de dois jeitos. No Eng CRM, ele acha
as obras novas de uma cidade, com a construtora, para prospectar. No Eng ERP, ele sabe quando uma obra com equipamento
para ou acaba.

**Pedido do Denys (28/11):** "Cadastro nacional de obras, quero adicionar esses dados também". Nas escolhas, o Denys
marcou "Achar obras novas" e "Conferir a situação".

**O CNO:** a Receita publica o cadastro inteiro do Brasil como dado aberto: um arquivo `cno.zip` (cerca de 300 MB),
atualizado todo dia útil, na mesma pasta pública da base do CNPJ. Cada obra tem o número do CNO (12 algarismos), a
situação, a data de início, o responsável (CNPJ, nome empresarial e qualificação), o endereço, a área e os CNAEs.

**Limites:**
1. A fonte é só o arquivo aberto da Receita. Nenhuma consulta paga (Serpro) e nenhum login no e-CAC.
2. O Eng CRM guarda só as obras das cidades escolhidas, não o Brasil inteiro.
3. O ERP guarda só a situação das obras que têm o número do CNO.
4. Quando o responsável é pessoa física, o CNO não traz o CPF. O Eng não pede nem guarda o CPF.

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| CNO | O Cadastro Nacional de Obras da Receita, e também o número de uma obra nele. | CEI (o cadastro antigo) |
| situação no CNO | Ativa, suspensa, paralisada, encerrada ou nula, como a Receita escreve. | status |
| responsável | Quem responde pela obra no CNO: o dono da obra, a construtora, o incorporador ou o proprietário do imóvel. | dono (sozinho) |
| obra nova | Uma obra do CNO que o Eng CRM ainda não mostrou para o Denys. | lead (antes do interesse) |

### F9-R01 — Número do CNO na obra

**Situação:** aceito

**Requisito:** a obra do ERP e do Eng Campo tem o número do CNO.

**Como fazer:**
1. Dê o campo "Número do CNO" na ficha da obra, no ERP e no celular.
2. Aceite só 12 algarismos. Mostre como na Receita: `00.000.00000/00`.
3. Recuse o mesmo número em duas obras.

**Como conferir:** teste do ERP `[F9-R01]`.

### F9-R02 — Situação da obra no CNO

**Situação:** aceito

**Requisito:** o ERP confere no CNO a situação das obras que têm o número. O ERP avisa quando a situação muda.

**Como fazer:**
1. Baixe o `cno.zip` da Receita: pela ação "Conferir no CNO" ou sozinho, uma vez por semana.
2. Leia o arquivo sem abrir tudo na memória. Guarde só as linhas das obras com o número do CNO.
3. Grave na obra a situação, a data da situação, o responsável e a data da conferência.
4. Mostre esses dados na ficha da obra.
5. Mostre no Hoje cada obra com equipamento que ficou paralisada, suspensa, encerrada ou nula.
6. Mostre o número que não existe no CNO como "Não encontrado no CNO".
7. Se a Receita não responder, guarde o erro e mostre a data da última conferência que deu certo.

**Como conferir:** teste do ERP `[F9-R02]` com um `cno.zip` de teste e ponta a ponta `fase9.py` com o código `[F9-R02]`.

### F9-R03 — Obras do CNO no Eng CRM

**Situação:** aceito

**Requisito:** o Eng CRM baixa o CNO e guarda as obras das cidades que o Denys escolhe.

**Como fazer:**
1. Dê as escolhas: as cidades (UF e município), as situações e a data de início mínima.
2. Baixe o `cno.zip` em segundo plano, com o progresso e o botão "Parar".
3. Guarde as obras das cidades escolhidas, com o responsável, o endereço, a área e os CNAEs.
4. Marque como obra nova a que aparece pela primeira vez.
5. Atualize as obras que já estão no Eng CRM. Não apague nada: a obra que some do arquivo fica marcada.

**Como conferir:** teste do Eng CRM `[F9-R03]` com um `cno.zip` de teste.

### F9-R04 — Obras novas para prospectar

**Situação:** aceito

**Requisito:** o Eng CRM mostra as obras novas em uma lista. O Denys transforma uma obra em oportunidade.

**Como fazer:**
1. Mostre a lista "Obras do CNO" no grupo Prospectar, com as abas Novas, Com interesse e Descartadas.
2. Mostre em cada obra: a cidade, o endereço, a data de início, a área, a situação e o responsável.
3. Mostre o telefone e o e-mail do responsável quando a base da Receita (CNPJ) do Eng CRM tem a empresa.
4. Dê a ação "Tenho interesse". Ela encontra ou cria a empresa pelo CNPJ e cria a oportunidade "obra (CNO)".
5. Dê a ação "Descartar", com o motivo, e a ação "Reabrir".
6. Mostre no Hoje do Eng CRM quantas obras novas chegaram.

**Como conferir:** teste do Eng CRM `[F9-R04]` e ponta a ponta `fase9.py` com o código `[F9-R04]`.
