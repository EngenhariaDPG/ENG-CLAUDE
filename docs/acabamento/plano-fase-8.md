# Plano de implementação da fase 8 — inspeção de equipamentos em obra (Eng ERP + Eng Campo)

Os requisitos estão em `fase-8.md` (F8-R01 a F8-R09, todos aceitos pelo Denys em 22/11). Este arquivo é o plano
de trabalho: a divisão em etapas, o que já foi feito, as decisões de projeto e como retomar. Atualize a tabela de
etapas a cada commit da fase.

> Este arquivo não é lido pelo `tools/rastreio.py` (ele lê só `fase-N.md`), então não segue as regras de escrita
> dos requisitos. Coisa nova continua entrando em `fase-8.md` como requisito "proposto".

## Etapas

| Etapa | O que entrega | Requisitos | Situação | Commit |
| --- | --- | --- | --- | --- |
| A | Crate `eng-erp-equipamentos`: tipos, equipamentos, obras, estadias, periodicidade, ajustes (migração 0010) | F8-R01, F8-R02, F8-R09 | **feita** | 60372ea |
| B | Inspeções e pendências no ERP: migração 0011, registrar inspeção (idempotente pelo `uuid`), pendências, fotos no cofre, checklist guardado no equipamento | F8-R04 (guardar), F8-R05, F8-R07.6 | **feita** | 5d4b99b, 2227e18, f8447bf |
| C | Gerador de PDF em Rust puro (lopdf + Helvetica WinAnsi + JPEG direto), o mesmo no ERP e no celular; PDF nos documentos do cliente | F8-R06 (conteúdo), F8-R08 | **feita** | 780c7e4, 6c5991e |
| D | Telas do ERP: lista e ficha de equipamento e obra, calendário do mês, Hoje e sininho, Configurações (tipos e ajustes), inspeções na ficha; `fase8.py` | F8-R01, F8-R03, F8-R05.4, F8-R08, F8-R09 | **feita** | 66e241b, 6146dd4, 6c3cf8f, b9ea205, 43f75e4 |
| E | Eng Campo (Tauri 2 Android): APK, dados no celular, pareamento por QR, sincronia no Wi-Fi, checklist e fotos na tela de celular, PDF e compartilhar | F8-R04, F8-R06, F8-R07 | **feita** (falta o Denys conferir no celular) | 86ba6d9…2686881 |
| D2 | Calendário no estilo do Mitra (vistas semana, mês, ano e tabela) e o endereço iCalendar das inspeções | F8-R10 | parte feita (o .ics, 184c5eb, c8ccc4f); (a) ou (b): o Denys decide depois | — |
| F | Entrega: versões, CHANGELOGs, MANUAL, ADR, `rastreio --entrega 8`, instaladores no Wine, APK, publicar, mandar ao Denys | todos | **feita** (26/11: ERP 1.9.0, Financeiro 1.6.0, Eng Campo 1.0.1 publicados; 27/11: Eng Campo 1.0.2, a câmera do QR; 1.0.3, o pareamento mostra o erro; 1.0.4, o QR lido pela página; 1.0.5, a tela fora das barras do Android) | e5aef60, este |
| G1 | ERP: arquivos do equipamento (documentos com o alvo `equipamento`, tipos Livro e Manual, aba Arquivos) | F8-R14 (ERP) | **feita** | este |
| G2 | ERP: mudanças do celular (migração 0013, lote no servidor de campo, aceitar/recusar/aceitar tudo, inspeção que espera, Hoje) e os dados novos para o celular (clientes, tipos, obras, arquivos, equipamentos fora de obra) | F8-R13 | **feita** | este |
| G3 | ERP: tela "Vindos do celular" (parecidas, Criar novo / É o mesmo que, Aceitar tudo) e o aviso no Hoje | F8-R13 | **feita** | este |
| G4 | Eng Campo: criar obra e equipamento, mudar de obra, saída, corrigir, arquivos no celular, inspeção do equipamento novo (`visao.ts`, `FichaEquipamento`, `NovoEquipamento`, `FormObra`; `fase8.py` `campo_autonomia`) | F8-R11, F8-R12, F8-R14 | **feita** | este |
| G5 | Entrega: ERP 1.10.0, Eng Campo 1.1.0 (418 testes do workspace, `fase8.py` com F8-R01 a F8-R14, `revisao.py erp` limpo, `rastreio --entrega 8`), instaladores, APK | F8-R11 a F8-R14 | **feita** (27/11: ERP 1.10.0 no Wine por cima do 1.9.0, `/S` código 0, registro e `eng-erp --version` 1.10.0; APK 1.1.0 assinado; publicados com CRM 2.46.0 e Financeiro 1.6.0 sem mudança) | este |

Ordem: A → B → C → D → E → F → G (27/11: G1 → G2 → G3 → G4 → G5). A etapa D pode começar depois da B (o calendário precisa da última inspeção).

## Etapa A — feita (60372ea)

- `erp/migrations/0010_equipamentos.sql`, schema `equipamento`:
  - `tipo` (nome, `campos` JSONB, `checklist` JSONB, periodicidade padrão);
  - `equipamento` (código EQP-AAAA-NNNN, cliente dono, tipo, identificação, fabricante, modelo, série, capacidade, valores dos campos, checklist próprio);
  - `obra` (nome, endereço, cidade, UF, construtora, contato no canteiro);
  - `estadia` (equipamento ↔ obra: entrada, liberação inicial, periodicidade, saída; uma aberta por equipamento);
  - `ajuste` (uma linha: aviso em dias = 7, título/rodapé/logo do relatório);
  - um tipo de partida "Elevador cremalheira" com 3 campos e 10 itens de checklist (o RT muda).
- `erp/crates/equipamentos/src/`:
  - `periodicidade.rs`: `Periodicidade {numero, unidade: dias|semanas|meses}`, `proxima()`, `situacao()` (atrasada / proxima = dentro do aviso / depois / feita);
  - `modelo.rs`: as fichas e as conferências (campos texto/número/data/escolha, ids do checklist);
  - `repositorio.rs`: todo o SQL;
  - `servico.rs` (equipamento e estadias), `obras.rs`, `tipos.rs` (tipos e ajustes), `comandos.rs`.
- Comandos: `equipamento_{listar,ver,salvar,arquivar,levar,retirar,corrigir_obra,checklist_salvar,checklist_para_tipo,tipo_listar,tipo_salvar,tipo_arquivar,ajustes_ver,ajustes_salvar}` e `obra_{listar,ver,salvar,arquivar}`.
- Registro: `erp/crates/nucleo/src/comandos/mod.rs` e `modulos.rs` (módulo `equipamento`, prefixos `equipamento` e `obra`).
- Testes: `periodicidade_testes.rs`, `modelo_testes.rs` (unidade) e `erp/crates/nucleo/tests/equipamentos.rs` (banco de verdade, com a auditoria).
- No TypeScript, `ItemChecklist` do equipamento chama-se `ItemChecklistEquipamento` (o catálogo já tem um `ItemChecklist`).

### Decisões da etapa A

- **Regra do prazo:** próxima = última inspeção feita na obra atual + período; sem inspeção, liberação inicial + período. Saiu da obra, não há prazo. Mês soma pelo calendário (31/01 + 1 mês = 28/02).
- Possível proposta ao Denys (ainda não feita): opção "datas fixas a partir da liberação" (o atraso de um mês não empurra os seguintes). Entraria como F8-R10 "proposto".
- Trocar de obra fecha a estadia anterior (saída = entrada na nova, ou a data dada) e recomeça da nova liberação.
- Não se arquiva obra com equipamento dentro, equipamento numa obra, nem tipo com equipamentos em uso.
- Os ajustes ficam na tabela própria `equipamento.ajuste` (e não nos parâmetros do sistema) para a gravação ser auditada na mesma transação.

## Etapa B — inspeções e pendências (feita)

- `erp/migrations/0011_inspecoes.sql`: `inspecao` (código INS-…, `uuid` único vindo do celular, estadia, data, `itens`
  JSONB, observações, RT e CREA do dia, origem celular|erp, `documento_id`, `pdf_sha256`, `arquivado_em`) e `pendencia`
  (item, texto, aberta_em, status aberta|corrigida, corrigida_em, inspeção que corrigiu, `historico` JSONB).
- `inspecao.rs` (sem banco, o celular usa também): `Resposta`, `Foto` (TS: `FotoInspecao`), `ItemRespondido`,
  `RespostaPendencia`, `NovaInspecao`, `Passo`/`PassoPendencia`/`Pendencia`, `conferir()`, `checklist_de()`, `planejar()`:
  - não conforme sem pendência aberta do mesmo item → nova;
  - aberta não corrigida agora → continua (sem duplicar; leva a nota e as fotos do item);
  - "corrigido" fecha; resposta a pendência que não está aberta → erro.
- `inspecoes_repositorio.rs` (o SQL) e `inspecoes.rs` (o serviço): `comecar`, `registrar` (idempotente pelo `uuid`; acha
  a estadia da data; grava inspeção, pendências, checklist do equipamento e auditoria numa transação), `ver` (com as
  pendências novas, corrigidas e que continuam, pelo histórico), `do_equipamento`, `arquivar`, `guardar_foto`,
  `ler_foto`, `endereco_da_foto`.
- A ficha do equipamento (`EquipamentoCompleto`) ganhou `pendencias` e `inspecoes`; o `ultima_inspecao` da lista vem da
  última inspeção não arquivada da obra atual.
- Comandos `inspecao_{comecar,registrar,foto_guardar,foto,ver,listar,arquivar}` (o `registrar` da tela grava origem
  "erp"; a sincronia do celular vai gravar "celular").
- Testes: `inspecao_testes.rs` (5) e `erp/crates/nucleo/tests/inspecoes.rs` (banco: pendências, `uuid` repetido,
  checklist, prazo, arquivar, data fora da obra, auditoria).
- Ficou para a etapa C: gerar o PDF e ligar o documento do cliente (`Inspecoes::ligar_pdf` já existe).

## Etapa C — PDF (feita)

- `pdf/mod.rs`: o gerador (A4, Helvetica e Helvetica-Bold em WinAnsi sem embutir fonte, quebra de linha pelas
  larguras, retângulos, filetes, fotos, rodapé com "Página N de M"), montado com `lopdf 0.34` sem as features padrão
  (só `nom_parser`, para não puxar o `rayon`).
- `pdf/metricas.rs`: gerado por `tools/gerar_metricas_pdf.py` dos AFM da Adobe (matplotlib) com o `fontTools.agl`.
- `pdf/imagem.rs`: JPEG entra como está (`/DCTDecode`, tamanho lido do SOF); PNG aberto pelo crate `png` e regravado em
  RGB (transparência sobre branco); WEBP fica de fora.
- `pdf/relatorio.rs`: `DadosRelatorio` (sem banco) → PDF: cabeçalho (logo, título, empresa), ficha em duas colunas,
  resumo das respostas, checklist com o selo colorido, observação e fotos em duas colunas (o item não fica no pé da
  página longe da primeira fileira de fotos), pendências novas / que continuam / corrigidas, observações.
- `relatorio_inspecao.rs`: no `registrar`, dentro da mesma transação, monta os dados (equipamento, obra, construtora,
  campos próprios, RT e CREA do cadastro da empresa, ajustes), gera o PDF, guarda no cofre e cria o documento
  da locadora (tipo `relatorio`, alvo `parceiro`, número = código da inspeção) por
  `eng_erp_documentos::servico::criar_na_transacao` (função nova: só o módulo dos documentos grava nas tabelas dele).
- **Decisão:** o ERP gera o próprio PDF com o mesmo código; o celular não manda o PDF pela rede (o PDF do celular serve
  para compartilhar na hora). Isso ajusta o passo 5 do F8-R07 ("mande os PDFs"): o resultado é o mesmo arquivo.
- Testes: `pdf/testes.rs` (winansi, quebra, fotos, relatório aberto de novo com páginas e texto;
  `ENG_PDF_AMOSTRA=/caminho.pdf` grava uma amostra para olhar) e o `[F8-R08]` em `nucleo/tests/inspecoes.rs`.

## Etapa D — telas do ERP (feita)

Feito (backend): `agenda.rs` com `inspecao_agenda {de, ate}` (até 62 dias: as feitas em verde; a atrasada no dia de
hoje, com o prazo que passou; as outras no prazo e nos ciclos seguintes do período, por `datas_no_periodo`) e
`inspecao_painel` (atrasadas e as que vencem dentro do aviso, para o Hoje e o sininho).

Feito (front, parte 1): `erp/hoje.ts` com as inspeções no Hoje e no sininho; `telas/Equipamentos.svelte` (lista com
abas por situação); `telas/Equipamento.svelte` (abas Resumo, Dados, Inspeções, Checklist) com
`telas/equipamentos/{comum.ts,FichaDados,ObraAtual,VerInspecao}.svelte`; janelas curtas `NovoEquipamento` e
`NovaObra` (`criar('equipamento' | 'obra')`); grupo "Equipamentos" no menu; ícone `obra`; as cores de situação da
inspeção no `situacao.test.ts`.

Feito (front, partes 2 e 3): `telas/Obras.svelte` e `Obra.svelte`; `telas/CalendarioInspecoes.svelte` (mês em
semanas, agrupado por obra); a tela da inspeção `ui/inspecao/{FazerInspecao,ItemInspecao}.svelte` + `servico.ts`
(`ServicoInspecao`: o ERP usa `servicoDoErp`; o Eng Campo vai passar o dele, offline), rota
`/equipamentos/:id/inspecao` (`telas/InspecaoDoEquipamento.svelte`); Configurações → Inspeções
(`telas/equipamentos/ConfigInspecoes.svelte`); aba Equipamentos na ficha do cliente
(`telas/cliente/EquipamentosDoCliente.svelte`).

Conferência: `tools/ponta_a_ponta/fase8.py` (rodar com `so-erp.sh` antes) passa com [F8-R01] [F8-R03] [F8-R04]
[F8-R05] [F8-R08] [F8-R09]; `revisao.py erp` limpo depois do `fase8.py` (as rotas novas entraram; os 404 do console
são das rotas de orçamento/contrato/projeto 1, que não existem no banco só do `fase8.py`). Correção fora da fase: a
tela do documento tinha duas ações principais quando já tem arquivo (F6-R06).

Nota para o Eng Campo: a barra do topo do ERP não cabe na largura do celular; o Eng Campo terá a casca própria (sem o
menu do ERP), só com a lista de equipamentos, a tela da inspeção e a sincronia.

Itens do plano original (todos feitos):


- Menu "Equipamentos" com lista no `MoldeLista` (filtros: cliente, obra, tipo, situação do prazo) e ficha no molde de ficha (`CabecalhoFicha`): dados, campos próprios, obra atual com liberação e periodicidade ("Levar a uma obra", "Marcar a saída", "Corrigir"), histórico das obras, checklist, pendências abertas com a data, inspeções com o PDF e as fotos.
- Obras: lista e ficha com os equipamentos de agora e os anteriores.
- Ficha do cliente: aba ou bloco "Equipamentos".
- Calendário do mês (F8-R03): inspeções por dia, agrupadas por obra, nas cores de `$lib/situacao.ts`; clique abre a ficha do equipamento.
- Hoje e sininho: atrasadas e as que vencem dentro do aviso (`$lib/pendencias.ts`).
- Configurações → "Inspeções": tipos (campos, checklist modelo, periodicidade padrão) e ajustes (aviso, título, rodapé, logo).
- A janela curta de criar (`erp/criar.svelte.ts`) para equipamento e obra.
- `tools/ponta_a_ponta/fase8.py` com `[F8-R03]`, `[F8-R05]`, `[F8-R08]`, `[F8-R09]`; incluir as rotas novas no `revisao.py`.

## Etapa D2 — calendário no estilo do Mitra (F8-R10, aceito em 25/11)

O Denys pediu o Mitra (github.com/a11delavar/mitra) para o calendário, como adição depois do calendário simples do
F8-R03. O Mitra é um app de calendário e tarefas (TypeScript, Docker) com vistas de semana, mês, ano, linha do tempo e
tabela, e sincronia CalDAV/Google/Apple. **Licença AGPL-3.0:** o Denys aceitou que o código entre no Eng ERP ("eu vou
vender é outra coisa"). Cuidados: manter o aviso da licença e o crédito ao Mitra nos arquivos que vierem dele; se o
Eng ERP for entregue a outras pessoas, o código-fonte dele tem de ir junto (AGPL).

O que o estudo do código mostrou (25/11, Mitra 0.8.0, commit 62995fb, clonado em `/tmp/claude-0/terceiros/mitra`):
- as vistas são componentes **Lit** (web components) sobre a biblioteca de interface `@3mo/*` do autor; só a pasta
  `src/features/calendar/client` tem cerca de 6.300 linhas, presas ao modelo de "entry" do Mitra (recorrência,
  gestos, densidade, rolagem infinita) e ao servidor Node dele;
- o Mitra já **assina qualquer endereço .ics** (integração "Calendar Subscription", `src/integrations/ics`) e
  importa arquivo .ics (`PreviewIcsImport`).

Feito (passo 4 do F8-R10, que serve para qualquer caminho): `ics.rs` gera o iCalendar das inspeções (feitas do último
ano, prazos do próximo ano; UID estável; texto escapado e dobrado em 75 bytes), comando `inspecao_ics` e o botão
"Baixar o calendário (.ics)" no calendário do ERP. Teste `[F8-R10]` em `ics.rs`.

Decisão pedida ao Denys (25/11): (a) rodar o Mitra ao lado (Docker) assinando o endereço .ics do ERP — as vistas e as
tarefas ficam no próprio Mitra; o endereço ao vivo nasce junto com o servidor de rede local do Eng Campo (etapa E),
porque o EngERP.exe instalado não abre porta HTTP; ou (b) trazer as vistas do Mitra para dentro do ERP, reescritas em
Svelte a partir do código dele (com o aviso AGPL e o crédito) — trabalho grande. Até a resposta, a D2 fica parada no
passo 4.

**Resposta do Denys (25/11): decidir depois.** O calendário simples (F8-R03) e o `.ics` ficam como estão; o `fase8.py`
confere o `.ics` com o código `[F8-R10]`. A escolha entre (a) e (b) volta antes da entrega (etapa F).

## Etapa E — Eng Campo, Android (em andamento)

O que já existe e o celular reaproveita: a tela da inspeção (`app/src/erp/ui/inspecao/FazerInspecao.svelte`, com o
`ServicoInspecao` trocável), as regras sem banco (`periodicidade`, `inspecao`) e o PDF (`pdf/`).

Rede e ferramentas conferidas em 25/11: `dl.google.com`, `maven.google.com`, `services.gradle.org`,
`repo.maven.apache.org` e `plugins.gradle.org` respondem; Java 21 instalado; Rust sem o alvo Android ainda. Disco:
cerca de 6,6 GB livres — o SDK + NDK + Gradle + build ocupam uns 5 GB: apagar o `target` de debug velho antes.
Não há emulador com aceleração aqui: o APK é testado no celular do Denys; aqui testamos a casca do Eng Campo no
navegador (Playwright em tamanho de celular, com o lado nativo simulado) e o Rust com testes.

Passos:
- **E1 — separar o que roda no celular (feito).** Crate novo `erp/crates/inspecao-base` (`eng-erp-inspecao-base`), sem banco:
  `periodicidade`, `inspecao`, `pdf/`, `ics`, `ItemChecklist` e `EventoAgenda`. O `eng-erp-equipamentos` depende dele
  e reexporta (`pub use`) para os caminhos de hoje continuarem valendo. Motivo: o `eng-erp-equipamentos` puxa o
  `eng-sistema`, os documentos, a OS etc., que não precisam ir para o celular.
- **E2 — o servidor de campo no ERP (feito: `erp/crates/campo` com o `Vigia`, ligado no `App::ligar_tarefas` a
  cada 5 s; `equipamentos/src/campo.rs` e `campo_dados.rs`; migração 0012; comandos `campo_ver`, `campo_salvar`,
  `campo_dados`; Configurações → Eng Campo com o QR e o link .ics; teste `nucleo/tests/campo.rs`).** Uma porta na rede local (padrão 8797, liga e desliga nas Configurações → Eng
  Campo), com a chave do pareamento (`Authorization: Bearer`): `GET /campo/dados` (equipamentos em obra, checklist,
  pendências abertas, ajustes, RT), `POST /campo/foto`, `POST /campo/inspecao` (o `registrar` com origem "celular",
  idempotente pelo `uuid`), `GET /calendario/inspecoes.ics?chave=` (o link ao vivo para o Mitra). Pareamento: a tela
  mostra um QR (crate `qrcode`, SVG) com `{"url": "http://<ip-da-rede>:8797", "chave": "…"}`; a chave fica na config
  do ERP e pode ser trocada (desliga o celular antigo). Onde ligar: o `EngERP.exe` não abre porta hoje — a tarefa
  entra no `App::ligar_tarefas` do núcleo, só quando ligada.
- **E3 — o app Eng Campo (desenho revisto em 25/11). Front feito: `app/campo.html`, `app/src/campo/{main.ts,
  App.svelte, armazem.ts, nucleo.svelte.ts, relatorio.ts, nativo.ts}`, `pnpm build:campo`; o `fase8.py` serve o
  `app/dist-campo` na porta 8796 e confere pareamento, inspeção sem rede, relatório, compartilhar e sincronia
  [F8-R06] [F8-R07]. Lado nativo feito em `erp/apps/campo` (crate `eng-campo`, lib
  `eng_campo_lib`): `gerar_pdf` (o relatório da tela → `DadosRelatorio` → PDF na pasta de cache do app), o
  compartilhar pelo plugin `tauri-plugin-sharekit` (MIT; JS `@choochmeque/tauri-plugin-sharekit-api`) e o QR pelo
  `tauri-plugin-barcode-scanner` (só no celular); ícone por `gerar_icone.py`; compila e testa no Linux.**
  Histórico: houve um "Eng Campo" antigo no CRM, tirado pela ADR 0025 (a pasta `android/` da raiz é resto dele);
  o de agora é outro, do Eng ERP.
  - Front: `app/campo.html` + `app/src/campo/` (vite `--mode campo` → `app/dist-campo`), casca própria de celular
    (sem o menu do ERP): Parear → Equipamentos → Inspeção (`FazerInspecao` com o `servicoDoCampo`) → Relatório
    (PDF e compartilhar) → Para enviar / Sincronizar.
  - A lógica do celular fica em TypeScript (`app/src/campo/nucleo.ts`), igual no navegador e no Android, para o
    `fase8.py` testar de verdade numa tela de celular sem rede: o pareamento `{url, chave}`, a cópia do
    `DadosCampo`, a fila de inspeções e as fotos ficam no **IndexedDB** do aparelho (o localStorage é pequeno para
    fotos). A foto ganha um id local (64 letras hex sorteadas); na sincronia sobe por `POST /campo/foto` e o id é
    trocado pelo SHA-256 do cofre antes do `POST /campo/inspecao`. Uma inspeção por equipamento na fila: o próximo
    começa depois de sincronizar (o checklist e as pendências atualizados vêm do ERP).
  - A sincronia usa `fetch` direto ao servidor de campo: o `eng-erp-campo` precisa responder CORS (o WebView do
    Android tem outra origem) — `Access-Control-Allow-Origin: *`, `Authorization` e o `OPTIONS`.
  - O lado nativo (Rust, `campo/src-tauri`) só faz o que o navegador não faz: o PDF (`eng-erp-inspecao-base::pdf`,
    recebe o `DadosRelatorio` em JSON com as fotos em base64) e o compartilhar (Kotlin `ACTION_SEND` +
    `FileProvider`). No navegador dos testes, `app/src/campo/nativo.ts` troca isso por um gerador simulado e um
    "compartilhar" que só registra o pedido; o PDF de verdade é testado em Rust (`pdf/testes.rs`) e no APK.
  - Pareamento: ler o QR com o `tauri-plugin-barcode-scanner`; no navegador (e como reserva no celular), colar o
    texto do QR.
- **E4 — o APK (feito, 26/11: `dist-android/EngCampo-1.0.0.apk`, 11,6 MB, arm64, assinado pela chave do Eng Campo,
  SHA-256 do certificado 832c1407…adbb1, HTTP na rede local liberado; a chave não está dentro).** Tropeços resolvidos:
  o Maven Central devolvia 429 → espelho do Google no Gradle; o Gradle chama `node tauri` na pasta do app →
  atalho `erp/apps/campo/tauri`. O AGP instalou sozinho as platforms 36/37 e o build-tools 36. Ambiente montado: Android SDK em `/home/claude/android` (cmdline-tools,
  platform-tools, platforms;android-34, build-tools;34.0.0, ndk;27.2.12479018 — 2,4 GB), alvos Rust do Android,
  `@tauri-apps/cli` 2.12 no `app/`. Projeto Android gerado por `tauri android init --ci` em
  `erp/apps/campo/gen/android` (versionado; as saídas de build no `.gitignore`). No `app/build.gradle.kts`: HTTP
  sem TLS liberado (a sincronia é na rede local) e a assinatura lida do arquivo apontado por
  `ENG_CAMPO_ASSINATURA` (fora do repositório; a chave de agora está em `/tmp/claude-0/segredos/eng-campo.jks` +
  `eng-campo.properties` — **guardar uma cópia fora deste ambiente**: sem ela, o próximo APK não instala por cima).
  Comando:
  ```bash
  (cd app && pnpm build:campo)
  cd erp/apps/campo && ANDROID_HOME=/home/claude/android NDK_HOME=/home/claude/android/ndk/27.2.12479018 \
    CARGO_TARGET_DIR=/home/claude/src/target-android ENG_CAMPO_ASSINATURA=/tmp/claude-0/segredos/eng-campo.properties \
    node tauri android build --apk --target aarch64 --ci
  ```
- **E5 — conferir.** Aqui não há emulador (sem `/dev/kvm`): o APK vai para o celular do Denys conferir a câmera do
  QR, o PDF e o compartilhar de verdade. Testes Rust da fila e da sincronia (`[F8-R07]`), `fase8.py` com a casca do Eng Campo no navegador
  em tamanho de celular, sem rede (`[F8-R06]` o PDF gerado no celular abre e tem as páginas; `[F8-R07]` a inspeção
  feita sem rede chega ao ERP uma vez só).

## Etapa F — entrega (feita, 26/11)

Resultado: workspace 412 testes, nenhum falhou; front 87; `fase3.py` a `fase8.py` (o 3, o 5 e o 7 com os bancos
zerados); `revisao.py crm` e `revisao.py erp` sem nada; `rastreio.py --entrega 8` e `metricas.py` aprovados. Wine: o
ERP 1.9.0 por cima do 1.8.0 (`/S`, código 0, registro 1.9.0, `EngERP.exe` igual ao do build, `eng-erp --version`
1.9.0), o Financeiro 1.6.0 confere com a chave; nenhuma chave privada nos pacotes. O Eng CRM não mudou (fica 2.46.0).
O APK: o 1.0.0 com alvo API 37 deu "erro ao analisar o pacote" no Galaxy M52 → alvo 35; depois tela branca
("asset not found: index.html") → a janela abre o `campo.html` (1.0.1). Publicado pelo `publicar-instaladores.sh`,
que agora aceita o APK como quarto arquivo (`EngCampo.apk` no ramo e na Release).

**Eng Campo 1.0.2 (27/11), relato do Denys:** "da um erro object object e não abre a camera pra escanear o qr".
Causa: o `scan` do plugin `barcode-scanner` (2.5.3) não pede a permissão da câmera; sem ela, o Kotlin rejeita com
"No permission to use camera", e a tela mostrava `String(objeto)`. Correção em `app/src/campo/nativo.ts`:
`garantirCamera()` (`checkPermissions` → `requestPermissions` → negada: `openAppSettings` e aviso em português),
`textoDoErro()` para todo aviso (teste `nativo.test.ts` `[F8-R07]`), e a leitura no modo `windowed` (a página fica
transparente com a classe `lendo-qr` do `campo.html`, com `color-scheme: light`, senão o tema escuro pinta o fundo;
moldura e **Cancelar** → `cancel()`). Conferido no Chromium com o Tauri simulado (pede, abre, cancela sem aviso,
negada abre as configurações). O APK 1.0.2 tem a mesma assinatura (atualiza por cima). Falta: o Denys conferir no M52.
**Eng Campo 1.0.3 (27/11), relato do Denys:** "agora ele abre a camera, mas mesmo assim fecha depois". O plugin
fecha a câmera sozinho ao ler o código; depois o celular chama o ERP (`GET /campo/dados`, prazo de 20 s) sem nada na
tela, e a falha vinha num aviso que some em 7 s. Hipótese mais provável: o celular não alcança o ERP (firewall do
Windows com a rede "Pública", ou outro Wi-Fi). Correção: `pareando` em `App.svelte` ("Código lido. Conectando…" e o
erro fixo com o que conferir, o teste `<url>/campo/dados` no navegador do celular e **Tentar de novo**); o
`fase8.py` confere o erro com a porta errada. Se o aplicativo inteiro fechar (travar), é outro problema: pedir ao
Denys como foi. Sem emulador aqui (sem KVM) para ver o logcat.
**Eng Campo 1.0.4 (27/11), relato do Denys:** "atemp to invoque virtual method java" (a câmera abria e voltava com
o erro do Java, um objeto nulo dentro do plugin `barcode-scanner` 2.5.3; sem logcat aqui, sem saber qual). Decisão:
tirar o plugin e ler o QR pela página. `app/src/campo/leitorQr.ts` abre a câmera de trás com `getUserMedia` (o
`http://tauri.localhost` conta como contexto seguro; o wry 0.57 pede a permissão `CAMERA` do Android no
`onPermissionRequest`) e lê o quadro com o `BarcodeDetector` do Chrome, quando existe, ou o `jsQR` 1.4.0
(Apache-2.0); `LeitorQr.svelte` é a tela da câmera (vídeo, moldura, Cancelar). O manifesto do app declara a
`CAMERA` (antes vinha do plugin). `fase8.py` (`campo_pela_camera`): o QR de verdade do ERP vira um vídeo `.y4m`, o
Chromium o usa como câmera e o Eng Campo pareia; o Cancelar com a câmera falsa padrão. Conferido também com a CSP
do `tauri.conf.json` (sem recusa). Falta: o Denys conferir no M52.
**Eng Campo 1.0.5 (27/11):** o Denys pareou pela câmera no M52 (1.0.4 deu certo) e mandou o print: o cabeçalho
por baixo da barra de notificações (ícones escuros sobre o fundo escuro) e a barra de navegação clara. Causa: o alvo
API 35 deixa o app "edge-to-edge" (o `enableEdgeToEdge()` do modelo do Tauri) e o WebView não recebe a altura das
barras. Correção em `gen/android/.../MainActivity.kt`: as barras na cor do fundo (`#1a1c25`, `SystemBarStyle.dark`,
ícones claros) e o recuo do conteúdo pelo `setOnApplyWindowInsetsListener` (barras, recorte da câmera e teclado,
para o campo em que se escreve não ficar escondido). Falta o Denys conferir.
**Etapa G entregue (27/11):** ERP 1.10.0 e Eng Campo 1.1.0 publicados no ramo `instaladores` (00dd4eb). Atenção: o
`erp/instalador/build-windows.sh` limpa `dist-windows-erp/`; sem a chave dos complementos ele não refaz o Financeiro, e o
`EngERPFinanceiro-1.6.0-setup.exe` foi trazido de volta do ramo `instaladores` (o mesmo SHA-256). Falta: o Denys
conferir o Eng Campo 1.1 no M52 (criar na rua, abrir o manual, "Vindos do celular").
Ideia, não feita (seria requisito novo do ERP): mostrar e copiar o texto do QR em Configurações → Eng Campo, para
colar no celular sem câmera.

O plano original da etapa:

- Versões: próxima do Eng ERP (1.9.0) e do Financeiro se mudar; Eng Campo 1.0.0.
- CHANGELOGs, `erp/MANUAL.md` (capítulo das inspeções), ADR nova, `RETOMAR.md`, ROADMAP; `fase-8.md` "feita".
- `python3 tools/rastreio.py --entrega 8`, testes do workspace, front, `fase3…fase8.py`, `revisao.py erp`.
- Instaladores no Wine (atualização silenciosa e pela tela), APK num emulador ou no celular do Denys, `scripts/publicar-instaladores.sh`, mandar os arquivos.

## Etapa G — mais autonomia no celular (F8-R11 a F8-R14, pedido e decidido em 27/11)

Pedido do Denys: criar obra e equipamento no celular, na rua, sem o computador; o ERP importa depois. E um arquivo
por equipamento (a ART de instalação, o livro, o manual). As decisões dele estão em `fase-8.md`.

**Como é feito:**
- **Ids provisórios do celular:** número negativo (`-(Date.now()*1000 + sorteio)`), único o bastante e inteiro
  seguro no JavaScript. Uma referência (`Referencia`, `i64`) positiva é um id do ERP; negativa é uma coisa nova do
  celular que espera a importação.
- **Mudanças:** `equipamento.mudanca_campo` (migração 0013): `uuid` único (a sincronia manda de novo sem duplicar),
  `tipo` (cliente_novo, obra_nova, equipamento_novo, ida, saida, obra_editada, equipamento_editado, arquivo,
  inspecao), `local_id` (das novas), `dados` (JSON), `situacao` (espera, aceita, recusada), `resultado_id` (o id
  gravado no ERP). O ERP não muda ficha nenhuma na sincronia: só guarda.
- **Aceitar** (uma transação): confere que as referências negativas já foram aceitas (senão "aceite antes …"),
  grava pelas funções `*_na_transacao` (as mesmas das telas, com a auditoria), marca a mudança como aceita e audita.
  Nas novas, "É o mesmo que" liga o id provisório a uma ficha que já existe, sem criar.
- **Recusar** arquiva a mudança e as que dependem dela (as inspeções do equipamento recusado). Nada é apagado.
- **Inspeção:** a do equipamento do ERP sem mudança pendente vai direto (`POST /campo/inspecao`, como antes); a do
  equipamento novo ou com ida pendente vai como mudança `inspecao` e é gravada quando ela é aceita.
- **Arquivos (F8-R14):** documentos com o alvo `equipamento`. O celular recebe a lista em `/campo/dados` e baixa cada
  arquivo uma vez (`GET /campo/arquivo/{sha256}`), guardado no IndexedDB. O anexo do celular sobe como as fotos
  (`POST /campo/foto`) e vira a mudança `arquivo`.

## Como retomar

```bash
service postgresql start; mkdir -p /run/user/0 && chmod 700 /run/user/0
export CARGO_TARGET_DIR=/home/claude/src/target CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
export ENG_TEST_PG=postgres:eng@127.0.0.1:5432 ENG_CONFIG=/tmp/claude-0/eng-config-teste.toml
cargo test -p eng-erp-equipamentos                         # unidade
cargo test -p eng-erp-nucleo --test equipamentos           # banco
ENG_GERAR_TIPOS=1 cargo test -p eng-erp-nucleo --lib tipos # tipos das telas
python3 tools/metricas.py --conferir && python3 tools/rastreio.py --conferir
```

- Não rode `cargo fmt -p eng-erp-nucleo`: ele reformata arquivos antigos (`fase3.rs`, `fase5.rs`, `mapa.rs`, `historico.rs`) e estoura o limite de 80 linhas por função. Formate só os arquivos novos (`rustfmt --edition 2021 <arquivo>`).
- Disco curto: em 25/11 o `target-windows` (5 GB) foi apagado para os testes rodarem (o cofre recusa gravar com menos
  de 1,5 GB livres). Ele volta a ser criado no build dos instaladores (etapa F).
