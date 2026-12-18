# Fase 28 — as importações que falharam no computador do Denys

**Situação da fase:** feita (18/12/2026)
**Início:** 7952d50
**Versões:** Eng CRM 2.56.0

**Objetivo:** consertar as três importações que falharam no relatório do Denys (18/12, 19:57). Elas são dos
requisitos aceitos F24-R02 (IBAMA), F24-R03 (escolas) e F24-R06 (RAIS e Caged). O conserto devolve o que já foi
aceito.

**O que o relatório mostrou:**
- CTF do IBAMA: "o portal não respondeu (error sending request)". A mensagem não diz a causa.
- Censo Escolar: "o INEP não respondeu (internet?)". A mensagem também não diz a causa.
- RAIS: "o 7z não tem o texto dos dados". O Eng só aceitava `.txt` e `.csv` dentro do 7z.

**A causa provável no IBAMA e no INEP:** os dois sites respondem no navegador. O site manda a cadeia do certificado
pela metade, e o navegador completa a cadeia sozinho. O TLS do Eng (rustls) não completa a cadeia.

### F28-R01 — O TLS do Windows nos downloads do governo

**Situação:** aceito

**Requisito:** no Windows, os downloads das bases públicas usam o TLS do Windows.

**Como fazer:**
1. Crie o construtor do cliente HTTP com o TLS do Windows (`eng_sistema::rede`).
2. Use o construtor nos portais CKAN, na pergunta "o arquivo existe?" e no download.
3. No Linux, siga com o TLS de hoje.

**Como conferir:** o instalador do Windows com o TLS do Windows e o relatório do Denys.

### F28-R02 — A causa do erro de rede

**Situação:** aceito

**Requisito:** a falha de rede diz a causa em português: certificado, DNS, tempo, conexão recusada ou caída.

**Como fazer:**
1. Leia a corrente de erros do cliente HTTP.
2. Escreva a causa em português e tire o endereço.
3. Use a causa nos portais CKAN e no Censo Escolar.

**Como conferir:** o teste `f28_r02_erro_explicado`.

### F28-R03 — O arquivo dos dados no 7z da RAIS e do Caged

**Situação:** aceito

**Requisito:** o Eng lê o arquivo dos dados no 7z com qualquer extensão de texto.

**Como fazer:**
1. Aceite `.txt`, `.csv`, `.COMT` e arquivo sem extensão.
2. Pule os documentos: PDF, planilha, descrição das colunas e leia-me.
3. Quando não achar os dados, diga os nomes dos arquivos que vieram no 7z.

**Como conferir:** o teste `f28_r03_arquivo_dos_dados`.
