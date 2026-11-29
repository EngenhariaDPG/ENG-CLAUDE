# Plano da fase 10 — mais bases públicas

Requisitos em `fase-10.md` (F10-R01 a F10-R07). Este arquivo diz como fazer, em que ordem, e o que já foi feito.

## Etapas

| Etapa | O que | Requisitos | Situação | Commit |
| --- | --- | --- | --- | --- |
| A | Eng CRM: o que as bases novas têm em comum (o recurso mais novo de um portal CKAN, as colunas pelo nome, a planilha xlsx) e o CEIS/CNEP, com o aviso na ficha da empresa | F10-R01 | a fazer | — |
| B | Eng CRM: RNTRC e Cadastur no Raio-X | F10-R02, F10-R03 | a fazer | — |
| C | Eng CRM: os equipamentos do CNES no Raio-X | F10-R04 | a fazer | — |
| D | Eng CRM: o filtro "Está na base" da campanha | F10-R05 | a fazer | — |
| E | Eng CRM: a lista "Obras da Prefeitura (JF)" | F10-R06 | a fazer | — |
| F | Eng ERP: importar o SINAPI e "Buscar no SINAPI" na composição | F10-R07 | a fazer | — |
| G | Entrega: CRM 2.48.0, ERP 1.12.0, testes, `fase10.py`, instaladores | todos | a fazer | — |

## As fontes (pesquisadas em 28 e 29/11)

- **CEIS e CNEP:** `https://portaldatransparencia.gov.br/download-de-dados/ceis/AAAAMMDD` (e `cnep`), um zip por dia
  com um CSV separado por `;`, em latin-1. O arquivo do dia sai durante o dia: o Eng tenta os 7 dias anteriores.
  As colunas (do leiaute da CGU) são achadas pelo nome sem acento: "CPF OU CNPJ DO SANCIONADO", "CATEGORIA DA
  SANÇÃO", "DATA INÍCIO SANÇÃO", "DATA FINAL SANÇÃO", "ÓRGÃO SANCIONADOR", "UF ÓRGÃO SANCIONADOR".
- **RNTRC:** portal CKAN da ANTT (`dados.antt.gov.br`, conjunto `rntrc`), um CSV por mês (cerca de 130 MB). O Eng
  pergunta à API do CKAN (`package_show`) qual é o recurso mais novo. As colunas não estão documentadas no portal:
  a leitura procura o CNPJ, o número, a categoria, a situação, o município e a UF por nomes parecidos e diz quais
  colunas achou se faltar o CNPJ.
- **Cadastur:** portal CKAN do Turismo (`dados.turismo.gov.br`, conjunto `meios-de-hospedagem`), uma planilha xlsx
  por trimestre (cerca de 3 MB). Mesma leitura pelas colunas.
- **CNES:** a base mensal `BASE_DE_DADOS_CNES_AAAAMM.ZIP` (cerca de 740 MB) do DATASUS, com os CSVs
  `tbEstabelecimento`, `rlEstabEquipamento` e `tbEquipamento` (separador `;`, latin-1). O Eng lê do zip só esses três
  e guarda só as UFs da base da Receita. O equipamento entra pelo nome (ar-condicionado, gerador, oxigênio,
  caldeira, autoclave, compressor, vácuo), não pelo código.
- **Obras da Prefeitura de JF:** o servidor de mapas do SISURB (ArcGIS), camada
  `uso_cad_projetos_certidoes_concedidas/MapServer/1` (certidão, tipo, uso, data de emissão, ano, endereço, bairro,
  número do alvará, IPTU, unidades) e a camada dos projetos aprovados. A consulta (`query`, JSON) vem em páginas.
  A descrição diz que os projetos vão de 2008 a 2023: pode ser uma fotografia que não é atualizada.
- **SINAPI:** a Caixa publica todo mês um pacote com a planilha nacional `SINAPI_Referência_AAAA_MM.xlsx`. As abas
  ISD e ICD têm os insumos (sem e com desoneração) e as abas CSD e CCD as composições, com uma coluna de preço por
  UF. O Eng acha a linha do cabeçalho ("Código do Insumo" ou "Código da Composição") e as colunas das UFs pelo nome.

## Decisões técnicas

- **No molde das bases públicas que já existem** (`crates/prospeccao/src/dossie/bases/`, ADR 0027): cada base tem um
  arquivo com a leitura, a importação e as evidências do Raio-X, e uma tabela de cópia local refeita a cada
  importação (sem auditoria, como a Receita).
- **Nada é testado contra o site de verdade daqui** (a rede do ambiente não alcança os portais). Os testes usam
  arquivos de exemplo no leiaute documentado. O Denys confere a primeira importação real.

## Como retomar

Leia `fase-10.md`, este plano e o `LEIA-ME.md` do acabamento. Siga a próxima etapa da tabela.
