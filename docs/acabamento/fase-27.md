# Fase 27 — o que o relatório de funcionamento mostrou

**Situação da fase:** proposta (esperando o Denys)
**Início:** b58159a
**Versões:** Eng CRM 2.55.0

**Objetivo:** consertar o que o relatório do computador do Denys (18/12, 09:04, sem o teste ao vivo) mostrou. O
código confirmou cada ponto abaixo.

**O que o relatório mostrou:**
- 406 Raio-X em 90 dias e nenhuma consulta de fonte gravada. 405 são de leads da fila.
- O Raio-X do lead (`raio_x::gerar_lead`) não chama o dossiê. Ele não cruza nenhuma base importada.
- O espaço livre do disco não é medido no Windows.
- O supervisor mostra o backup manual de 17/10 como o último backup.
- Os cruzamentos do SIF, da Semad e do RNTRC ficam em atenção sem motivo.

### F27-R01 — As bases importadas no Raio-X do lead

**Situação:** proposto

**Requisito:** o Raio-X do lead cruza o CNPJ com as bases importadas, sem internet.

**Como fazer:**
1. Separe do dossiê o cruzamento com as bases locais: PGFN, SIF, Semad, sanções, RNTRC, Cadastur, CNES, obras, IBAMA
   e escolas.
2. Chame esse cruzamento no Raio-X do lead, na fila e no botão.
3. Grave as evidências e as consultas no Raio-X do lead.

**Como conferir:** teste de banco com um lead cujo CNPJ está na PGFN e no SIF.

### F27-R02 — O espaço livre do disco no Windows

**Situação:** proposto

**Requisito:** o Eng mede o espaço livre do disco no Windows.

**Como fazer:**
1. Tire o prefixo `\\?\` do caminho antes de comparar com o disco.
2. Confira o alerta de disco cheio e a conferência antes da importação da Receita.

**Como conferir:** teste de unidade com um caminho `\\?\C:\...`.

### F27-R03 — O último backup no supervisor

**Situação:** proposto

**Requisito:** o supervisor mostra o backup mais novo, automático ou manual.

**Como fazer:** ordene os backups pela data do nome, não pelo nome.

**Como conferir:** teste de unidade com um backup automático e um manual.

### F27-R04 — O relatório sem alarme falso

**Situação:** proposto

**Requisito:** o relatório não marca atenção num cruzamento parcial esperado.

**Como fazer:**
1. A base da Receita guarda só as empresas ativas. Um cruzamento parcial com outra base é normal.
2. Marque informação quando o cruzamento é maior que zero. Marque falha quando é zero.
3. Troque "fontes de notícia ativas" por "fontes cadastradas". As buscas automáticas não contam.

**Como conferir:** os testes `f26_*` ajustados.

### F27-R05 — O erro da última importação de cada base

**Situação:** proposto

**Requisito:** o relatório mostra o erro da última importação que falhou.

**Como fazer:**
1. Guarde a data e o erro da importação que falhou, por base.
2. Mostre o erro no relatório e na tela das bases públicas.

**Como conferir:** teste de banco com uma importação que falha.
