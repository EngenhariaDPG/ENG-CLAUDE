# Plano da fase 9 — o Cadastro Nacional de Obras (CNO)

Requisitos: `fase-9.md` (F9-R01 a F9-R04, aceitos pelo Denys em 28/11: ele marcou "Achar obras novas" e "Conferir
a situação"). Este arquivo guarda o plano, as decisões técnicas e onde parou.

## Etapas

| Etapa | O que | Requisitos | Situação | Commit |
| --- | --- | --- | --- | --- |
| A | Crate `eng-cno` (raiz): baixar o `cno.zip` (retomando, com o cabeçalho de navegador) e ler o `cno.csv` e o `cno_cnaes.csv` sem abrir tudo; o zip de exemplo (`exemplo.rs`, `eng-cno-exemplo`) | base de F9-R02 e F9-R03 | **feita** | este |
| B | ERP: número do CNO na obra (ERP e Eng Campo), a conferência da situação (ação e semanal), a ficha e o Hoje (migração 0014, `cno.rs`, `NoCno.svelte`, `tests/cno.rs`) | F9-R01, F9-R02 | **feita** | este |
| C | Eng CRM: as obras das cidades escolhidas (migração, atualização em segundo plano) | F9-R03 | feita | f936104 |
| D | Eng CRM: a lista "Obras do CNO" (Novas, Com interesse, Descartadas), "Tenho interesse" vira oportunidade, o Hoje | F9-R04 | feita | f936104 |
| E | Entrega: CRM 2.47.0, ERP 1.11.0, Eng Campo 1.2.0, testes, `fase9.py`, instaladores, APK | todos | **feita** (28/11: 428 testes do workspace, `fase9.py`, revisão limpa, `rastreio --entrega 9`; Wine: CRM 2.47.0 e ERP 1.11.0 por cima, `/S` código 0; APK 1.2.0 assinado; publicados com o Financeiro 1.6.0 sem mudança) | 41fdb32, este |

## A fonte (pesquisada em 28/11)

- **Arquivo:** `https://arquivos.receitafederal.gov.br/public.php/dav/files/gn672Ad4CF8N6TK/Dados/Cadastros/CNO/cno.zip`
  (cerca de 306 MB; o mesmo código de compartilhamento da base do CNPJ, `ConfigReceita.token`). Atualizado nos dias
  úteis; a data vem do cabeçalho `Last-Modified` (o `HEAD` funciona).
- **Dentro do zip:** `cno.csv` (as obras), `cno_cnaes.csv`, `cno_vinculos.csv`, `cno_areas.csv`, `cno_totais.csv`.
  CSV com cabeçalho, separador `,`, aspas `"`, codificação latin-1.
- **Leiaute oficial:** `cno-cadastro-nacional-de-obras-layout.pdf` da Receita. Situação: 01 nula, 02 ativa, 03 suspensa,
  14 paralisada, 15 encerrada. Qualificação: 0070 proprietário do imóvel, 0057 dono da obra, 0064 incorporador,
  0053 pessoa jurídica construtora, 0111 sociedade líder de consórcio, 0109 consórcio, 0110 construção em nome coletivo.
  O município vem no código da Receita (TOM, 4 algarismos) e no nome. O NI do responsável vem vazio quando é CPF.
- **O servidor da Receita** fica atrás de um WAF (F5): recusa o `PROPFIND`, recusa User-Agent "cru" e alterna 200/404.
  Por isso: só `HEAD` e `GET` com cabeçalhos de navegador, tentativas com espera e o download retomado (`Range`).
- **Os nomes das colunas** vêm da documentação da Base dos Dados (pipeline `br_rf_cno`), não de um arquivo real: daqui
  não se alcança a Receita. Por isso a leitura acha as colunas pelo nome sem acento e sem maiúsculas, e recusa com
  mensagem clara se faltar uma coluna essencial (CNO, Situação).

## Decisões técnicas

- **Uma cópia só no computador:** o `cno.zip` fica em `%LOCALAPPDATA%\Eng Receita\cno` (ou `ENG_CNO_DIR`), com a data
  do `Last-Modified` ao lado. O ERP e o CRM usam a mesma cópia quando a data não mudou.
- **ERP:** a obra guarda o número e o que a conferência achou (situação, data da situação, responsável, data da
  conferência, erro). Só as obras com número entram; o arquivo é lido uma vez por conferência.
- **CRM:** guarda as obras dos municípios escolhidos (tabela própria), marca a que aparece pela primeira vez como nova e
  nunca apaga (a que some do arquivo fica marcada). "Tenho interesse" segue o molde das licitações (`editais`).

## Como conferir (etapa E)

- Testes com o banco: `eng-cno` (o download cortado no meio retoma), `erp/crates/nucleo/tests/cno.rs` [F9-R01]
  [F9-R02], `crates/core/tests/obras_cno.rs` [F9-R03] [F9-R04], `modelo_testes.rs` (`f9_r01_numero_do_cno`).
- Ponta a ponta: `cargo build -p eng-cno --bin eng-cno-exemplo`, depois
  `export ENG_CNO_URL=http://127.0.0.1:8795/cno.zip ENG_CNO_DIR=/tmp/claude-0/e2e8/cno ENG_CNO_ESPERA_MS=50`,
  `so-erp.sh`, `so-crm.sh` e `fase9.py` (sobe a "Receita" de teste na porta 8795 com o zip de exemplo).
- O que só o Denys confere: o download do `cno.zip` de verdade (daqui não se alcança a Receita) e se os nomes das
  colunas do arquivo real batem com os da documentação. Se faltar coluna, a mensagem diz qual.

## Como retomar

Leia `fase-9.md`, este plano e o `LEIA-ME.md` do acabamento. Siga a próxima etapa da tabela.
