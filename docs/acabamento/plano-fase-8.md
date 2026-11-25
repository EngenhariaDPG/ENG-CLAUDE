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
| B | Inspeções e pendências no ERP: migração 0011, registrar inspeção (idempotente pelo `uuid`), pendências, fotos no cofre, checklist guardado no equipamento | F8-R04 (guardar), F8-R05, F8-R07.6 | em andamento: migração 0011 e `inspecao.rs` feitos | 5d4b99b, este |
| C | Gerador de PDF em Rust puro (lopdf + Helvetica WinAnsi + JPEG direto), o mesmo no ERP e no celular; PDF nos documentos do cliente | F8-R06 (conteúdo), F8-R08 | a fazer | — |
| D | Telas do ERP: lista e ficha de equipamento e obra, calendário do mês, Hoje e sininho, Configurações (tipos e ajustes), inspeções na ficha; `fase8.py` | F8-R01, F8-R03, F8-R05.4, F8-R08, F8-R09 | a fazer | — |
| E | Eng Campo (Tauri 2 Android): APK, banco no celular, pareamento por QR, sincronia no Wi-Fi, checklist e fotos na tela de celular, PDF e compartilhar | F8-R04, F8-R06, F8-R07 | a fazer (último: precisa do Android SDK/NDK e de disco) | — |
| F | Entrega: versões, CHANGELOGs, MANUAL, ADR, `rastreio --entrega 8`, instaladores no Wine, APK, publicar, mandar ao Denys | todos | a fazer | — |

Ordem: A → B → C → D → E → F. A etapa D pode começar depois da B (o calendário precisa da última inspeção).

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

## Etapa B — inspeções e pendências (em andamento)

Feito: `erp/migrations/0011_inspecoes.sql`, com:
- `inspecao` (código INS-…, `uuid` único vindo do celular, equipamento, estadia, data, `itens` JSONB, observações, RT e CREA do dia, origem celular|erp, `documento_id`, `pdf_sha256`, `arquivado_em`);
- `pendencia` (equipamento, inspeção que abriu, `item_id`, texto, aberta_em, status aberta|corrigida, corrigida_em, inspeção que corrigiu, `historico` JSONB).

Passo 1 feito (`inspecao.rs` + `inspecao_testes.rs`, 5 testes [F8-R04] [F8-R05]). A fazer, a partir do 2:
1. ✔ `inspecao.rs` (sem banco): `Resposta {conforme, nao_conforme, nao_se_aplica}`, `FotoInspecao {sha256, extensao}`, `ItemRespondido {id, texto, resposta, observacao, fotos}`, `RespostaPendencia {pendencia_id, corrigida, observacao, fotos}`, `NovaInspecao {uuid, equipamento_id, data, itens, pendencias, observacoes}`; `conferir()` (todo item respondido, ids únicos, data até amanhã) e `planejar_pendencias()`:
   - item não conforme sem pendência aberta do mesmo item → pendência nova;
   - item não conforme com pendência aberta não corrigida agora → continua (entra no histórico, sem duplicar);
   - resposta "corrigido" → fecha (corrigida_em = data da inspeção); "ainda pendente" ou sem resposta → continua;
   - resposta a pendência que não é do equipamento ou já fechada → erro.
2. `repositorio.rs`: `Inspecoes` e `Pendencias`; trocar `NULL::date AS ultima_inspecao` no `SELECT_EQUIPAMENTO` por `(SELECT max(i.data) FROM equipamento.inspecao i WHERE i.estadia_id = s.id AND i.arquivado_em IS NULL)`.
3. `inspecoes.rs` (serviço), tudo numa transação com a auditoria:
   - `comecar(equipamento_id)` → o checklist (do equipamento ou do tipo) e as pendências abertas;
   - `registrar(NovaInspecao)` → se o `uuid` já existe, devolve a existente; acha a estadia da data (entrada ≤ data ≤ saída); grava a inspeção, as pendências, o checklist do equipamento (itens na ordem) e a auditoria;
   - `guardar_foto(nome, base64)` → cofre (`eng_sistema::arquivos::guardar_bytes`), só JPEG/PNG/WEBP, até 15 MB; mesmo padrão de `erp/crates/os/src/fotos.rs`;
   - `ver`, `listar` (por equipamento e por período), `arquivar`.
4. Ficha do equipamento: acrescentar `inspecoes` e `pendencias` em `EquipamentoCompleto`.
5. Comandos `inspecao_{comecar,registrar,foto_guardar,foto,ver,listar,arquivar}`; prefixo `inspecao` no registro de módulos; tabelas `inspecao` e `pendencia`.
6. Teste `[F8-R05]` em `erp/crates/nucleo/tests/inspecoes.rs`: não conforme abre; volta na seguinte; "ainda pendente" continua; "corrigido" fecha; o `uuid` repetido não duplica `[F8-R07]`; a próxima inspeção conta da última `[F8-R02]`.

## Etapa C — PDF (a fazer)

- Sem dependência nova pesada: `lopdf 0.34` já está no `Cargo.lock` (vem do `pdf-extract`).
- Fonte: Helvetica e Helvetica-Bold (as 14 fontes do PDF, sem embutir), codificação WinAnsi (cp1252: acentos do português). Larguras para quebrar linha: gerar `pdf/metricas.rs` a partir de `/usr/local/lib/python3.13/dist-packages/matplotlib/mpl-data/fonts/pdfcorefonts/Helvetica.afm` e `Helvetica-Bold.afm` (script em `tools/`).
- Fotos: JPEG entra direto (`/Filter /DCTDecode`), lendo só largura, altura e componentes do cabeçalho SOF. A tela reduz e regrava a foto como JPEG antes de mandar (o canvas aplica a rotação do EXIF), então a foto chega de pé.
- Módulos: `pdf/mod.rs` (páginas, texto, quebra de linha, imagem, salto de página, "página N de M"), `pdf/relatorio.rs` (o layout a partir de `DadosRelatorio`, sem banco).
- Conteúdo (F8-R06): cabeçalho (logo, título dos ajustes, empresa), locadora, obra, construtora, equipamento com os campos próprios, data, RT e CREA; cada item com resposta colorida, observação e fotos; pendências novas, corrigidas e que continuam; rodapé dos ajustes.
- No ERP (F8-R08): ao registrar, guarda o PDF que veio do celular ou gera o mesmo PDF; cria o documento tipo `relatorio` do cliente (alvo `parceiro`) na mesma transação. Para isso o `eng-erp-documentos` precisa de uma função que recebe a `Tx` (`criar_com_arquivo_na_tx`), porque só o módulo dono grava nas tabelas dele.
- Teste: o PDF abre com `lopdf`/`pdf-extract`, tem o texto dos itens e as imagens, e o número de páginas cresce com as fotos.

## Etapa D — telas do ERP (a fazer)

- Menu "Equipamentos" com lista no `MoldeLista` (filtros: cliente, obra, tipo, situação do prazo) e ficha no molde de ficha (`CabecalhoFicha`): dados, campos próprios, obra atual com liberação e periodicidade ("Levar a uma obra", "Marcar a saída", "Corrigir"), histórico das obras, checklist, pendências abertas com a data, inspeções com o PDF e as fotos.
- Obras: lista e ficha com os equipamentos de agora e os anteriores.
- Ficha do cliente: aba ou bloco "Equipamentos".
- Calendário do mês (F8-R03): inspeções por dia, agrupadas por obra, nas cores de `$lib/situacao.ts`; clique abre a ficha do equipamento.
- Hoje e sininho: atrasadas e as que vencem dentro do aviso (`$lib/pendencias.ts`).
- Configurações → "Inspeções": tipos (campos, checklist modelo, periodicidade padrão) e ajustes (aviso, título, rodapé, logo).
- A janela curta de criar (`erp/criar.svelte.ts`) para equipamento e obra.
- `tools/ponta_a_ponta/fase8.py` com `[F8-R03]`, `[F8-R05]`, `[F8-R08]`, `[F8-R09]`; incluir as rotas novas no `revisao.py`.

## Etapa E — Eng Campo, Android (a fazer, por último)

- Tauri 2 com alvo Android, as mesmas telas Svelte num layout de celular (o checklist de F8-R04: acrescentar, mudar, mudar de ordem, tirar; conforme / não conforme / não se aplica; observação; fotos da câmera).
- Banco no celular: SQLite (o Postgres não roda no Android). O Rust do celular usa as partes sem banco do `eng-erp-equipamentos` (`periodicidade`, `modelo`, `inspecao`, `pdf`).
- Pareamento: o ERP mostra um QR com o endereço na rede local e uma chave; o celular guarda a chave.
- Sincronia no Wi-Fi do escritório: baixa equipamentos, obras, checklists e pendências abertas; manda as fotos (`inspecao_foto_guardar`) e depois as inspeções (`inspecao_registrar`, idempotente pelo `uuid`).
- Compartilhar o PDF pelo menu do Android (e-mail ou WhatsApp, sem API do WhatsApp).
- Ambiente: Android SDK + NDK + `rustup target add aarch64-linux-android`. Ocupa vários GB: antes, liberar disco (`target-windows`, binários velhos de teste). A chave de assinatura do APK fica fora do repositório (como a dos complementos).

## Etapa F — entrega (a fazer)

- Versões: próxima do Eng ERP (1.9.0) e do Financeiro se mudar; Eng Campo 1.0.0.
- CHANGELOGs, `erp/MANUAL.md` (capítulo das inspeções), ADR nova, `RETOMAR.md`, ROADMAP; `fase-8.md` "feita".
- `python3 tools/rastreio.py --entrega 8`, testes do workspace, front, `fase3…fase8.py`, `revisao.py erp`.
- Instaladores no Wine (atualização silenciosa e pela tela), APK num emulador ou no celular do Denys, `scripts/publicar-instaladores.sh`, mandar os arquivos.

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
- Disco curto (cerca de 2 GB livres em 25/11): ver `RETOMAR.md` para limpar.
