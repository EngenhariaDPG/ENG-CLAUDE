# Fase 30 — as obras do CNO como no JF Obras e a empresa da obra

**Situação da fase:** feita (19/12/2026)
**Início:** 151f82d
**Versões:** Eng CRM 2.57.0

**Objetivo:** o Denys pediu três coisas (18/12, 21:53). A tela Obras do CNO deve trazer as mesmas obras do JF
Obras. A lista não pode parar em 1000 obras. A obra de um CNPJ deve mostrar a empresa da base da Receita com o que
o Raio-X mostra.

**O que a investigação mostrou:**
- O CRM guardava só as obras com início nos últimos 24 meses (o padrão do "O que guardar"). O JF Obras guarda
  todas.
- As abas do CRM mostram uma marcação de cada vez. A aba que abre é a das novas.
- A lista do banco tinha `LIMIT 1000`.

### F30-R01 — As mesmas obras do JF Obras

**Situação:** aceito

**Requisito:** a tela Obras do CNO guarda e mostra as mesmas obras que o JF Obras.

**Como fazer:**
1. Mude o padrão dos meses do início para 0 (qualquer início), como no JF Obras.
2. Na configuração gravada com o padrão antigo (24 meses), ponha 0.
3. Ponha a aba "Todas" antes de "Novas", com todas as marcações.

**Como conferir:** os testes `f30_r01_*`. Depois de "Atualizar agora", as duas telas têm a mesma quantidade de obras
para as mesmas cidades e situações.

### F30-R02 — A lista sem o limite de 1000 obras

**Situação:** aceito

**Requisito:** a lista mostra todas as obras, em páginas, com a quantidade total.

**Como fazer:**
1. Mostre 200 obras por página, com "Anterior" e "Próxima", como na Base da Receita.
2. Mostre a quantidade total de obras do filtro.

**Como conferir:** os testes `f30_r02_*`.

### F30-R03 — A empresa da obra, com o Raio-X

**Situação:** aceito

**Requisito:** a obra de um CNPJ mostra a empresa da base da Receita e o Raio-X dela.

**Como fazer:**
1. Na obra com CNPJ, ponha o botão "Ver a empresa".
2. O botão abre a empresa da base da Receita: razão social, porte, capital, abertura, atividades, sócios e contatos.
3. Mostre o Raio-X da empresa com as regras e as bases importadas, sem internet e sem gravar.
4. Ponha o botão "Raio-X completo": ele cadastra a empresa (se ainda não está nas empresas) e abre a ficha dela.
   Na ficha, o Raio-X usa a internet e a IA.
5. Quando o CNPJ não está na base da Receita, diga isso.

**Como conferir:** os testes `f30_r03_*`.
