# Instruções para agentes de programação

Leia antes de mexer: `ARCHITECTURE.md` (como é e para onde vai), `MODULES.md` (quem é dono de quê),
`ROADMAP.md` (etapa atual) e `docs/decisoes/` (por que as coisas são assim). Mantenha os quatro em dia com o código.

## Regras de distribuição (do Denys, permanentes — ADR 0011)

- **Nunca criar "software novo": todo instalador é uma atualização da instalação existente**, mesmo que mude nome,
  ícone ou tudo. Não mude a identidade: `HKCU\Software\Eng`, chave de desinstalação `Eng`,
  `%LOCALAPPDATA%\Programs\Eng`, `%LOCALAPPDATA%\Eng`, `%APPDATA%\eng`. Programa que deixa de existir sai pelo
  instalador (`PROGRAMAS_ANTIGOS` em `eng-protocolo` e a macro `ApagarProgramasAntigos` do `eng.nsi`).
- **Um `.exe` instala tudo**; componentes de terceiros (PostgreSQL, llama.cpp, Visual C++, WebView2) são baixados na
  instalação, sempre na versão mais nova (`eng componentes instalar`).
- **O modelo de IA nunca é instalado pelo instalador**: o usuário escolhe em Configurações → IA local.
- O atalho "Eng" abre o `Eng.exe`, que desde a 2.22 é o próprio Eng Comercial (ADR 0025: o Eng ficou só com o
  Comercial; Técnico, Gestão, Fluxos, Project, BI, lançador e Eng Campo saíram, os dados deles ficam no banco).

- **Eng ERP (ADR 0040)**: outro produto, em `erp/`, com identidade própria (`eng_protocolo::identidade::ERP`:
  `%LOCALAPPDATA%\Programs\Eng ERP`, `%LOCALAPPDATA%\Eng ERP`, `%APPDATA%\eng-erp`, `HKCU\Software\Eng ERP`, banco
  `eng_erp` na porta 5434). A regra acima vale dentro de cada produto. Leia `erp/LEIA-ME.md` antes de mexer no ERP.
- **Complementos do ERP (ADR 0041)**: o Financeiro é um programa à parte (`erp/complementos/financeiro`), com
  instalador próprio, que o ERP só liga se o pacote estiver assinado. A chave privada **nunca** entra no repositório
  (`*.key` no `.gitignore`; o build lê de `ENG_CHAVE_COMPLEMENTOS`). As regras do complemento não acessam o banco do
  ERP: o que cobrar vem do ERP pelas origens.
- **Código sempre comentado e fácil de manter** (pedido do Denys, permanente, nos dois produtos).

## Acabamento por fases (ADR 0049, pedido do Denys, permanente enquanto houver fase aberta)

- **O que fazer e como fazer está em `docs/acabamento/`** (requisitos `F<fase>-R<n>`, escritos pelas regras do
  ASD-STE100 adaptadas ao português). Leia o `LEIA-ME.md` dela e o arquivo da fase "em andamento" antes de mexer em
  tela ou comando.
- **Faça só o que os requisitos aceitos da fase dizem.** Coisa nova vira requisito "proposto" e espera o Denys aceitar.
- **Cada requisito tem teste com o código dele no nome** (`[F3-R01]`); **cada commit da fase cita o código** (ou
  `[fora da fase: motivo]` para correção de outra coisa).
- `python3 tools/rastreio.py --conferir` antes de cada commit e `--entrega <fase>` antes do instalador. O gancho
  `scripts/hooks/commit-msg` (`git config core.hooksPath scripts/hooks`) recusa o commit sem o código. A CI roda o
  `--conferir`.

## Regras do código

- **Arquitetura da 3.0 (ADR 0022, `docs/DESENVOLVIMENTO.md`): até a 3.0 só correções, nenhuma função nova** — com as
  exceções aceitas pelo Denys: pesquisa de empresas (ADR 0026–0028) e o Eng como apoiador da venda inteira (ADR 0029;
  carteira na ADR 0030, entradas na ADR 0031, qualificação na ADR 0032, parceiros e editais na
  ADR 0033, opções na proposta e checklist de início na ADR 0034, cadência e roteiro de ligação na ADR 0035, números por canal e satisfação na ADR 0036). Todo
  utilitário comum vem de `eng-plataforma`; estados com `enum_texto!` + `impl Estado` e `de.conferir(para)?`.
  Código novo: arquivo até 800 linhas, função até 80. **Todo item público com `///` e todo arquivo com `//!`**: o
  `missing_docs` está ligado no workspace e o clippy `-D warnings` reprova o que faltar (regras no guia, §5).
- **Módulos não dependem uns dos outros em círculo** (`ciclos_nucleo` = 0, ciclo de qualquer tamanho; entre crates o
  Cargo já recusa). Para um módulo mudar outro,
  avise um evento de domínio (`eng_plataforma::evento`) e registre a reação em `crates/core/src/reacoes/`; tela que
  junta vários módulos vai para `crates/core/src/visoes/` ou para o comando.

- Regra de negócio só nos crates de domínio (`crates/<módulo>`, mapa em `MODULES.md`); o `eng-core` só junta
  (comandos que precisam do `App`, tarefas, reações, visões). Telas e CLI só chamam `App::chamar`.
- **SQL só no `repositorio.rs` do módulo dono da tabela** (repositório grande vira a pasta `repositorio/`) (`sql_fora_de_repositorio` = 0). Gravar em tabela de outro
  módulo: pela API dele ou por evento. Comando de um módulo só: em `crates/<módulo>/src/comandos/`
  (`impl<C: Contexto> Comando<C>`).
- Mudança de estado só pela `transicao()` do módulo; toda escrita audita (`db::auditar`) na mesma transação.
- Nada é apagado: exclusão é `arquivado_em`.
- O aceite da proposta só fecha a venda (proposta aceita, oportunidade ganha, comprovante no cofre) — ADR 0025.
- Módulo que saiu não volta por um atalho: tabelas dos descontinuados (`DESCONTINUADOS` em `modulos.rs`) não ganham
  comando nem tela sem uma decisão nova.
- Pesquisa de empresas (ADR 0026): fonte nova é um módulo em `crates/prospeccao/src/dossie/` que devolve evidências
  e a situação da consulta e nunca derruba o Raio-X; a IA só lê evidências numeradas e cita, a conferência descarta
  necessidade sem evidência, e serviço sai da necessidade pelo catálogo (`servico_catalogo.temas`), nunca da IA.
  Fonte com API por CNPJ é consulta na hora; arquivo inteiro vira base em lote em `dossie/bases/` (cache refeito numa
  transação). Evidência de risco (`risco: true`) nunca vira necessidade (ADR 0027). Nada de texto de processo nem
  nome de pessoa física nas evidências (LGPD). Obrigação pela atividade: grau de risco da NR-4 no código
  (`eng_crm::catalogo::nr4`, refeito só quando a norma mudar) e regras editáveis em `exigencia_cnae` (ADR 0028).
- Dinheiro em `rust_decimal::Decimal`, nunca `f64`.
- SQL do PostgreSQL com parâmetros `$1..$n` (ou `QueryBuilder::push_bind`). Texto do usuário comparado com
  `eng_norm(coluna) LIKE padrão` e padrão de `db::padrao_like` (já normalizado). E-mail com `lower()`.
- Tipos: `SMALLINT`↔`i16`, `INTEGER`↔`i32`, `BIGINT`↔`i64`, `COUNT(*)`↔`i64`, `SUM` de inteiros devolve `BIGINT`
  (use `::numeric` se o Rust espera `Decimal`), `NUMERIC`↔`Decimal`, `JSONB`↔`sqlx::types::Json`.
- Esquema novo = migração nova em `migrations/` (nunca editar uma já publicada). Nomes de tabela/coluna em português.
  Tabela nova sempre com o schema do módulo dono (`crm.nova_tabela`) e registrada em `crates/sistema/src/modulos.rs`.
- Programas da suíte não carregam o núcleo: falam com o Eng Servidor (`eng-protocolo::Cliente`). Tarefas de fundo (`trait TarefaDeFundo`, `crates/core/src/tarefas/`) só
  no servidor. Tela nova: em `app/src/modulos/<módulo>/telas/`, com a linha da rota no `rotas.ts` do módulo (e a seção
  em `app/src/lib/programas.ts`); formulário que grava usa o kit (`$lib/kit`: `Formulario` + `FormModal`).
- Não altere dados do usuário sem transação e sem caminho de volta.
- **A sincronia do Eng Campo fica trocável** (pedido do Denys, 11/12, permanente; `docs/acabamento/fase-17.md`): hoje
  ela vai pelo Wi-Fi do escritório; no futuro pode ir pelo Tailscale ou pelo Google Drive. Por isso o celular fala
  com o ERP só por `pedir()` em `app/src/campo/nucleo.svelte.ts`, e o servidor de campo (`erp/crates/campo`) só
  traduz HTTP: a regra fica em `mudancas_servico`, `campo_dados` e `inspecoes`. Nada de regra presa ao HTTP, ao
  endereço do Wi-Fi ou à rede local; os dados trocados são JSON que pode ir num arquivo (pacote) do mesmo jeito.

## Verificações (rode antes de dizer que terminou)

Gerar o instalador do Windows: `scripts/build-windows.sh` (compilação cruzada; ver README → Build de release).


```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings      # precisa de app/dist (cd app && pnpm build)
ENG_TEST_PG='postgres:<senha>@127.0.0.1:5432' cargo test --workspace
cd app && pnpm check && pnpm test && pnpm build
python3 tools/metricas.py --conferir                    # catraca da 3.0: nada pode piorar
python3 tools/rastreio.py --conferir                    # acabamento: o trabalho segue a fase (docs/acabamento)
```

Mudou SQL? Rode também `tools/auditar_sql.py` contra um banco com o esquema (ver README) — ele prepara cada SQL
literal no PostgreSQL e acusa o que os testes não cobrem. SQL montado com `QueryBuilder` não entra: teste à parte.

## Como relatar

Diga o que foi feito, com os comandos rodados e o resultado real. Diferencie *planejado*, *feito sem validar*,
*parcial* e *feito*. Atualize `ROADMAP.md` e o `CHANGELOG.md`.
