# Fase 26 — relatório de funcionamento

**Situação da fase:** feita (18/12/2026)
**Início:** 522d570
**Versões:** Eng CRM 2.54.0

**Objetivo:** o Eng CRM instalado gera um relatório do que funciona e do que não funciona. O Denys manda o arquivo
para o Claude. O relatório mostra as bases, os cruzamentos e as integrações, com números. Ele é a base da lapidação
final.

**Aceite do Denys (17/12, 21:23):** "algumas das bases de dados não estão funcionando". Ele pediu um relatório do
software instalado no computador. O relatório confere as correlações, as bases e as integrações. Se o relatório não
existe com tudo o que dá para avaliar, uma versão nova do software gera o relatório.

**O que já existe:** o pacote de diagnóstico (Configurações › Sistema) leva a versão, a configuração sem senhas e os
logs. Ele não confere as bases, os cruzamentos nem as fontes.

**Regras:**
- O relatório não leva dado de cliente: só contagens, datas, porcentagens e mensagens de erro.
- O relatório não leva senha nem chave: só "configurada" ou "falta".

**Regras do teste e dos estados:**
- O teste ao vivo não grava Raio-X, lead nem empresa. O cache do CNES pode receber o município testado.
- Cada item tem um estado: ok, atenção, falha ou informação. Cada falha diz o motivo.

### F26-R01 — O relatório de funcionamento

**Situação:** aceito

**Requisito:** o Eng CRM gera o relatório de funcionamento num arquivo de texto e mostra o resultado na tela.

**Como fazer:**
1. Ponha a tela "Relatório de funcionamento" na paleta e um atalho em Configurações › Sistema.
2. Gere o relatório em segundo plano, com o progresso na tela.
3. Grave o arquivo `relatorio-funcionamento-AAAAMMDD-HHMM.md` na pasta de diagnóstico.
4. Mostre as seções e os itens com a cor do estado. Mostre primeiro a contagem de falhas e de atenções.
5. Mostre o caminho do arquivo e um botão para abrir a pasta.

**Como conferir:** os testes `f26_r01_*` e a tela no `fase26.py`.

### F26-R02 — O programa e o computador

**Situação:** aceito

**Requisito:** o relatório mostra a situação do programa, do banco e das peças de apoio.

**Como fazer:**
1. Mostre a versão, o sistema, o banco (embutido ou conexão) e o tamanho do banco.
2. Mostre as peças do supervisor: banco, fila, IA, navegador, backup, agenda e Receita.
3. Mostre o espaço livre no disco da pasta de dados.
4. Mostre as integrações configuradas: e-mail, chave do Google Maps, chave do Portal da Transparência e mapas.
5. Mostre só se a chave existe. Nunca mostre a chave.

**Como conferir:** os testes `f26_r02_*`.

### F26-R03 — As bases locais

**Situação:** aceito

**Requisito:** o relatório mostra cada base guardada no computador, com os registros, a data e a idade.

**Como fazer:**
1. Mostre a base da Receita por UF: o mês, os estabelecimentos e a data da importação.
2. Mostre as obras do CNO: o total, a data e as obras com CNPJ do responsável.
3. Mostre as 11 bases públicas: a referência, os registros e a data. Marque atenção quando a base está velha.
4. Mostre as tabelas de apoio: CNAE, municípios, setores com CNAE e o cache de endereços.
5. Mostre as licitações e o radar: a última busca e as fontes de notícia.

**Como conferir:** os testes `f26_r03_*`.

### F26-R04 — Os cruzamentos

**Situação:** aceito

**Requisito:** o relatório mede se as bases se ligam umas às outras pelo CNPJ, pelo CNAE e pelo município.

**Como fazer:**
1. Meça os municípios da Receita que têm o código do IBGE.
2. Meça os CNAEs da Receita que estão na tabela de CNAE e os setores sem CNAE.
3. Meça as obras do CNO cujo CNPJ está na base da Receita.
4. Meça, para cada base pública com CNPJ, as empresas da base da Receita que aparecem nela.
5. Meça os municípios da RAIS e das CAT que estão na tabela de municípios.
6. Meça as empresas do CRM com CNPJ, com município e achadas na base da Receita.
7. Marque falha quando a base tem registros e o cruzamento dá zero.

**Como conferir:** os testes `f26_r04_*`, com um banco de exemplo que cruza e outro que não cruza.

### F26-R05 — O uso real das fontes

**Situação:** aceito

**Requisito:** o relatório soma como cada fonte terminou nos Raio-X dos últimos 90 dias.

**Como fazer:**
1. Leia as consultas gravadas em cada Raio-X: ok, nada, falhou, bloqueado e pulado.
2. Mostre por fonte as contagens e a mensagem de falha mais comum.
3. Tire da mensagem os números de CNPJ e de telefone.
4. Marque falha quando a fonte falhou em mais da metade das consultas.

**Como conferir:** os testes `f26_r05_*`.

### F26-R06 — O teste ao vivo das fontes

**Situação:** aceito

**Requisito:** quando você marca o teste ao vivo, o relatório consulta cada fonte da internet agora.

**Como fazer:**
1. Use uma empresa de teste: a CEMIG ou o CNPJ que você digitar.
2. Rode as fontes do Raio-X para a empresa de teste, sem gravar nada.
3. Rode a busca na internet (o site e o buscador) para a empresa de teste.
4. Pergunte a cada base pública qual é o arquivo mais novo, sem baixar o arquivo.
5. Pergunte à Receita e ao CNO qual é o mês mais novo.
6. Teste a localização de endereços, a IA, as fontes do radar e o mapa.
7. Mostre o tempo de cada teste. Pare cada teste depois de 60 segundos.

**Como conferir:** os testes `f26_r06_*` com servidores falsos e sem internet.
