# Onde parou (22/12/2026, fase 32 entregue: Eng Campo 1.11.0 + ERP 1.26.1)

## Fase 32 — os dados do celular para um computador novo (22/12)
- O Denys formatou o computador (banco e cofre do ERP perdidos). Os cadastros estavam no Eng Campo como mudanças já
  marcadas "enviadas" (o ERP antigo nunca aceitou). Ao parear com o ERP novo, "0 para enviar".
- **A chave do APK** tinha sumido deste ambiente; o Denys mandou de volta (22/12): `/tmp/claude-0/segredos/
  eng-campo.{jks,properties}`, certificado SHA-256 832c1407…adbb1 (confere com o 1.10). **Guardar fora daqui.**
- Celular: `app/src/campo/recuperacao.ts` (paraReenviar, citaOComputadorAntigo, montarCopia, anteriorAGuardar),
  `nucleo.svelte.ts` (`reenviarTudo`, `copiaDeSeguranca`, `dados-anterior` em `baixar`), Ajustes.
- ERP: `equipamentos/src/fotos_perdidas.rs` (a vistoria sem as fotos fora do cofre, nota nas observações).
- Build do APK num ambiente novo: o Kotlin não acha `TauriActivity` se o build script do `tauri` ficou no cache;
  apagar `target-android/*/release/{build,.fingerprint}/tauri-*` e gerar de novo.
- Testes: `recuperacao.test.ts`, `f32_r04_*`, `fase32.py` (o ERP é zerado no meio, como a formatação).


## Fase 31 — a aba Vistorias do ERP e o relatório do período (21/12)
- Pedido do Denys: aba que agrupa as vistorias e gera relatório de todas por período. Respostas: agrupar por
  cliente, obra, equipamento e mês (troca na tela); relatório só resumo ou resumo + completos (escolha na hora);
  filtros por datas, cliente, obra e equipamento.
- Back-end: `erp/crates/equipamentos/src/vistorias.rs` (agrupar, totais, conferir), `vistorias_repositorio.rs` (SQL,
  pendências pela regra de `inspecoes::passou`), `relatorio_vistorias.rs`, `comandos_vistorias.rs`
  (`equipamento_vistorias`, `equipamento_vistorias_relatorio`). `relatorio_da_obra::pdf_da_inspecao` serve aos dois.
- PDF: `inspecao-base/src/pdf/vistorias.rs` (o resumo) e `pdf/juntar.rs` (junta PDFs; copia Resources/MediaBox
  herdados para a página). Máximo de 120 vistorias com os completos.
- Tela: `app/src/erp/telas/Vistorias.svelte`, `equipamentos/RelatorioVistorias.svelte`, `equipamentos/vistorias.ts`.
- Testes: `f31_*` (inspecao-base, equipamentos), `erp/crates/nucleo/tests/vistorias.rs`, `vistorias.test.ts`,
  `fase31.py` (passou). Clippy 1.97 acusa avisos antigos (checklist.rs, modelo_checklist.rs, eng-cno ler.rs,
  lugar_da_obra.rs), fora desta fase. A revisão acusa a ficha da obra com três botões em destaque (fase 22).


## Fase 30 — as obras do CNO como no JF Obras e a empresa da obra (19/12)
- Pedido do Denys (18/12, 21:53): o JF Obras trazia mais obras que o CRM; o CRM parava em 1000; a obra de CNPJ deve
  mostrar a empresa da Receita com o Raio-X.
- Causa: `ConfigObrasCno::meses` padrão 24 (o JF Obras não corta); as abas mostravam uma marcação (abria em Novas);
  `LIMIT 1000` em `ObrasCno::listar`.
- F30-R01: padrão 0, migração 0033 (24 gravado → 0), aba "Todas" (marcação vazia) aberta primeiro.
- F30-R02: `FiltroObrasCno.pagina`, `POR_PAGINA` 200, `ObrasCno::contar`; o painel traz `todas`, `total`, `pagina`.
- F30-R03: `raio_x::do_cnpj` (entrada `entrada_cnpj` + `ApoioRaioX::da_receita`, matriz quando a filial falta;
  regras e `coletar_bases_locais`; não grava); comandos `obra_cno_raio_x` e `obra_cno_empresa`; tela
  `EmpresaDaObra.svelte`; `campanha::decisor_dos_socios` saiu do `Lead`.
- Testes: `obras_cno_fase30.rs`, `fase30.py` (passou). O `fase9.py` agora preenche os 24 meses (precisa do ERP no ar).
- Depois de instalar, o Denys precisa clicar "Atualizar agora" uma vez para trazer as obras mais antigas.


## Fase 29 — o IBAMA, o Querido Diário e o OpenStreetMap (18/12)
- Relatório do Denys (18/12, 21:32): o INEP e a RAIS importaram com a 2.56. Faltaram o IBAMA (DNS), o Querido Diário
  ("error sending request") e o OpenStreetMap ("error decoding response body").
- IBAMA: `dadosabertos.ibama.gov.br` não tem registro no DNS (conferido daqui em 19/12; o gov.br/ibama ainda aponta
  para ele). O portal passou a entregar zip com um CSV por UF (blob `stibamadadosabertosprd`); `ibama::ler_arquivo`
  lê os dois formatos e `fora_do_ar` explica o DNS (F29-R01).
- `eng_fontes::cliente` usa o TLS do Windows; `eng_fontes::explicar_erro` (o `eng_sistema::rede::explicar`
  reexporta) dá a causa nas fontes do Raio-X (F29-R02).
- Overpass: `overpass.private.coffee` sem banco (página de erro com 200); entrou `maps.mail.ru`; `pedir_json` lê
  texto e resume a página de erro; o erro junta os servidores (F29-R03).


## Fase 28 — as importações que falharam no computador do Denys (18/12)
- Relatório do Denys (18/12, 19:57): falharam o CTF do IBAMA ("error sending request"), o Censo Escolar ("o INEP não
  respondeu") e a RAIS ("o 7z não tem o texto dos dados"). A CAT e o CNES importaram.
- `eng_sistema::rede`: `construtor()` usa o TLS do Windows (schannel, completa a cadeia do certificado) e
  `explicar()` diz a causa do erro de rede em português. Usados em `comum::pacote_ckan`, `comum::perguntar` e no
  `ia::http` (os downloads). `reqwest` com `native-tls` só no alvo Windows (F28-R01, F28-R02).
- `emprego::e_dados`: o 7z aceita `.txt`, `.csv`, `.COMT` e sem extensão; o erro lista os arquivos (F28-R03).
- A PGFN caiu de 1,5 milhão para 205 mil registros porque a reimportação foi sem a dívida não previdenciária
  (opção desmarcada); não é defeito.
- Próximo: o Denys reimporta o IBAMA, as escolas e a RAIS e manda o relatório com o teste ao vivo.


## Fase 27 — as bases importadas nas campanhas (18/12)
- Veio do relatório de funcionamento do Denys (18/12, 09:04): 406 Raio-X sem nenhuma consulta de fonte. O Raio-X do
  lead não chamava o dossiê. Aceite: "ele tem que usar nas campanhas também, lá é até mais importante".
- `dossie::coletar_bases_locais` (PGFN, SIF, Semad, sanções, RNTRC, Cadastur, CNES, obras, IBAMA, escolas): o
  `entrada_lead` chama; a análise da IA, a nota e o Raio-X do lead leem as evidências (F27-R01).
- Público: `Filtros.fora_das_bases` e `BASES_DO_FILTRO` com 9 bases (`condicao_da_base` no repositório);
  componente `FiltroBases.svelte` na campanha nova e na Base da Receita (F27-R06). Migração 0032: índices da raiz.
- `base_publica_falha` (F27-R05): a importação segue depois de uma falha e anota o erro; tela das bases e relatório.
- `disco::sem_prefixo_estendido` (F27-R02, o espaço livre nunca era medido no Windows); `ordenar_backups` (F27-R03).
- Relatório: cruzamento parcial vira informação (F27-R04).
- Conferência: `crates/core/tests/campanha_fase27.rs`, testes `f27_*` de unidade, `fase27.py`, revisão do CRM.
- Próximo: o relatório com o teste ao vivo do computador do Denys.


## Fase 26 — relatório de funcionamento (18/12)
- Pedido do Denys (17/12, 21:23): um relatório do software instalado para o Claude ver se as bases, os cruzamentos e
  as integrações funcionam. Requisitos em `docs/acabamento/fase-26.md` (F26-R01 a F26-R06).
- Código: `crates/core/src/relatorio/` (`programa`, `bases`, `uso`, `ao_vivo`, `repositorio` só leitura) e
  `api/relatorio.rs` (tarefa `tarefa_relatorio`, último relatório em memória). Comandos `sistema_relatorio` e
  `sistema_relatorio_gerar {ao_vivo, cnpj}`. Tela `/relatorio-funcionamento` (atalho em Configurações › Sistema).
- Sondagens sem download: `dossie/bases/sondagem.rs` (cada base tem `sondar()`), `eng_cno::sondar`,
  `editais::sondar`, `radar::sondar_feeds`. Empresa de teste padrão: CEMIG (17.155.730/0001-64).
- O arquivo `relatorio-funcionamento-AAAAMMDD-HHMM.md` vai para `<pasta de arquivos>/diagnostico`. Sem dado de
  cliente: `sem_identificacao` tira números de 8+ algarismos e a consulta das URLs; o nome da empresa digitada vira
  "[empresa de teste]"; o radar mostra "busca N".
- Conferência: `relatorio::testes` (unidade), `crates/core/tests/relatorio_fase26.rs` (banco), `fase26.py` (tela,
  arquivo, teste ao vivo em ~90 s aqui) e a revisão do CRM.
- Próximo: o Denys roda o relatório com o teste ao vivo no computador dele e manda o arquivo; a lapidação final sai
  dele.


## Fase 25 — filtros e faixas na base da Receita e nas obras do CNO (17/12)
- Requisitos: `docs/acabamento/fase-25.md` (F25-R01 a F25-R03, todos aceitos). Pedido do Denys: levar ao CRM os
  filtros do JF Obras e a mesma ideia para a base de CNPJ. O CRM não tem validade de uso.
- Faixas configuráveis em `eng_plataforma::faixas` (`Faixa`, `conferir`), usadas pelo CRM (m² e capital) e pelo JF
  Obras. No front, `app/src/lib/faixas.ts`.
- Obras do CNO (F25-R01): `obras_cno/faixas.rs` (ordens e pessoa), `ConfigObrasCno.faixas`, filtros na tela.
- Campanha (F25-R02): `Filtros` ganhou capital máximo, estabelecimentos, naturezas (`NATUREZAS`), bairros e CEP
  (`onde_fase25` no repositório). As faixas de capital ficam nos parâmetros (`faixas_capital`), pelos comandos em
  `comandos/campanhas.rs` (fora do módulo, para não criar ligação nova no núcleo). Front: `perfil.ts`,
  `PerfilEmpresas.svelte`, `FaixasCapital.svelte`.
- Base da Receita (F25-R03): `campanha/lista_base.rs` (100 por página, CSV até 50.000) e a tela `BaseReceita.svelte`
  (rota `/base-receita`). "Criar campanha com estes filtros" passa pelo `filtrosDaBase.svelte.ts`.
- Conferência: `crates/core/tests/base_fase25.rs`, `crates/core/tests/obras_cno.rs`, `perfil.test.ts`,
  `faixas.test.ts`, `fase25.py` (dados fictícios direto no banco) e a revisão do CRM.
- Depois: o JF Obras para Android (pedido do Denys, 17/12).


## JF Obras 1.0.0 — programa avulso das obras do CNO (17/12, pedido do Denys; entregue primeiro como "Eng Obras")
- Fora das fases do acabamento: um `.exe` sem instalador (zip com o `JFObras.exe`, a `WebView2Loader.dll` e o
  LEIA-ME), publicado no ramo `instaladores` como `JFObras.zip`.
- `crates/obras` (eng-obras): SQLite na pasta "JF Obras - dados" ao lado do programa; a base pelo `eng-cno`; o mapa
  pelo `eng-geo`; rotas (vizinho mais próximo + 2-opt) e trechos do Google Maps; visita, interesse e descarte.
- `apps/obras` (Tauri) e as telas em `app/src/obras` (`pnpm build:obras`); `scripts/build-obras-windows.sh`.
- Filtros (17/12): faixas de m² na configuração (`Config.faixas`), recorte livre por m², pessoa física/jurídica (o
  CNPJ do CNO) e as ordens (`Ordem`). Validade (17/12): 90 dias desde a build (`apps/obras/build.rs`,
  `JF_OBRAS_DIAS`; `crates/obras/src/validade.rs`); vencida, fecha sem mensagem e sem mexer nos dados.
- Conferência: `cargo test -p eng-obras`; `tools/ponta_a_ponta/obras.py` (servidor de teste `eng-obras-servir`,
  `--features servir`). No Wine o programa abre e cria o banco; a janela só se confere no Windows (WebView2).
- Android (17/12, pedido do Denys): `JFObras.apk` (1.0.0, arm64), publicado junto no ramo `instaladores`. O
  `apps/obras` virou biblioteca (`lib.rs`, `run` com `mobile_entry_point`) + `main.rs`. No Android os dados ficam na
  pasta do aplicativo (`app_data_dir`; o `cno.zip` em `cno`, por `ENG_CNO_DIR`), os certificados vêm do
  `webpki-roots` e o Google Maps abre pelo `opener`. Projeto Android versionado em `apps/obras/gen/android`
  (assinatura por `ENG_OBRAS_ASSINATURA`; a chave está em `/tmp/claude-0/segredos/jf-obras.{jks,properties}` e foi
  mandada ao Denys para guardar). Build: `scripts/build-obras-android.sh` (SDK em `/home/claude/android`). Telas no
  celular: as abas embaixo e as obras em cartões (`obras.py`, passo 6). Validade de 90 dias, como no Windows.

## Fase 24 — fontes novas no Raio-X, segunda entrega (17/12)
- Requisitos: `docs/acabamento/fase-24.md` (F24-R01 a F24-R07, todos aceitos).
- `eng-fontes`: `diario_jf.rs` (Atos do Governo de Juiz de Fora), `transparencia.rs` (precisa da chave do Denys,
  `[validacao] transparencia_chave`), `commoncrawl.rs`. CRM: `dossie/publicas.rs`, `dossie/vagas.rs`, o Common Crawl em
  `pesquisa/pesquisador.rs`. ERP: o diário de JF em `lugar/vizinhanca.rs`.
- Bases novas (migração 0031) em `crates/prospeccao/src/dossie/bases/`: `ibama.rs`, `escolas.rs`, `emprego.rs` (RAIS e
  Caged pelo FTP: `ftp.rs`, 7z pelo `sevenz-rust2`), `cat.rs`, o SQL em `fase24_repositorio.rs` e o painel em `painel.rs`
  (tela `SetoresCidade.svelte`, comando `bases_setores`).
- Conferência: `fase24.py` (portais e FTP de teste; precisa do `pyftpdlib` e do `7z`), `crates/core/tests/bases_fase24.rs`,
  `cargo test -p eng-prospeccao f24_r06_cat_de_verdade -- --ignored` (as CAT de verdade).
- Em 14 a 17/12 o espaço de trabalho foi refeito: sumiram o `target`, a pasta `/tmp/claude-0/e2e8` e as duas chaves de
  fora do repositório. As configs do e2e8 foram refeitas à mão (`embutido = false` e `[conexao]`). Sem a chave dos
  complementos, o instalador do ERP sai sem o pacote do Financeiro (o 1.6.0 publicado segue igual).


## Fase 23 — fontes novas no Raio-X, primeira entrega (13/12)
- Requisitos: `docs/acabamento/fase-23.md` (F23-R01, R02, R07, R08; R03 já existia; o resto passou para a fase 24).
- Crate nova `crates/fontes` (`eng-fontes`): `obrasgov.rs`, `diarios.rs` (Querido Diário), `predio.rs` (Overpass).
- CRM: `crates/prospeccao/src/dossie/publicas.rs`; o filtro `so_condominios` da campanha. ERP: `lugar/vizinhanca.rs`.
- Daqui, só o Obrasgov.br responde; o Overpass e o Querido Diário são testados com respostas no formato do código deles.
- Próximo: fase 24 (`docs/acabamento/fase-24.md`), em espera.
- Ambiente: a pasta `/tmp/claude-0/e2e8` foi refeita à mão (configs com `[conexao]` e o Financeiro por
  `tools/ponta_a_ponta/financeiro-e2e.sh`). Se o disco encher, o PostgreSQL cai: `service postgresql start`.


## Fase 22 — o lugar da obra: mapa, satélite com data, fotos antigas e Raio-X (entregue 12/12)
- Requisitos: `docs/acabamento/fase-22.md` (F22-R01 a F22-R06), das respostas do Denys de 12/12.
- Back-end: `erp/crates/equipamentos/src/lugar/` (`fontes.rs` Esri/IBGE/altitude/OSM, `fornecedores.rs` Esri/Mapbox/Google,
  `raio_x.rs`, `repositorio.rs`) e `comandos_lugar.rs`; migração 0022; `[mapas]` no `eng-erp.toml` (`ConfigMapas`).
- Tela: `app/src/erp/telas/obra/` (LugarDaObra, MapaDaObra, RaioXObra, ConfigMapas, `lugar.ts`); a CSP do instalador
  libera as imagens do Esri, do Mapbox e do Google.
- Conferência: `fase22.py` (internet de verdade; confere também pela CSP do instalador com `servir_csp_erp.py`);
  `cargo test -p eng-erp-equipamentos f22_fontes -- --ignored` testa as fontes reais.
- Próximo: fase 23, as fontes novas da lista do Denys (12/12) no Raio-X dos leads e da obra.

## Fase 21 — o botão Áreas no lugar do menu do topo (entregue 12/12)
- Requisitos: `docs/acabamento/fase-21.md` (F21-R01 a F21-R03), aceitos pelas respostas do Denys de 12/12.
- `app/src/lib/ui/MenuSuperior.svelte`: o botão Áreas, o nome da tela aberta e o painel de blocos; as seções e a
  tela aberta saem de `app/src/lib/ui/areas.ts` (testado). Os dois programas passam os mesmos `grupos` de antes.
- `tools/ponta_a_ponta/fase21.py` confere o ERP e o CRM; a revisão abre o painel no lugar dos grupos.
- Publicado: CRM 2.50.0 e ERP 1.22.0 (Financeiro 1.6.0 e Eng Campo 1.10.0 iguais).

## Fase 20 — os modelos prontos da locação completos (entregue 12/12)
- `erp/crates/inspecao-base/src/modelos_prontos.rs`: mini grua, elevador e balancim completos; `grua()` novo, no fim da
  lista (o celular guarda o pronto pela posição: -101 - posição; não reordene). `.obra()` marca a pergunta da obra.
- Publicado: ERP 1.21.0 e `EngCampo.apk` 1.10.0 (CRM 2.49.1 e Financeiro 1.6.0 iguais).

## Fase 19 — a tela de blocos e os ícones com personalidade (entregue 12/12)
- Requisitos: `docs/acabamento/fase-19.md` (F19-R01 a F19-R03), aceitos pelo Denys depois da prova visual.
- Ícones: `app/src/lib/ui/icones-app.json` (desenho e cores, a fonte única), `iconesApp.ts` (põe as cores
  `--app-<cor>` na página), `IconeApp.svelte`; o menu do topo usa `ICONE_DO_CAMINHO`.
- Blocos: `app/src/lib/ui/Blocos.svelte`; as regras em `app/src/erp/blocos.ts` e `app/src/modulos/painel/blocos.ts`,
  com os mesmos painéis do "Precisa de você" (sem comando novo no servidor).
- Publicado no ramo `instaladores`: CRM 2.49.1, ERP 1.20.1, Financeiro 1.6.0 e `EngCampo.apk` 1.9.1.
- 1.9.0 no A57 (12/12): os ícones sumiram. O Tauri põe nonce no style-src da CSP, e isso anula o 'unsafe-inline':
  a tag <style> criada na hora foi recusada. Regra: estilo dinâmico só por `style:` (CSSOM), nunca <style> criado
  em execução. `tools/ponta_a_ponta/fase19.py` serve o Eng Campo com essa CSP (`servir_csp.py`).

## Fase 18 — as pendências da obra e as do dono do equipamento (entregue 11/12)
- Requisitos: `docs/acabamento/fase-18.md` (F18-R01 a F18-R04), aceitos pelas respostas do Denys de 11/12.
- `Responsavel` (dono | obra) em `inspecao-base/src/checklist.rs`: na pergunta do modelo (o padrão), no item
  respondido, na pendência fora do checklist, na resposta à pendência (a troca) e na `Pendencia` (coluna nova,
  migração 0021; as antigas ficam "dono").
- PDF: `DadosRelatorio.dono` (o nome nos títulos) e `so_da_obra()`; o resumo em duas listas (`blocos/fim.rs`).
- Relatório da obra: `relatorio_da_obra.rs` (ERP, gerado na hora, não vira documento) e `so_da_obra` no PDF do celular.
- Publicado no ramo `instaladores`: ERP 1.19.0 e `EngCampo.apk` 1.8.0 (CRM 2.48.0 e Financeiro 1.6.0 iguais).
- Aberto: o Eng Campo 1.8 no A57.

## Fase 17 — em espera (11/12), decisão do Denys
- Ele deixou para mais à frente. Caminhos estudados no arquivo da fase: Tailscale (recomendado), Google Drive, AWS
  (recusado: cobra depois de 6 meses). Regra permanente em `AGENTS.md`: a sincronia do Eng Campo fica trocável.
- `docs/acabamento/fase-17.md` (F17-R01 a F17-R05, todos "proposto"): a conta Google no ERP e no celular (escopo
  `drive.appdata`), a sincronia pela caixa do Drive fora do escritório, os pacotes cifrados com a chave do pareamento,
  o pareamento sem a mesma rede e o roteiro do projeto gratuito no Google Cloud.
- O Denys não pode pagar API nem mensalidade; a conta é um Gmail pessoal. O app precisa ser publicado (política de
  privacidade no site da DPG), senão a autorização vence a cada 7 dias.
- Validado pelo Denys em 11/12: o Eng Campo 1.7 no Galaxy A57 (agora o celular dele, no lugar do M52), os modelos
  prontos e o laudo padrão, o Eng CRM e o Financeiro no Windows. Falta: o ERP no Windows (ele não marcou).

## Fase 16 — o histórico, o laudo e os modelos no celular (entregue 10/12)
- Requisitos: `docs/acabamento/fase-16.md` (F16-R01 a F16-R04). Etapas e decisões: **`docs/acabamento/plano-fase-16.md`**.
- A inspeção (ERP e celular) começa pelas "Pendências da última visita": cada uma pede Corrigido ou Ainda pendente
  antes de concluir. O celular avisa quando a última inspeção ainda espera a importação.
- Eng Campo 1.7: o histórico do equipamento com os PDFs (descem na primeira vez que abre), o laudo técnico (o PDF com
  o número provisório até o ERP dar o LAU) e o ícone Modelos (o modelo do zero ou de um pronto, a prévia em PDF no
  aparelho e o tipo novo). Tudo entra pelo "Vindos do celular" (mudanças `laudo`, `modelo_novo`, `modelo_editado`,
  `tipo_novo`; migração 0020).
- Publicado no ramo `instaladores`: CRM 2.48.0, ERP 1.18.0, Financeiro 1.6.0 e `EngCampo.apk` 1.7.0 (versionCode
  1007000, a mesma assinatura). No Wine: o instalador registrou 1.18.0, o EngERP.exe instalado é igual ao da saída e
  `--version` diz "Eng ERP 1.18.0".
- Abertos: (1) o Eng Campo 1.7 no M52 (a prévia e o PDF do laudo no leitor do Android); (2) os "gatilhos mentais"
  esperam a resposta do Denys.

## Fase 15 — o Eng Campo mais independente (entregue 08/12)
- Requisitos: `docs/acabamento/fase-15.md` (F15-R01 a F15-R05). Etapas e decisões: **`docs/acabamento/plano-fase-15.md`**.
- O celular abre na tela de ícones (Equipamentos, Clientes, Obras, Inspeções, Para enviar, Ajustes); o voltar do
  Android volta uma tela. Clientes e Obras com lista, ficha e cadastro; a obra com o GPS (endereço pelo OpenStreetMap)
  e "Abrir no mapa". "Corrigir" no alto do equipamento troca também o dono. A inspeção (da fila ou do ERP) é corrigida
  no celular; a do ERP vira `inspecao_corrigida` e, aceita, ganha o PDF como revisão nova.
- Publicado no ramo `instaladores`: CRM 2.48.0, ERP 1.17.0, Financeiro 1.6.0 e `EngCampo.apk` 1.6.0 (versionCode
  1006000, a mesma assinatura, com as permissões de localização). No Wine: o instalador registrou 1.17.0, o EngERP.exe
  instalado é igual ao da saída e `--version` diz "Eng ERP 1.17.0".
- Abertos: (1) o Eng Campo 1.6 no M52 (o GPS, a permissão de localização e o voltar do Android); (2) os "gatilhos
  mentais" esperam a resposta do Denys.

## Fase 14 — o resumo das pendências e a pendência fora do checklist (entregue 07/12)
- Requisitos: `docs/acabamento/fase-14.md` (F14-R01 e F14-R02). Etapas e decisões: **`docs/acabamento/plano-fase-14.md`**.
- O relatório termina com a lista numerada das pendências em aberto (o bloco "Resumo das pendências", antes das
  assinaturas; os modelos gravados ganharam o bloco pela migração 0018).
- Na inspeção (ERP e Eng Campo), "Acrescentar pendência" abre a pendência fora do checklist, com a categoria (seção do
  checklist ou nova) antes do texto.
- Publicado no ramo `instaladores`: CRM 2.48.0, ERP 1.16.0, Financeiro 1.6.0 e `EngCampo.apk` 1.5.0 (versionCode
  1005000, a mesma assinatura). No Wine: o instalador registrou 1.16.0 e `--version` diz "Eng ERP 1.16.0".
- Abertos: (1) o Eng Campo 1.5 no M52 junto com o ERP 1.16 (o 1.4 não conhece o bloco novo); (2) os "gatilhos
  mentais" esperam a resposta do Denys.

## Fase 13 — o Eng Campo antes de parear (entregue 07/12, ERP 1.15.0 e Eng Campo 1.4.0)
- Requisitos: `docs/acabamento/fase-13.md` (F13-R01 a F13-R03). Etapas e decisões: **`docs/acabamento/plano-fase-13.md`**.
- Eng Campo 1.4: "Começar sem o computador" no primeiro uso (empresa, RT e CREA opcionais para o PDF), os oito modelos
  prontos como tipos no equipamento novo, a inspeção pelo pronto e o envio sozinho logo depois de parear.
- ERP 1.15: ao aceitar, o equipamento de modelo pronto entra no tipo que já usa esse modelo, ou o ERP cria o modelo e o
  tipo (com a auditoria); a inspeção fica com o modelo do tipo.
- Publicado no ramo `instaladores`: CRM 2.48.0, ERP 1.15.0, Financeiro 1.6.0 e `EngCampo.apk` 1.4.0 (versionCode
  1004000, a mesma assinatura). No Wine: o instalador registrou 1.15.0, o EngERP.exe instalado é igual ao da saída e
  `--version` diz "Eng ERP 1.15.0". `publicar-instaladores.sh` agora usa o protocolo 1 do git e para se o push falhar.
- Abertos: (1) o Eng Campo 1.4 no M52 (o primeiro uso sem parear e o envio ao parear); (2) o Denys conferir os
  modelos prontos com as normas; (3) os "gatilhos mentais" (29/11) esperam a resposta dele.

## Fase 12 — o laudo técnico da inspeção (entregue 03/12)
- Requisitos: `docs/acabamento/fase-12.md` (F12-R01 a F12-R04). Etapas e decisões: **`docs/acabamento/plano-fase-12.md`**.
- ERP 1.14: "Laudo técnico" na inspeção (conclusão sugerida, parecer, recomendações, prévia, emitir e emitir de novo
  com revisão do documento), o laudo no modelo de checklist (bloco Conclusão) e na ficha do equipamento.
- Publicado no ramo `instaladores`: CRM 2.48.0, ERP 1.14.0, Financeiro 1.6.0 e Eng Campo 1.3.0 (os três sem
  mudança). No Wine: o instalador registrou 1.14.0, o EngERP.exe instalado é igual ao da saída e `--version` diz
  "Eng ERP 1.14.0".
- Abertos: (1) o Denys conferir o texto do laudo padrão (objetivo, metodologia) e os modelos prontos com as normas;
  (2) o Eng Campo 1.3 no M52; (3) os "gatilhos mentais" (29/11) esperam a resposta dele.

## Fase 11 — modelos de checklist e o relatório do jeito do Denys (entregue 03/12)
- Requisitos: `docs/acabamento/fase-11.md` (F11-R01 a F11-R07; o R07, dos temas, entrou a pedido em 02/12).
  As etapas, as decisões e como conferir: **`docs/acabamento/plano-fase-11.md`**.
- ERP 1.13: Equipamentos → Modelos de checklist (perguntas com formato, assinaturas pedidas, relatório com blocos e
  prévia, temas prontos e "Meus temas", biblioteca de imagens, oito modelos prontos); o tipo escolhe o modelo; o logo
  do cliente na ficha (aba Equipamentos). Eng Campo 1.3: os formatos, a assinatura com o dedo e o PDF pelo modelo.
- Publicado no ramo `instaladores`: CRM 2.48.0 (sem mudança), ERP 1.13.0, Financeiro 1.6.0 (sem mudança) e
  `EngCampo.apk` 1.3.0 (versionCode 1003000, a mesma assinatura). No Wine: o instalador do ERP registrou 1.13.0, o
  EngERP.exe instalado é igual ao da pasta de saída e `--version` diz "Eng ERP 1.13.0".
- Abertos: (1) o Denys conferir os modelos prontos com as normas em vigor; (2) o Eng Campo 1.3 no M52 (a assinatura
  com o dedo e o PDF no aparelho); (3) o pedido dos "gatilhos mentais" (29/11) ainda espera a resposta dele.


## Fase 10 — mais bases públicas (entregue 29/11)
- Requisitos: `docs/acabamento/fase-10.md` (F10-R01 a F10-R08; o R06, da Prefeitura de JF, saiu: o Denys quis o CNO).
  As fontes, as decisões e como conferir: **`docs/acabamento/plano-fase-10.md`**.
- Eng CRM 2.48: CEIS/CNEP (aviso na ficha), RNTRC, Cadastur e equipamentos do CNES em Configurações → Bases públicas;
  o CNO no Raio-X; "Está na base" na campanha. ERP 1.12: Catálogo → Importar o SINAPI e "Buscar no SINAPI".
- Publicado no ramo `instaladores`: CRM 2.48.0, ERP 1.12.0, Financeiro 1.6.0 e `EngCampo.apk` 1.2.0 (sem mudança).
- Abertos: (1) o Denys conferir a primeira importação real de cada base (as colunas do RNTRC e do Cadastur não são
  documentadas; se faltar coluna, a mensagem diz quais o arquivo tem); (2) o pedido dos "gatilhos mentais" nas
  vendas (29/11): perguntado se é um guia para ele ou a IA do Eng CRM escrevendo com eles.


## Fase 9 — o Cadastro Nacional de Obras (CNO) (entregue 28/11)
- Requisitos: `docs/acabamento/fase-9.md` (F9-R01 a F9-R04, feita). Tudo o que foi feito, a fonte (o `cno.zip` aberto
  da Receita), as decisões e como conferir: **`docs/acabamento/plano-fase-9.md`**.
- Eng CRM 2.47: Prospectar → "Obras do CNO" (as cidades escolhidas, "Tenho interesse" vira oportunidade com origem
  "Obra nova (CNO)"). ERP 1.11: o número do CNO na obra, "Conferir no CNO" e o aviso do Hoje. Eng Campo 1.2: o campo
  do número na obra. O crate novo `crates/cno` (`eng-cno`) baixa e lê o arquivo para os dois.
- Publicado no ramo `instaladores`: CRM 2.47.0, ERP 1.11.0, Financeiro 1.6.0 (sem mudança) e `EngCampo.apk` 1.2.0.
- Abertos: (1) o Denys conferir o download de verdade do `cno.zip` (cerca de 300 MB) e se as colunas batem (os nomes
  vieram da documentação; se faltar coluna, a mensagem diz qual); (2) os abertos da fase 8 abaixo.


## Fase 8 — inspeção de equipamentos em obra, pelo celular (26/11: ERP 1.9.0; 27/11: ERP 1.10.0 + Eng Campo 1.1.0)
- Requisitos: `docs/acabamento/fase-8.md` (F8-R01 a F8-R14, feita). Tudo o que foi feito, as decisões e como retomar:
  **`docs/acabamento/plano-fase-8.md`** (a etapa G é a do 1.10/1.1).
- 27/11 (F8-R11 a F8-R14, pedido do Denys): o Eng Campo 1.1 cria obra, cliente e equipamento na rua, muda de obra,
  marca a saída, corrige e anexa, sem internet; o ERP 1.10 guarda em "Vindos do celular" e só grava quando o RT aceita
  ("Criar novo" ou "É o mesmo que"); a aba Arquivos do equipamento (ART, livro, manual) vai para o celular.
- Publicado no ramo `instaladores`: CRM 2.46.0 (sem mudança), ERP 1.10.0, Financeiro 1.6.0 (sem mudança) e `EngCampo.apk` 1.1.0. Antes (27/11: o 1.0.2 corrigiu a
  câmera do QR não abria e o aviso dizia "[object Object]" — faltava pedir a permissão; ver o plano, etapa F; o 1.0.3 mostra o
  "conectando" e o erro do pareamento fixo na tela, com o que conferir; o 1.0.4 lê o QR pela página, sem o plugin
  `barcode-scanner`, que dava "Attempt to invoke virtual method" no M52 — pareou no M52; o 1.0.5 tira a tela de baixo das barras do
  Android 15, em `MainActivity.kt`).
- Abertos: (1) o Denys conferir o Eng Campo 1.1 no Galaxy M52 (criar na rua, inspeção do novo, PDF, compartilhar, abrir o manual, sincronia e "Vindos do celular");
  (2) o F8-R10 (Mitra): rodar o Mitra ao lado assinando o link `.ics` ou trazer as vistas dele para dentro — o Denys
  decide; (3) a chave do APK (`/tmp/claude-0/segredos/eng-campo.{jks,properties}`) foi mandada ao Denys para guardar.
- Para refazer o APK: ver a etapa E4 do plano (SDK em `/home/claude/android`, `node tauri android build` em
  `erp/apps/campo`, `ENG_CAMPO_ASSINATURA`). O `target-windows` existe de novo (build do 1.9).

## Acabamento por fases (`docs/acabamento/`) — fase 7 entregue (CRM 2.46.0 + ERP 1.8.0 + Financeiro 1.6.0); as sete feitas
- Cada fase tem um arquivo `docs/acabamento/fase-N.md` com requisitos `FN-Rxx` escritos no estilo ASD-STE100 (regras e
  glossário em `docs/acabamento/LEIA-ME.md`). `tools/rastreio.py --conferir` recusa texto fora da regra, teste que cita
  requisito que não existe ou não foi aceito, commit da fase sem código, fase feita sem teste; `--entrega N` antes do
  instalador. Gancho: `git config core.hooksPath scripts/hooks` (commit-msg). O CI roda o `--conferir`.
- Fase 3 feita: peças em `$lib/ui/ficha/{CabecalhoFicha,BarraEtapas}.svelte`, `erp/etapas.ts`, `erp/ficha.ts`,
  `erp/ui/{Historico,MoverProjeto}.svelte`, `erp/telas/cliente/`, `erp/telas/projetos/ResumoProjeto.svelte`, comandos
  `auditoria_de` (núcleo, `comandos/historico.rs`) e `parceiro_parecidos`; Financeiro com seis abas e `montar(…,
  'cadastros')` na engrenagem; `.so-leitura` no `app.css` para a ficha só de leitura. Ponta a ponta:
  `tools/ponta_a_ponta/fase3.py` (rodar no ERP zerado com `so-erp.sh`; o `modais.py` usa os dados dele).
- Fase 4 feita: `modulos/painel/hoje.ts` e `inicio.ts` (lista, tela inicial), `$lib/pendencias.ts` e
  `$lib/ui/Sininho.svelte` (comuns), oportunidade e proposta no molde de ficha, funil em colunas flexíveis, números que
  abrem a lista. Ponta a ponta: `tools/ponta_a_ponta/fase4.py` (CRM zerado com `zerar.sh`).
- Fase 5 feita: o ERP dono do catálogo e do preço. CRM: `catalogo::erp` (cópia, conferência, junção),
  `integracao::v2` (contratos do ERP, orçamento do ERP), rotas `PUT /integracao/v2/*`, migração 0028. ERP:
  `eng-erp-integracao::v2` (manda catálogo e contratos, traz a empresa), `/clientes/do-crm/:id`, `--rota` no EngERP.exe.
  Atalho: `eng_protocolo::abrir_o_outro`. Ponta a ponta: `fase5.py` (rodar com `ENG_PASTA_OUTRO=/tmp/claude-0/e2e8/outro`
  antes do `zerar.sh`).
- Fase 6 feita: o mesmo visual. `$lib/situacao.ts` (cinco cores; o azul é o token `--azul`, não o acento),
  `t-pagina`/`t-cartao`/`t-texto`/`t-legenda` no `app.css`, `$lib/ui/lista/MoldeLista.svelte` (listas dos dois e
  `embutida` no Financeiro), `$lib/ui/icones.ts` (uma família; o `erp/ui/Icone.svelte` saiu), `erp/criar.svelte.ts` +
  `erp/ui/criar/` (janela curta de criar; `/…/novo` vira `telas/CriarPelaRota.svelte`). Conferência:
  `revisao.py erp|crm` (claro e escuro, 1366 e 1920; sai com 1 se houver o que apontar), `fase6.py`, `icones.test.ts`,
  `situacao.test.ts`. Antes da revisão do ERP: `ENG_CHAVE_COMPLEMENTOS=… bash tools/ponta_a_ponta/financeiro-e2e.sh`
  (senão o ERP dos testes usa o Financeiro velho). Correção fora da fase: o pedido largado ao complemento
  (`complementos/processo.rs`, `resposta_de`).
- Sobra para limpar depois: o ramo "novo" das telas Orcamento, OrdemServico e Parceiro (sem id) e a prop `projeto`
  delas ficaram sem uso com a janela curta (o Contrato e a OS ainda usam o ramo para "do orçamento" e "do contrato").
- Fase 7 feita: instaladores e primeira abertura. Imagens dos três por `erp/instalador/gerar_imagens.py` (o
  Financeiro tem `imagens-financeiro/`); macros `Etapa`/`Detalhe` nos três `.nsi` (o detalhe põe
  `SetDetailsPrint listonly` de novo porque o nsExec volta o modo); `tools/ponta_a_ponta/instaladores.py` confere os
  arquivos e, com `--wine CRM.exe ERP.exe FIN.exe`, instala pela tela (Xvfb :77, cliques com xdotool) e fotografa
  cada página em `/tmp/claude-0/f7/fotos`. Assistente: `$lib/ui/assistente/MoldeAssistente.svelte`,
  `erp/assistente.svelte.ts` + `erp/ui/assistente/`, `modulos/sistema/assistente.svelte.ts` +
  `modulos/sistema/assistente/`; comandos `primeira_abertura_ver/marcar` (`eng-sistema`; `Contexto::mudar_config`).
  Os scripts dos testes (`subir.sh`, `so-crm.sh`, `so-erp.sh`) marcam a primeira abertura como feita; `fase7.py`
  desmarca para testar. Abertura: `$lib/abertura.ts`.
- **As sete fases estão feitas.** Coisa nova entra como fase nova em `docs/acabamento/` (requisitos "proposto" até o
  Denys aceitar).
- Depois de reiniciar o espaço de trabalho: `service postgresql start` e `mkdir -p /run/user/0`. O disco é curto:
  `target-windows` (cerca de 8 GB) pode ser apagado entre as entregas.
- Wine depois de reiniciar o espaço de trabalho: `mkdir -p /run/user/0 && chmod 700 /run/user/0` (sem a pasta, o Wine 9
  cai com "free(): invalid pointer").

## Banho de loja (ADR 0049) — fases 1 a 3 entregues (Eng CRM 2.42, ERP 1.4, ERP 1.5 + Financeiro 1.4)
- O plano com o Denys é o documento "Eng — banho de loja: diagnóstico de UX e plano" (Claude Docs). Fases: CRM 2.42
  (navegação) → ERP 1.4 (menu, Hoje, tela inicial escolhível, Ctrl+K, sininho, mapa como vista) → ERP 1.5 +
  Financeiro 1.4 (fichas em leitura, caminho no topo, aviso de duplicado) → acabamento dos dois + o ERP dono do
  catálogo e do preço com os dois instalados (mexe na ligação, aprovado) → instaladores (três, mesma cara) e assistente
  da primeira abertura.
- Peças da 2.42: `aba` em `$lib/roteador` + `abasDoConjunto`/`teclasDasAbas` em `modulos/rotas.ts` +
  `$lib/ui/AbasDaSecao.svelte` (o App desenha as abas acima da tela); Configurações em lista lateral
  (`modulos/sistema/telas/Configuracoes.svelte`, `ConfigEscritorio.svelte`, `ConfigBanco.svelte`).
- **ERP 1.4 (fase 2) feito:** menu novo, engrenagem (`erp/telas/Configuracoes.svelte`), Hoje (`erp/telas/Hoje.svelte`
  + `erp/hoje.ts`), sininho (`erp/ui/Sininho.svelte`), recentes/fixados/tela inicial (`erp/recentes.ts`), busca no
  Ctrl K (`erp/busca.ts` + `buscador` da `Paleta`), mapa dos projetos (`projeto_mapa`). A 1.5 + Financeiro 1.4 (fase 3)
  está no alto.
- O repositório agora é `EngenhariaDPG/ENG-CLAUDE` (o `origin` antigo redireciona). Build de teste:
  `CARGO_TARGET_DIR=/home/claude/src/target CARGO_PROFILE_DEV_DEBUG=0` (sem debuginfo: o disco é curto); Windows: `CARGO_TARGET_DIR=/home/claude/src/target-windows`.

## O código mora no GitHub: `muitozika12/eng-claude` (privado), ramo `main`
- Em 15/11 o espaço de trabalho na nuvem reiniciou e levou a cópia local e o trabalho não salvo. O repositório foi
  refeito a partir do `eng-erp-0.6.0-fonte.zip` entregue (sem o histórico antigo) e enviado ao GitHub. **Toda versão
  vai para lá (commit + push) antes da entrega.** A chave privada dos complementos nunca entra no repositório (fica com
  o Denys; o build lê de `ENG_CHAVE_COMPLEMENTOS`).
- Ambiente do zero (Ubuntu): `apt-get install pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev
  librsvg2-dev libssl-dev libsoup-3.0-dev mingw-w64 nsis zip p7zip-full`; `rustup target add x86_64-pc-windows-gnu`;
  Wine para conferir o instalador: `dpkg --add-architecture i386 && apt-get update && apt-get install wine64 wine32:i386`
  e um prefixo novo com `wineboot -i`; PostgreSQL: `pg_ctlcluster 16 main start` e a senha do `postgres` em `eng`
  (`ENG_TEST_PG='postgres:eng@127.0.0.1:5432'`); `cd app && pnpm install --frozen-lockfile`.
- Só o complemento: `cargo build --release --target x86_64-pc-windows-gnu -p eng-erp-financeiro`, telas com
  `pnpm build:financeiro`, `eng-erp-assinar assinar <pasta> <chave> financeiro <versão> eng-erp-financeiro.exe
  telas/financeiro.js telas/financeiro.css` e `makensis -DVERSAO=<v> -DORIGEM=<pasta> erp/instalador/financeiro.nsi`.

## Eng ERP 1.2 — Projetos (E10, ADR 0047) + Financeiro 1.3
- Crate `erp/crates/projetos` (LEIA-ME lá): cronograma (só conta), modelo, repositório (vista `projeto.membro`),
  serviço, comandos; migração `erp/migrations/0008_projetos.sql`; `resultado_projeto` no núcleo.
- Financeiro 1.3: `erp/complementos/financeiro/migrations/0003_projetos.sql`, `fin_projeto` (tipos em
  `eng_erp_complemento::origem::{FinanceiroProjeto, TituloDoProjeto}`).
- Telas: `app/src/erp/telas/{Projetos,Projeto}.svelte`, `telas/projetos/`, `ui/{NovoProjeto,ProjetoDe,ProjetosDoCliente}`.
- Teste no navegador: `tools/ponta_a_ponta/so-erp.sh` + `projetos.py` (o complemento de teste precisa ser reassinado
  com `eng-erp-assinar assinar` depois de mudar o binário ou as telas).

## Eng ERP 1.1 — Documentos (GED) (E9, ADR 0046)
- Crate `erp/crates/documentos` (LEIA-ME lá): `modelo.rs`, `repositorio.rs`, `servico.rs`, `pendentes.rs`,
  `comandos.rs`; migração `erp/migrations/0007_documentos.sql`; módulo `documento` em `nucleo/src/modulos.rs`.
- Telas: `app/src/erp/telas/{Documentos,Documento}.svelte`, `telas/documentos/{comum.ts,Ficha.svelte}`,
  `ui/{NovoDocumento,DocumentosDe,VerArquivo}.svelte`; quadro nas telas do cliente, contrato, OS e orçamento.
- Abrir arquivo: `eng_sistema::abrir::arquivo`; servidor do navegador aceita corpo até 140 MB.
- Teste no navegador: `tools/ponta_a_ponta/so-erp.sh` (só o ERP, zerado) e `documentos.py`.

## Eng ERP 1.0 + Eng CRM 2.39 (E8, ADR 0045) — entregue
- Resultado do contrato: `erp/crates/nucleo/src/comandos/resultado.rs` (`resultado_contrato`), cartão no Contrato.
- Manual: `erp/MANUAL.md` (Instalar e atualizar; Passo a passo do pedido ao dinheiro); Ajuda imprime o manual inteiro.
- Gestão: `app/src/erp/ui/PopupGestao.svelte` + `crm_previa_legado`; venda sem itens: `modelo::com_itens`.
- Depois da 1.1: a lista de ideias dos ERPs de serviço espera o Denys.

## Publicar os instaladores (links do README)
- `scripts/publicar-instaladores.sh <Eng-x-setup.exe> <EngERP-x-setup.exe> <EngERPFinanceiro-x-setup.exe>`: força o
  ramo `instaladores` com um commit só (nomes fixos `EngCRM-setup.exe`, `EngERP-setup.exe`,
  `EngERPFinanceiro-setup.exe`, o `VERSOES.md` e o fluxo `scripts/release-instaladores.yml`). O push dispara o GitHub
  Actions, que recria a Release `instaladores` com os três arquivos (a sessão não pode criar Releases direto: 403; o
  Actions pode). Os links do README apontam para `releases/download/instaladores/…`. Rodar a cada versão entregue.
- Pontos a pontas e revisão das telas: `tools/ponta_a_ponta/` (LEIA-ME lá).

## Eng ERP 0.8 + Financeiro 1.2 (E7, ADR 0044)
- Prumo: motor `crates/assistente` com `Perfil` (`PERFIL_CRM`); o do ERP em `erp/crates/nucleo/src/prumo/`
  (`ferramentas.rs` 18 ferramentas, `traducao.rs`, `mod.rs` com `executar`), comandos em `src/comandos/prumo.rs`,
  manual `erp/MANUAL.md`. A tela `app/src/lib/prumo/Prumo.svelte` recebe `programa`, `apresentacao`, `sugestoes`,
  `chave` (ERP: `app/src/erp/App.svelte`).
- Sugestões: crate `erp/crates/sugestoes` (LEIA-ME lá: `itens.rs`, `textos.rs`, `nota.rs` com `pdf-extract`);
  comandos `sugestao_*` em `erp/crates/nucleo/src/comandos/sugestoes.rs`; telas `app/src/erp/ui/SugestaoTexto.svelte`,
  `telas/orcamento/SugerirItens.svelte`, botões em Orcamento, os/Constatacoes, Contrato; Financeiro `TituloForm`
  ("Ler a nota").
- Testes: `erp/crates/nucleo/tests/{prumo,sugestoes}.rs` (IA falsa com axum; `ENG_CONFIG` próprio — nunca gravar na
  config da máquina). Ponta a ponta: `/tmp/claude-0/e2e9/{t9.py,ia_falsa.py (porta 8797),nfe-exemplo.xml,nfse-exemplo.pdf}`
  sobre o banco do e2e8 (o `eng-erp.toml` do e2e8 ganhou `[ia] url_externa`).
- Telas do ERP na largura da janela desde a 0.7.1 (`w-full px-6 py-5`, como o CRM 2.34).
- **Próximo: 1.0 (E8)** — manual completo, revisão de ponta a ponta, instalador final.

## Eng ERP 0.7 + Eng CRM 2.38 (E6, ADR 0043)
- O Comercial virou **Eng CRM** (só o nome; identidade igual). Tipos do contrato v1 em `crates/protocolo/src/integracao_v1.rs`.
- ERP: crate `erp/crates/integracao` (LEIA-ME lá): migração `erp/migrations/0006_integracao.sql`; `sincronia.rs` (conversa:
  carga, avisos desde o começo com janela de 30 dias para pedidos, fila), `entrada.rs`, `acoes.rs`, `saida.rs`, `legado.rs`,
  `servico.rs`, `comandos.rs`; núcleo `src/comandos/crm.rs` (`crm_conversar`, `crm_importar_legado`) e a tarefa de 1 min
  em `app.rs`; teste `erp/crates/nucleo/tests/crm.rs` (Eng CRM simulado com axum). Tela `app/src/erp/telas/EngCrm.svelte`
  (rota `/crm`, Vender → "Do Eng CRM"), card no Início e em Configurações.
- CRM: `crates/crm/src/integracao/{mod,entrada,repositorio}.rs` (`orcar`, `pedir_orcamento`, `legado`, aviso `proposta`
  move o funil); rota `/integracao/v1/legado`; comando `integracao_orcar`; botão "Orçar no ERP" em `OportunidadeVer`.
- Ponta a ponta com os dois de verdade: `/tmp/claude-0/e2e8/{zerar.sh,subir.sh,t.py}` (CRM `eng serve :8788`, porta de
  integração 8794 com a chave no `eng.toml`; ERP `eng-erp serve :8799` com o Financeiro 1.1.1 assinado). Achou e corrigiu:
  pedido feito antes de ligar o ERP se perdia; orçamento sem preço no catálogo.
- Ficou para depois (ADR 0043 §6): a porta própria do ERP para o Eng Projetos.
- `app/node_modules` agora é instalação própria (`CI=true pnpm install --frozen-lockfile`), não mais link.

## Eng ERP Financeiro 1.1 (ADR 0042)
- Regras fiscais como dados com data de início (`regime`, `faixa_simples`, `tributo`, `retencao`, `receita_anterior`);
  `src/fiscal/` (modelo, apuração, retenções, serviço), `src/conciliacao/` (OFX, sugestões, serviço),
  `src/relatorios/` (DRE, cobrança), `src/anexos.rs`, `src/contador.rs`; comandos em `src/comandos/{fiscal,
  conciliacao,relatorios}.rs`; teste com banco `tests/fiscal.rs`. Telas: `Conciliacao`, `Cobranca`, `Impostos`
  (+ `telas/impostos/*`), `Dre`, `Contador`; anexos no `TituloDetalhe`, retenções no `TituloForm`, "folha" na categoria.
- Funciona com o ERP 0.6.0 sem mudança. Na 1.1.1 (com o ERP 0.7) a competência da parcela vem na origem. Pendente: os
  custos das OS (resultado por contrato).
- O Comercial vai virar o **Eng CRM** (pedido do Denys em 15/11): troca de nome na tela, no atalho e no instalador,
  sem mudar a identidade do programa (continua atualização da mesma instalação).

## Eng ERP 0.1 — fundação (ADR 0040), ramo `erp-0.1`
- Produto à parte em `erp/` (ler `erp/LEIA-ME.md`). Identidade: `eng_protocolo::identidade` (`COMERCIAL`, `ERP`,
  `definir`, `atual`); o ERP chama `eng_erp_nucleo::usar_identidade_do_erp()` no começo de cada `main`.
- Base comum mexida (Comercial sem mudança de comportamento): `db::conectar_com` + `Esquema`; pastas/portas/banco pela
  identidade (`servidor_postgres::porta_padrao`, `caminho_config`, `pasta_base`); IA: `achar_modelo`,
  `achar_executavel`, `modelos_dos_outros`, `usar_modelo_de_outro`, `ConfigIa::aproveitar_outros`, `PainelIa`
  (`ia/painel.rs`, usado pelo core e pelo ERP; comando novo `ia_usar_de_outro` nos dois). `Erro::status_http`.
- Front: `$lib/canal.ts` (canal sem tipos), `$lib/api.ts` (tipos do Comercial), `src/erp/api.ts` (tipos do ERP,
  `src/erp/gerado/api.ts`); `casar` genérico; `Abertura` e `MenuSuperior` configuráveis; `ModelosDeOutros.svelte`.
  ERP: `erp.html`, `src/erp/{App.svelte,rotas.ts,tema.css,ui/Icone.svelte,telas/}`; `pnpm build:erp` → `dist-erp`.
- ERP: migração `erp/migrations/0001_fundacao.sql` (plataforma + `cadastro.empresa`), `eng-erp-cadastro`
  (`empresa::conferir`), `eng-erp-nucleo` (`App`, `comandos::registro`, `modulos`, `tests/banco.rs`), `eng-erp-servidor`
  (`eng-erp serve|componentes instalar|db parar`), `erp/apps/desktop` (`EngERP.exe`, núcleo no processo).
- Instalador: `erp/instalador/{erp.nsi,build-windows.sh,gerar_imagens.py}` → `dist-windows-erp/`.
- **0.2 (E1)**: migração `0002_cadastros_catalogo.sql`; `eng-erp-cadastro::{parceiro, custo_hora}`; crate novo
  `eng-erp-catalogo` (`servico::{modelo, custo, modelos, repositorio}`); `eng_sistema::cnpj` (saiu do eng-base);
  `campos::validar_cpf`; testes `erp/crates/nucleo/tests/{comum, cadastros.rs}`; telas `app/src/erp/telas/{Parceiros,
  Parceiro, CustosHora, Catalogo, Servico}.svelte` + `servico.ts`. Em objeto reativo do Svelte use `$state.snapshot`,
  não `structuredClone` (quebra). O CNPJ de exemplo 11.222.333/0001-81 é de uma empresa real: na evidência use dados
  fictícios digitados, não a consulta.
- **0.3 (E2)**: migração `0003_orcamentos.sql` (+ `empresa.impostos_percentual`); crate `eng-erp-orcamento`
  (`modelo`, `calculo`, `aceite`, `documento`, `repositorio`, `servico`, `comandos`); `catalogo::custo_composicao`;
  `eng_sistema::abrir` (link/pasta, comum); comandos do ERP `sistema_abrir`/`sistema_abrir_pasta`; testes
  `tests/orcamentos.rs`; telas `Orcamentos.svelte`, `Orcamento.svelte`, `telas/orcamento/*` (ItensOpcao, ResumoOpcao,
  Proposta, EnvioModal, RespostaModal, comum.ts). Proposta = HTML no iframe + "Salvar como PDF" (como no Comercial).
- **0.4 (E3)**: migração `0004_contratos.sql` (contrato, alteracao, parcela); crate `eng-erp-contrato` (`modelo`,
  `parcelas`, `origem`, `alteracao`, `mudancas`, `documento`, `repositorio`, `servico`, `comandos`); testes
  `tests/contratos.rs`; telas `Contratos.svelte`, `Contrato.svelte`, `telas/contrato/*` (Escopo, Pagamento, Parcelas,
  Totais, AlteracaoModal, EncerrarModal, comum.ts); `ui/DocumentoModal.svelte` (proposta e contrato); "Gerar contrato"
  no orçamento aceito; painel de contratos no Início. Índice do reajuste é digitado (link da Calculadora do Cidadão).
- **0.5 (E4)**: migração `0005_ordens_servico.sql` (os.ordem); crate `eng-erp-os` (`modelo`, `agenda`, `geracao`,
  `fotos`, `relatorio`, `repositorio`, `servico`, `comandos`); `App::ligar_tarefas` gera as OS dos contratos uma vez
  por dia; testes `tests/os.rs`; telas `OrdensServico.svelte`, `OrdemServico.svelte`, `telas/os/*` (Checklist,
  Apontamentos, Fotos, Constatacoes, FimModal, comum.ts); grupo "Executar" no menu; botões no contrato e no
  orçamento; OS no Início. Fotos: base64 da tela (reduzidas no navegador) → cofre (`eng_sistema::arquivos`).
- **0.6 + Financeiro 1.0 (E5)**: ADR 0041; `erp/crates/complemento` (mensagens, origens, manifesto assinado, ferramenta
  `eng-erp-assinar`; `CHAVE_PUBLICA`); `erp/complementos/financeiro` (lib + programa `eng-erp-financeiro`, migrações
  próprias, títulos, baixas, contas, categorias, despesas fixas, fluxo, sincronia); núcleo `complementos/` (achar,
  conferir, usuário próprio no banco, processo, repasse `fin_*`, origens) e comandos `complemento_*`/`financeiro_*`;
  telas `app/src/complementos/financeiro` (`pnpm build:financeiro`), `erp/telas/Financeiro.svelte` (monta o módulo do
  pacote), parcela "recebida" no contrato; instalador `erp/instalador/financeiro.nsi`. **Chave privada fora do repo**
  (a desta sessão: `/tmp/claude-0/segredos/chave-complementos-eng-erp.key`, entregue ao Denys).
- Próximo: Financeiro 1.1 (OFX, DRE, impostos e retenções com data de início, pacote do contador) e E6 (0.7) — a
  conversa com o Comercial, "Orçar no ERP", importação do Eng Gestão, preparo do Eng Projetos. Pendente no Comercial
  (2.38): a desinstalação dele pergunta se apaga a IA sem saber do ERP.

## 2.37.0 — integração com o Eng ERP (ADR 0039)
- Domínio: `crm/src/integracao/` (`contrato.rs` = contrato v1; `mod.rs` = avisos lidos da auditoria, `eventos`,
  `confirmar`, fotos, `situacao`; `entrada.rs` = avisos do ERP: contrato/OS/fatura → carteira, agenda, atividade;
  `repositorio.rs`). Migração 0026 (`crm.erp_aviso`). Parâmetros `erp_confirmado_ate`, `erp_ultimo_contato`.
- Core: `api/integracao.rs` (`IntegracaoTela`, `EstadoPorta`, métodos `integracao_*` que a porta chama); comandos
  `integracao_ver/salvar/nova_chave/refazer` em `comandos/sistema.rs`; item `funcao_erp` no quadro.
- Servidor: `eng-servidor/src/integracao.rs` (rotas `/integracao/v1/*` com `Authorization: Bearer`, `vigiar` abre e
  fecha a porta pela configuração a cada 3 s; chamado no `rodar` e no `eng serve`). `ConfigIntegracao` em
  `sistema/config.rs`.
- Tela `sistema/ConfigIntegracao.svelte` (`#integracao`). Documento `docs/integracao/eng-erp-v1.md`. Teste
  `integracao_com_o_erp` (ERP simulado).
- Próximo: o Eng ERP (produto à parte, instalador próprio): contratos, orçamentos, OS, contas a pagar e a receber,
  falando com o Comercial pelo contrato v1. Esperar o Denys dizer quando começar.

## 2.36.0 — persona, manual de vendas e correções (ADR 0038)
- Persona: `prospeccao/src/persona/` (`Persona::texto_para_ia`, `objecoes`, `linhas`), comandos em
  `prospeccao/src/comandos/treino.rs` (`persona_*`, `campanha_persona`, `manual_vendas_*`, `correcao_*`);
  `campanha::cadencia::definir_persona`; `campanha.persona_id` + `persona_nome` no SELECT. Telas
  `prospeccao/telas/Personas.svelte`, `PersonaCampanha.svelte`.
- Treino: `prospeccao/src/treino/` (manual em `parametros` "manual_vendas", padrão em `manual_padrao.md`; `trecho_para`
  por canal; `registrar` chamado por `campanha::mensagem_salvar` quando `lead_mensagem.pela_ia`; `exemplos` → 3 do
  canal). `fila/mensagens.rs`: `Treino::carregar`/`pedido` montam o pedido à IA. Roteiro: `roteiro::objecoes`,
  `perguntas_da_persona`. Tela `prospeccao/ConfigTreino.svelte` (seção `#treino` das Configurações).
- Migração 0025. Teste de integração `persona_e_correcoes_das_mensagens`.

## 2.35.0 — o que está ligado e Google sem API (ADR 0037)
- Quadro: `crates/core/src/api/ligado.rs` (`funcao_*` puras e testadas; `App::funcoes_ligadas` junta as situações),
  comando `sistema_ligado`; tela `sistema/QuadroLigado.svelte` no topo de `Configuracoes.svelte`. Fila: comando
  `fila_pausar` (`App::pausar_fila`), botões em `prospeccao/StatusFila.svelte`.
- Pesquisa: `ConfigCampanhas` ganhou `buscador` ("google" padrão), `mostrar_navegador`, `resultados_lidos`, `ler_maps`.
  `Pesquisador::buscar` usa o Google só com navegador; verificação sem janela → DuckDuckGo por 20 min
  (`google_bloqueado_ate`); `esperar_google` (20 s + acaso). `navegador::Navegador::abrir_com_janela` e
  `avaliar_com_espera` (repete o script até ficar pronto: dá tempo de resolver a verificação na janela).
  `pesquisa/google.rs`: `ler_primeiros` (fonte "resultado"; contato só com o CNPJ, `trecho_da_empresa`) e
  `lugares_no_maps` (lista → lugar; resultado único → `pid` pela busca `tbm=map` da própria página). O lugar vai para
  `campanha_lead.maps` por `validacao::maps_da_pagina` (formato do Places API, `info_do_lugar`).
  Os seletores do Maps foram conferidos na página real; os da busca do Google não (o Google pede verificação ao IP
  do servidor de build) — se o Denys disser que o Google não traz resultados, começar por `SCRIPT_BUSCA`.
- Probabilidade: `Estagio::probabilidade_com_nota`, `oportunidade.nota_qualificacao` (migração 0024 com a carga),
  `Oportunidades::gravar_nota` (chamada por `qualificacao::salvar`), `gravar_estagio` lê a nota; a previsão usa a
  coluna `probabilidade`.
- Tarefas: regras `revisao_comercial`/`questionario_uso` em `REGRAS_RESOLVIDAS`; `cnpj::nome_curto` e
  `varredura::curto` nos títulos.
- Próximo: 2.36 (persona da campanha, manual de vendas editável, IA aprendendo com as correções das mensagens).

## 2.34.0 — menu no topo
- O menu lateral saiu do `App.svelte`: `lib/ui/MenuSuperior.svelte` desenha os grupos de `GRUPOS_MENU`
  (`lib/roteador.ts`); cada rota com `menu` diz o seu `grupo`; `menuPorGrupo(mostrar)` em `modulos/rotas.ts` filtra
  pelo programa. As telas usam `w-full px-6 py-5` (não mais `mx-auto max-w-*`).

## 2.33.0 — números por canal e satisfação (ADR 0036)
- `crates/prospeccao/src/vendas/canais/` (`canal_da_origem`, `montar`, `repartir_meta`, `por_canal`; SQL em
  `canais/repositorio.rs` com `SQL_CANAL`); `vendas::revisao` (canais, recorrente) e `previsao` (renovações) em
  `vendas/metas.rs`. Tela: `prospeccao/NumerosPorCanal.svelte` dentro de `telas/Vendas.svelte`.
- Carteira: `depoimento_autorizado` (migração 0023), `avaliar(.., autorizou)`, NPS no `ResumoCarteira`,
  `Carteira::depoimentos`; telas `crm/telas/Carteira.svelte` e `crm/EditarItemCarteira.svelte`.
- O documento de estratégia (Claude Docs) está atualizado até a 2.33; o que falta lá depende de decisão do Denys.

## 2.32.0 — cadência e roteiro de ligação (ADR 0035)
- `crates/prospeccao/src/campanha/cadencia.rs` (validar, `toque_de_hoje`, `tipo_da_tarefa`, `salvar`) e
  `crates/prospeccao/src/roteiro.rs` (`abertura`, `OBJECOES`, `roteiro`; módulo próprio porque lê campanha, Raio-X e
  validação sem fechar ciclo); coluna `campanha.cadencia` (migração 0022). Comandos `campanha_cadencia_salvar`
  e `lead_roteiro`. Agenda: `varredura::prospeccao::followup_leads` cria o toque do dia; regras `followup_lead` e
  `ligar_lead` fecham quando o lead responde ou nasce uma tarefa de toque mais nova.
- Telas: `prospeccao/CadenciaCampanha.svelte` (na campanha), `prospeccao/RoteiroLigacao.svelte` (no lead; abre sozinho
  com `?ligar=1&tarefa=N`, link do botão "Roteiro" em `base/ListaTarefas.svelte`).

## 2.31.0 — opções na proposta e checklist de início (ADR 0034)
- `crates/crm/src/proposta/opcoes.rs` (validar, totais, menor soma, conferir envio, `dos_pacotes`) e `inicio.rs`
  (passos padrão, `salvar`, `pendencias`); colunas em `proposta`/`proposta_item` (migração 0021). O total da proposta
  sai do `Propostas::recalcular` (SQL lê a opção recomendada no JSON). Aceite: `opcoes::conferir_escolha` e
  `Itens::total_da_opcao`; carteira filtra pela `aceite_opcao` em `carteira/repositorio.rs`.
- Agenda: `varredura::comercial::inicio_das_vendas` + regra `inicio_venda`; mensagem `inicio_venda` com `{pendencias}`
  lido na hora (`ApoioMensagens::pendencias_inicio`). Telas: `crm/OpcoesProposta.svelte`, `crm/InicioProposta.svelte`,
  `AceiteProposta.svelte` (escolha da opção), `telas/PropostaVer.svelte`.

## 2.30.1 — site e e-mail do contador
- O e-mail da Receita costuma ser do contador. `pesquisa::site_do_email(email, alvo)` recusa domínio de contabilidade
  (`parece_contabilidade`, salvo `e_contabilidade(alvo)`); domínio que não lembra o nome (`dominio_confere`) só vale se
  o texto do site falar da empresa (`texto_confere`), em `Pesquisador::ler_site_achado`.
- Raio-X: `raio_x::entrada::sem_contador` tira site, páginas, redes, blocos da busca e e-mail do contador (também do
  Raio-X antigo reaproveitado) e põe o aviso em "Atenção". Validação: `validacao::do_contador` (site e páginas) e o
  e-mail do escritório sempre "suspeito_contador".

## 2.30.0 — parceiros e editais (ADR 0033)
- As quatro fases do documento "Eng como apoiador de vendas" estão feitas (2.27 a 2.30). Decisões ainda abertas no
  documento: endereço do Eng na internet (abertura e aceite online), juntar o Radar de Licitações separado.
- Parceiros: `crates/crm/src/parceiro/` e `comandos/parceiro.rs`; `oportunidade.parceiro_id` (migração 0020) no
  `crm/` (modelo, repositório, `conferir_parceiro`). Tarefa `agradecer_parceiro` em `core/varredura/carteira.rs`;
  mensagem com `para_o_parceiro` em `mensagens/mod.rs`.
- Editais: `crates/prospeccao/src/editais/` (busca no PNCP, `ler_pagina`, `casar`, interesse) e
  `comandos/editais.rs`; a busca em segundo plano é `App::editais_buscar` (comandos `edital_buscar`/`edital_busca` no
  núcleo). Teste de rede: `cargo test -p eng-core --lib editais_rede_pncp -- --ignored` (2.821 editais de MG em 2 min,
  06/11/2026). Telas `crm/telas/Parceiros.svelte` e `prospeccao/telas/Licitacoes.svelte`.

## 2.29.0 — qualificação (ADR 0032)
- `crates/crm/src/qualificacao/` (modelo com a nota e as respostas às objeções, repositório, serviço) e
  `comandos/qualificacao.rs` (`qualificacao_ver`, `_salvar`, `_objecao`); tabela `crm.qualificacao` (migração 0019).
- Tela: `crm/QualificacaoOportunidade.svelte` dentro de `OportunidadeVer.svelte`. Margem mínima:
  `ConfigVendas.margem_minima_pct` e o aviso em `crm/ComposicaoPreco.svelte`.
- Ficaram para depois: opções na mesma proposta e checklist de início depois do aceite.

## 2.28.0 — entradas (ADR 0031)
- `crates/crm/src/entrada/` (modelo com `ler_formulario`, repositório, serviço) e `comandos/entrada.rs`
  (`entrada_*`); tabelas `crm.entrada` e `crm.custo_canal` (migração 0018). Reação `entrada::ao_concluir_tarefa`
  (tarefa `responder_entrada`) em `core/reacoes`; condição de resolvida em `varredura/repositorio.rs`.
- E-mail: `ConfigEmail.formulario_remetentes`/`formulario_assunto` e `eh_formulario`; `email::registrar_formulario`
  em `prospeccao/src/email/respostas.rs` (a leitura baixa o corpo dos e-mails do formulário junto com as respostas).
- Mensagens: modelo `responder_entrada` e `campos_da_entrada` (`{escritorio}` novo). Telas `crm/telas/Entradas.svelte`
  (rota `/entradas`, Alt+7), `crm/FormEntrada.svelte`, `crm/ConverterEntrada.svelte`, `crm/CustosCanal.svelte`.

## 2.27.0 — carteira (ADR 0030)
- `crates/crm/src/carteira/` (modelo, repositório, serviço) e `comandos/carteira.rs` (`carteira_*`); tabela
  `crm.carteira_item` (migração 0017). O CRM avisa `crm::OportunidadeGanha` em `op_transicao`; a reação
  `carteira::ao_ganhar_oportunidade` está em `core/reacoes`. `crm::op_criar_tx` cria oportunidade dentro de outra
  transação (renovação).
- Agenda: `core/varredura/carteira.rs` (renovação, pós-entrega, relacionados) com as leituras em
  `varredura/repositorio.rs` e as condições de "resolvido" (só as tarefas com `origem_tipo` da carteira). Modelos de
  mensagem `renovacao`, `pedir_indicacao`, `proximo_servico` em `mensagens/mod.rs` (campos `{vencimento}`, `{servico}`
  e `{servicos}` vêm do `contexto` da tarefa).
- Telas: `crm/telas/Carteira.svelte` (rota `/carteira`, Alt+6), `crm/EditarItemCarteira.svelte`,
  `crm/CarteiraDaEmpresa.svelte` (aba da ficha).

## 2.26.0 — trabalho em lote na campanha (ADR 0029)
- O Denys pediu (06/11) que o Eng apoie a venda inteira; ordem no documento "Eng como apoiador de vendas: etapas,
  situação atual e estratégia" (Claude Docs): fase 1 carteira e recorrência, 2 atração, 3 qualificação e proposta,
  4 parcerias e licitações. Decisões abertas no fim do documento.
- Lote: `crates/prospeccao/src/campanha/lote.rs` (`executar_lote`, `grupos_de_erro`, `exportar_csv`); filtros em
  `FiltroLead` (`leads.rs`) e o WHERE em `repositorio/do_lead.rs` (`filtrar_leads` + `SQL_TIPO_DO_ERRO`). Comandos
  `campanha_lote` e `campanha_exportar` (core, ligam a fila / usam a pasta), `campanha_erros` (prospecção) e
  `campanha_validar` com `filtro`. Telas: `FiltrosLeads.svelte` e `LoteLeads.svelte` dentro de `CampanhaVer.svelte`.

## 2.25.0 — tabela de obrigações (ADR 0028)
- `eng_crm::catalogo::nr4` (Anexo I da NR-4 gerado do PDF oficial de 2023; refazer quando o MTE publicar o novo) e
  `eng_crm::catalogo::exigencias` (regras em `crm.exigencia_cnae`, migração 0016; SQL em `catalogo/repositorio.rs`).
- Raio-X: `raio_x/obrigacoes.rs` monta as evidências `nr4` e `obrigacoes` (no lead, em `entrada_lead`; na empresa, em
  `gerar_empresa`). Tela `app/src/modulos/crm/telas/Exigencias.svelte` (rota `/config/obrigacoes`).
- Próximas etapas do documento das fontes: buscas dirigidas (Google/Bing), vagas e área do prédio (OpenStreetMap),
  Querido Diário, e as bases como filtro de público das campanhas; TCE-MG e DJEN quando o computador do Denys estiver
  ligado à sessão.

## 2.24.0 — mais fontes no dossiê e modelos do Hugging Face (ADR 0027)
- Fontes por consulta em `crates/prospeccao/src/dossie/`: `licitacoes.rs` (PNCP pelo Compras.gov, janelas de 365 dias),
  `bndes.rs` (CKAN; filtro JSON com espaços, `*` codificado), `djen.rs` (Comunica PJe; 403 fora do Brasil), `redes.rs`
  (Instagram `web_profile_info` e Facebook pelo navegador `navegador_redes`, opção `campanhas.redes_com_login`).
- Bases em lote em `dossie/bases/` (PGFN, SIF, Semad; migração 0015; tarefa `tarefa_bases`; comandos `bases_*`); ficam
  fora do backup diário. Evidência `risco` vai para "Atenção" e nunca vira necessidade.
- IA: `crates/sistema/src/ia/modelos.rs` (lista de 12 e `ia.modelos_hf`; comandos `ia_hf_buscar`, `ia_hf_arquivos`,
  `ia_hf_adicionar`). Testes de rede: `cargo test -- --ignored dossie_rede` e `hugging_face_real`.
- Falta validar no computador do Denys: DJEN, Instagram/Facebook com login, TCE-MG (ver os arquivos para importar os
  licitantes).

## 2.23.0 — dossiê da empresa (ADR 0026)
- Pesquisa de empresas: `crates/prospeccao/src/dossie/` (Maps pelo navegador com `fetch` no `robots.txt` do Google;
  CNES por município em `crm.cnes_estabelecimento`; autocompletar; links). O Raio-X (`raio_x/`) guarda evidências,
  necessidades, consultas e links no JSONB; temas em `eng_crm::catalogo::temas`; `servico_catalogo.temas` (migração 0014).
- Teste de rede: `ENG_TESTE_NAVEGADOR=<chrome> cargo test -p eng-core --lib dossie_rede -- --ignored` (Maps, CNES e
  autocompletar de verdade; passou em 05/11/2026).
- O documento das fontes está no Claude Docs: "Fontes de dados livres para a pesquisa de empresas do Eng".

## 2.22.0 — Eng só Comercial (ADR 0025)
- O Denys (04/11) descontinuou tudo menos o Comercial (o técnico ele faz no AFFiNE; a gestão não teria uso). Ficam o
  Eng Comercial (`apps/comercial`, binário `Eng.exe`, atalho "Eng" abre direto no Painel), o Eng Servidor, a CLI e o
  Prumo. Saíram os crates financeiro, documentos, projetos, contratos, equipamentos, campo, automacao, engp-*,
  bi-engine e os apps lancador, tecnico, gestao, fluxos, project, bi e `android/`.
- Dados: as tabelas ficam no banco, intactas (`DESCONTINUADOS` em `crates/sistema/src/modulos.rs`); a tabela
  `arquivo` (cofre) passou para `plataforma` (migração 0013), dona `eng-sistema` (`arquivos::Arquivos`).
- Aceite: só fecha a venda (`crm::proposta::aceite::aceitar`: comprovante no cofre, valor fechado, oportunidade ganha).
- Instalador: `PROGRAMAS_ANTIGOS` apaga EngComercial/EngTecnico/EngGestao/EngProject/EngFluxos/EngBI e os atalhos.
- Etapa 7 parte 3 (tamanho) fechada no que sobrou: todos os crates em `CRATES_LIMPAS`.
- O histórico abaixo fala de módulos que não existem mais: é história, o código está no Git até a 2.21.


Branches: `v2.7.1` (entregue), `v2.8` (Prumo, 2.8.0 — incorporada na 2.9; o instalador 2.8 não chegou a ser
entregue: a 2.9 já leva o Prumo), `v2.9` (2.9.0 — entregue: proposta técnica-comercial, contrato e aditivos, Eng
Project), `v2.10` (2.10.0/2.10.1 — Eng BI, Prumo na barra), `v2.11` (2.11.0 — assistente da proposta ganha, Eng Fluxos),
`v2.12` (2.12.0 — Raio-X de oportunidades).

## 2.9.0 (branch v2.9)
- Proposta: migração 0009, `proposta.rs`, `precificacao.rs`, `aditivos.rs`, telas `PropostaVer.svelte`
  (Documento / Composição do preço / Negociação), `lib/proposta/*`. ADR 0017.
- Projeto: aba "Contrato e aditivos" (`lib/projeto/ContratoProjeto.svelte`) e "Cronograma"
  (`lib/projeto/CronogramaProjeto.svelte`); botão "Abrir cronograma" na faixa.
- Eng Project: `crates/engp-core`, `crates/engp-io`, `apps/project` (EngProject.exe, ícone em
  `apps/project/icons`, gerado por `tools/gerar_icones.py`); `cronograma.rs` monta o `<código>.engp` na pasta do
  projeto e lê o resumo. ADR 0018. Instalador: `scripts/build-windows.sh` (-p engp-app) e `installer/eng.nsi`.
- Verificado: pnpm check/test/build, clippy -D warnings, cargo test (123 no núcleo), auditoria SQL (74 ok),
  telas no navegador com dados de demonstração (`/tmp/claude-0/demo26/dados29.py`).
- Falta validar no Windows real: abrir o Eng Project pelo projeto; Prumo com a IA do Denys.

## 2.10.0 — Eng BI (branch v2.10)
- `crates/core/src/bi.rs` (`bi_dados`: Empresas, Oportunidades, Propostas, Projetos, Títulos, Horas, OS — só leitura),
  `crates/bi-engine` (motor do RustBI), `apps/bi` (EngBI.exe; `eng.rs` monta Calendário, relacionamentos, 29 medidas
  e páginas de exemplo opcionais; janela "Dados do Eng" para escolher as tabelas; o relatório começa em branco e fica em `%APPDATA%\eng\bi\Eng.rbix`). ADR 0019.
- Botão "Eng BI" (`app/src/lib/ui/BotaoBi.svelte`) em Vendas, Financeiro e Projetos.
- Capturas: `ENG_BI_DADOS=<json> RUSTBI_SCREENSHOT=<png> RUSTBI_PAGE=<n> xvfb-run EngBI` (dados de demonstração em
  `/tmp/claude-0/demo26/bi_demo.py`).
- Denys (22/10): "o usuário cria o BI conforme precisar, mas os dados do Eng podem ser usados no BI". Falta: Windows real.

## 2.11.0 — Assistente "proposta ganha" e Eng Fluxos (branch v2.11)
- `proposta::aceitar` aceita o plano (título, serviços, fases, parcelas, OS, cronograma); `AssistenteGanha.svelte`,
  `GanharOportunidade.svelte` (funil e oportunidade).
- Eng Fluxos: migração 0010 (`automacao.fluxo`, `fluxo_execucao`, `auditoria.origem`), `fluxos.rs`, execução em
  `api.rs` (`volta_fluxos`, `fluxo_rodar_um`, `fluxo_testar`; `fluxo_rodar` fica em `chamar`, fora do despacho, por
  causa da pilha), `App::ligar_fluxos` no Eng Servidor e no `eng serve`, `apps/fluxos`, telas `Fluxos.svelte` e
  `FluxoVer.svelte`. ADR 0020.

## 2.12.0 — Raio-X de oportunidades (branch v2.12)
- Migração 0011 (`crm.radar_fonte`, `radar_noticia`, `radar_sugestao`), `radar.rs` (buscas, feeds RSS/Atom com
  quick-xml 0.42, regras, IA local nas 12 melhores, sugestões dos dados do Eng, aceitar/descartar), comandos `radar_*`,
  tarefa de fundo `volta_radar` (6 h) em `App::ligar_fluxos`. Telas: `lib/radar/PainelRadar.svelte` (cartão do
  Painel), `CartaoSugestao.svelte`, `rotas/Radar.svelte` (`/radar`, Eng Comercial). ADR 0021.
- Demonstração com feed local: `/tmp/claude-0/demo212/` (feed.xml servido em :8899, `dados.py`).
- Perguntado ao Denys quais fontes de notícia acompanha (sem resposta): cadastrar como fontes RSS quando ele disser.

## Refatoração para a 3.0 (ADR 0022) — branch v2.13
- Denys (28/10): antes de vender, o código precisa de modularidade, documentação, hierarquia e otimização; **até a
  3.0 só correções, nenhuma função nova**. Auditoria no doc "Eng 3.0 — auditoria do código e arquitetura-alvo".
- 2.13.0 (etapa 1): `crates/plataforma` (eng-plataforma), núcleo reexporta `erro`/`db`, utilitários únicos, trait
  `Estado` em 7 entidades, `tools/metricas.py --conferir` na CI (base em `tools/metricas-base.json`; `--gravar`
  quando melhorar). Guia: `docs/DESENVOLVIMENTO.md`.
- 2.13.1: legado do MySQL removido (ADR 0023) — o Denys nunca usou a 1.6.
- 2.14.0 (etapa 2): todos os comandos tipados (`crates/core/src/comandos/`, um arquivo por assunto), tipos das telas
  gerados (`ENG_GERAR_TIPOS=1 cargo test -p eng-core tipos_das_telas_em_dia`), `chamar_comando`/`Args` removidos,
  tarefas do `App` em `api/prospeccao.rs` e `api/sistema.rs`.
- 2.15.0 (etapa 3): `eng_plataforma::tarefa` (`TarefaDeFundo`, `Agendador`, `Trabalho::rodar`), tarefas em
  `crates/core/src/tarefas/`, ligadas por `App::ligar_tarefas` (Eng Servidor e `eng serve`). `api.rs` com 480 linhas.
- 2.16.0 (etapa 4): `eng_plataforma::evento` (eventos na transação de quem avisa), reações em
  `crates/core/src/reacoes/` (instaladas no `App::new` e no `BancoTeste::novo`), visões em `crates/core/src/visoes/`,
  módulos neutros `contato`, `calendario`, `publico`, `eng_plataforma::dinheiro`. Ciclos do núcleo: 0 (catraca).
- 2.17.0 (etapa 5, parte 1): um crate por módulo (`crates/<módulo>`, mapa em `MODULES.md`); `eng-core` junta e
  reexporta. Mover arquivo entre crates: `/tmp/claude-0/etapa5/mover.py` (mapa em `mapa.py`) reescreve `crate::x` para
  `eng_<crate>::x`. A métrica de ciclos agora pega ciclos de qualquer tamanho (a 2.16 só via pares).
- 2.18.0 (etapa 5, partes 2 e 3): cada módulo vira pasta
  `crates/<crate>/src/<modulo>/{mod.rs (serviço), modelo.rs, repositorio.rs}`; o repositório é um tipo
  (`Titulos`, `Documentos`…) que implementa `eng_plataforma::Repositorio` (TABELA, NOME, APELIDO, SELECT → `buscar`,
  `travar` com FOR UPDATE, `arquivar` prontos) e tem os outros SQL como métodos. O serviço mantém os nomes públicos de
  antes (`financeiro::buscar`, `empresa::empresa_tx`…), então quem chama não muda. SQL em tabela de módulo de cima
  (que o crate não pode chamar) fica no repositório como leitura de apoio, documentada. Feitos: financeiro, equipamentos, documentos,
  base inteiro, projetos inteiro (projeto, os, horas, entregáveis em submódulos, cronograma). Eventos novos nesta
  parte: `TarefaConcluida` (→ crm, obrigacoes), `SetorMudou` (→ vendas), `ItemDaListaRenomeado` (→ ativo,
  financeiro). Regra adotada: só o dono grava na tabela; leitura de tabela de outro módulo em SELECT/JOIN pode ficar
  no repositório (apoio); gravação em tabela alheia vira chamada à API do dono (crate de baixo) ou evento (de cima).
  Depois: crm inteiro (crm, catálogo, aditivos + termo.rs, proposta em aceite/modelos/impressão; canais de aceite em
  `aditivos::modelo`), contratos inteiro (contratos + geracao.rs, obrigações, futuro). Migração 0012: vencimento de
  obrigação arquivado em vez de apagado (índice único parcial). `tools/auditar_sql.py` resolve `Self::SELECT`.
  Depois: campo, fluxos (com `eng_sistema::parametros`, dono da tabela `parametro`), varredura
  (LeiturasDaVarredura; tarefas resolvidas por `agenda::concluir_varias`), bi, busca, visões,
  plataforma (`banco/` com Sequencias e Auditoria) e manutenção. Testes que deixavam banco temporário corrigidos.
  Prospecção inteira: publico, pesquisa, mensagens, vendas (repositórios Motivos, Segmentos, Hipoteses; evento
  `PilotoCriado` → vendas), campanha (`campanha::Leads` é a API de gravação do lead para fila, validação, e-mail e
  Raio-X), raio_x, fila (sem SQL), receita (`BaseDaReceita`, espelho que pode apagar), validação (`ContatosDoLead`,
  dona de `lead_contato`), radar (`Sugestoes`/`FontesDoRadar` com Repositorio, `Noticias`) e e-mail (`Envios`,
  `Recebidos`). `eng_sistema::parametros::somar` (contador atômico; o auditor de SQL pegou o tipo errado).
  **`sql_fora_de_repositorio` 658 → 0**; ligações 231; 211 testes.
- Correção na mesma branch: IA local que não cabe na memória (`failed to allocate buffer for kv cache`, relatado pelo
  Denys em 30/10) liga com metade do contexto até 2048 e avisa em Configurações → IA (`StatusIa.aviso`).
- Mudanças de comportamento a pôr no CHANGELOG da versão: mais auditoria (catálogo, agenda, fluxos…); vencimento
  de obrigação arquivado em vez de apagado; OS do contrato cancelada pela transição de estado; piloto → hipótese por
  evento; fontes/site/contatos da coleta numa transação só; arquivar fonte do radar já arquivada avisa; correção da IA.
- Parte 3: 251 comandos nos crates (`crates/<módulo>/src/comandos/`, `impl<C: Contexto> Comando<C>`,
  `eng_sistema::contexto::Contexto` implementado pelo `App`); 64 no núcleo (precisam do `App` ou de visões). Feito
  com `/tmp/claude-0/etapa5p3/{analisar,gerar}.py` (classifica cada comando pelo que usa). Tipos comuns em
  `eng_plataforma::comando`. **Versão 2.18.0** (etapa 5 completa).
- 2.19.0 (etapa 6): `app/src/modulos/<módulo>/` (telas em `telas/`), `rotas.ts` por módulo + `$lib/roteador` (teste
  `modulos/rotas.test.ts` fixa as rotas da 2.18), `$lib/kit` (`Formulario`, `FormModal`, `recusar`) em 55 janelas.
  Ferramentas: `/tmp/claude-0/etapa6_mover.py`, `etapa6_kit.py`, `etapa6_kit2.py`; conferência no navegador em
  `/tmp/claude-0/etapa6/conferir.py` (Vite em :5173 contra o `eng serve` de demonstração). Achado: o duplo clique em
  Salvar gravava dois registros na 2.18 (corrigido).
- 2.20.0 (etapa 7, parte 1): documentação 100%. `[workspace.lints.rust] missing_docs = "warn"` + `[lints] workspace
  = true` em todo crate; clippy `-D warnings` reprova. `enum_texto!` documenta `TODOS`/`as_str`/`de_texto`; o `///` do
  tipo vai dentro da macro. Ferramenta usada: `/tmp/claude-0/etapa7/docs.py` (`checar`, `listar`, `aplicar`).
  `contratos/modelo.rs` dividido em `consultas.rs`. Guia do desenvolvedor completo (§5 documentação, §7 catraca, §8
  versão e entrega, §9 programas à parte).
- 2.21.0 (etapa 7, parte 2): Eng Project e Eng BI no padrão de tamanho, em `CRATES_LIMPAS`. Conferência de
  comportamento em `/tmp/claude-0/etapa7b/`: `ouro.sh` compara `velho/` (código de antes, commit 9f5eccb) com o de agora
  (cronograma, MSPDI, DAX, consultas); `cap/tour.sh BIN SAIDA ROTEIRO` captura as telas no Xvfb (cliques por
  python-xlib, relógio fixo com libfaketime) e `cap/comparar.sh` compara; roteiros `cap/projeto.txt`, `cap/bi.txt`,
  `cap/bieng.txt`. Scripts de divisão: `grupos.py` (guias da faixa), `extrai_ok.py` (aplicar das janelas).
- Regra do Denys (31/10): projeto só de contrato, contrato só de venda fechada (ADR 0024). `projeto::criar_tx` exige
  proposta aceita; `contratos::criar` exige a proposta com o serviço; `contrato_vendas` lista as vendas sem contrato.
- Próximo: até a 3.0 só correções (ADR 0022). Os pedidos de 22/10 (tela inicial com OS, contratos e dinheiro; GED,
  Qualidade, DRE) caíram com a ADR 0025.
