# Eng — a suíte de programas do escritório de engenharia

Três programas para Windows que cuidam de tudo o que não é a engenharia em si: **vender**, **executar e cobrar** e,
depois, **organizar os projetos**. Cada um é instalado à parte, roda no próprio computador (sem nuvem, com o banco de
dados junto) e eles conversam entre si. A IA local é opcional e só sugere: tudo funciona à mão.

## ⬇️ Baixar os instaladores mais recentes

| Programa | Instalador | O que é |
| --- | --- | --- |
| **Eng CRM** | [**Baixar o Eng CRM**](https://github.com/EngenhariaDPG/ENG-CLAUDE/releases/download/instaladores/EngCRM-setup.exe) | clientes, funil de vendas, propostas e prospecção |
| **Eng ERP** | [**Baixar o Eng ERP**](https://github.com/EngenhariaDPG/ENG-CLAUDE/releases/download/instaladores/EngERP-setup.exe) | projetos com cronograma, orçamentos, contratos, ordens de serviço, documentos e financeiro |
| **Eng ERP Financeiro** (complemento) | [**Baixar o Financeiro**](https://github.com/EngenhariaDPG/ENG-CLAUDE/releases/download/instaladores/EngERPFinanceiro-setup.exe) | contas, impostos, conciliação e DRE dentro do Eng ERP |

As versões de cada um estão na [página dos instaladores](https://github.com/EngenhariaDPG/ENG-CLAUDE/releases/tag/instaladores) (área de Releases). Sempre dá para instalar
por cima: o instalador atualiza a instalação que já existe e não mexe nos dados. Os links levam sempre ao instalador
mais novo (o repositório é privado: é preciso estar logado no GitHub com acesso a ele).

## Os três programas

**Eng CRM** (antigo Eng Comercial, versão 2.x). É onde o escritório vende. Guarda os clientes e os contatos, leva cada
oportunidade pelo funil até a proposta e o aceite, organiza a agenda do que fazer e quando, e prospecta empresas novas
(base da Receita, pesquisa na internet e a IA local montando a abordagem). Tem o Prumo, o assistente que tira dúvidas
e opera o programa conversando. Quando a venda fecha, ela vai para o Eng ERP.

**Eng ERP** (versão 0.x, a caminho da 1.0). É onde o escritório executa e recebe. Cadastra clientes, fornecedores e o
catálogo de serviços com o custo de cada um (horas, deslocamento, materiais, ART); faz o orçamento com margem e preço
mínimo e a proposta em PDF; transforma a venda em contrato avulso ou recorrente (PMOC, manutenção, RT), com parcelas,
reajuste, aditivos e renovação; gera e acompanha as ordens de serviço com checklist, horas, materiais, fotos e o
relatório para o cliente. Com o complemento **Financeiro**, cuida das contas a pagar e a receber, da conciliação pelo
extrato do banco, dos impostos do regime, da cobrança e do DRE. Recebe as vendas do Eng CRM e avisa de volta o que
aconteceu, e também tem o Prumo e as sugestões da IA (itens do orçamento, textos da proposta, relato da OS, leitura
da nota fiscal).

**Eng Projetos** (planejado). Vai ser o espaço dos projetos de engenharia: os documentos, memoriais, cálculos, quadros
e anotações de cada projeto num só lugar, feito sobre o motor do AFFiNE (um editor de documentos e quadros de código
aberto). Vai conversar com o Eng ERP — o projeto ligado ao contrato e às ordens de serviço do mesmo cliente. O ERP já
está preparado para isso.

## Onde estão as coisas neste repositório

| Pasta | O quê | Para ler primeiro |
| --- | --- | --- |
| `crates/`, `app/src/modulos`, `installer/` | o Eng CRM | este README (abaixo), `ARCHITECTURE.md`, `MODULES.md` |
| `erp/`, `app/src/erp`, `app/src/complementos` | o Eng ERP e o complemento Financeiro | `erp/LEIA-ME.md`, `erp/ROADMAP.md`, `erp/MANUAL.md` |
| `docs/decisoes/` | por que as coisas são assim (ADRs) | `docs/RETOMAR.md` para retomar o trabalho |

O resto deste README é o do **Eng CRM**.

---

## 1. Instalar e usar (usuário final)

1. Rode `Eng-<versão>-setup.exe`. **Não precisa instalar banco de dados**: o Eng traz o próprio PostgreSQL.
   Já tem o Eng? Instale por cima: o instalador sempre atualiza a instalação existente (ADR 0011).
2. Se faltar o Microsoft Visual C++ Redistributable (exigido pelo PostgreSQL), o instalador oferece baixar e instalar.
3. Abra o Eng (atalho "Eng"). Na primeira vez ele prepara o banco (cerca de 1 minuto), gera uma senha aleatória e já abre o painel.
4. Vá em **Configurações** e preencha os dados do escritório (aparecem no cabeçalho das propostas).

O banco liga quando o Eng abre e desliga quando ele fecha; escuta só em `127.0.0.1:5433`.
Quem preferir um PostgreSQL próprio (14+) pode trocar em Configurações (o Eng então deixa de ligar o embutido).

O app precisa do **Microsoft Edge WebView2** (já vem no Windows 10/11).

| O quê | Onde |
| --- | --- |
| Dados do banco | `%LOCALAPPDATA%\Eng\pg-dados` (copie só com o Eng fechado) |
| Senha gerada | `%LOCALAPPDATA%\Eng\pg-credencial.toml` e `%APPDATA%\eng\eng.toml` |
| Log do banco | `%LOCALAPPDATA%\Eng\pg-erro.log` |
| Logs do Eng | `%APPDATA%\eng\logs\` |
| Arquivos guardados (cofre: comprovantes de aceite, anexos) | `%LOCALAPPDATA%\Eng\arquivos\` (um arquivo por conteúdo, nome = sha256) |
| Backups | `Documentos\Eng\backups\` (banco em `.sql` + cópia do cofre em `backups\arquivos\`) |

Desinstalar não apaga os dados. Para restaurar os arquivos, além do `.sql`, copie `backups\arquivos\` de volta
para `%LOCALAPPDATA%\Eng\arquivos\` (os arquivos nunca mudam depois de guardados; copiar por cima não estraga nada).

### Atalhos

| Tecla | Ação |
| --- | --- |
| `Ctrl+K` ou `/` | Busca global e paleta de comandos (empresa, CNPJ, oportunidade, proposta…) |
| `N` | Novo registro no contexto da tela atual |
| `Alt+1` … `Alt+5`, `Alt+9`, `Alt+0` | Painel, Agenda, Empresas, Funil, Propostas, Campanhas, Vendas |
| `Ctrl+Enter` | Salvar o formulário aberto |
| `Esc` | Fechar janela/modal |
| `↑` `↓` `Enter` | Navegar e abrir na lista de empresas |

### CLI

```
eng status                          # conexão e versão
eng config --senha "..." --banco eng
eng painel                          # o que fazer hoje, retornos vencidos, funil
eng agenda hoje                     # tarefas atrasadas, de hoje e da semana
eng agenda concluir 12 --resultado "Cliente aprovou"
eng vendas revisao                  # meta, previsão 30/60/90, ritmo, pilotos e ações da semana
eng vendas meta 2026-10 30.000
eng sistema supervisor              # banco, fila, IA, backup, agenda
eng email status                    # fila do Gmail, limite do dia, respostas a conferir
eng email campanha 3                # põe na fila os aprovados da campanha 3
eng email ler                       # lê as respostas agora
eng raiox 42 --gerar                # Raio-X do cliente de um lead
eng validar campanha 3              # confere os contatos da Receita (site, busca, Maps, DNS)
eng validar lead 42                 # mostra cada contato, de onde veio e qual usar
eng validar marcar 7 certo          # sua palavra vale mais que qualquer fonte
eng sistema diagnostico             # zip para suporte (sem senhas)
eng empresa listar --texto munck
eng empresa novo --razao "Munck Forte Ltda" --cnpj 11.222.333/0001-81 --cidade "Juiz de Fora" --uf MG
eng op novo --empresa 1 --titulo "Laudo de munck" --valor 4.500,00 --origem indicacao --origem-detalhe "Sr. João"
eng funil
eng busca munck
eng importar empresas.csv
eng db backup
eng receita previa --uf MG,SP       # tamanho do download e espaço estimado
eng receita importar --uf MG
eng ia status                       # hardware e modelo recomendado
eng ia instalar --auto
eng campanha contar --uf MG --cnae 4120400 --contato celular
eng campanha nova --nome "Construtoras JF" --uf MG --cnae 4120400 \
    --oferta "Projeto e laudo de linha de vida com ART" --canais whatsapp,email
eng campanha processar --uma-vez    # roda a fila no terminal
eng lead ver 12
eng chamar empresa_ficha '{"id":1}'   # qualquer comando do núcleo, saída JSON
eng serve --abrir                     # o app no navegador em http://127.0.0.1:8787
```

Todo comando aceita `--json`.

---

## 2. Desenvolvimento (programador)

### Pré-requisitos

- Rust stable (`rustup`), Node 20+ e `pnpm`, PostgreSQL 14+ local (ou o embutido, veja abaixo).
- Linux: `libwebkit2gtk-4.1-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev` para compilar o app Tauri.
- Windows: Build Tools do Visual Studio (C++) para o target MSVC.

### Rodar em desenvolvimento (≈10 minutos)

```bash
cd app && pnpm install && pnpm build && cd ..   # frontend (o CLI embute app/dist)
cargo run -p eng-cli -- config --senha "SUA_SENHA" --banco eng
cargo run -p eng-cli -- serve                     # API + app em http://127.0.0.1:8787
cd app && pnpm dev                                # Vite em :5173 com proxy /api → :8787
```

Programas desktop: `cargo run -p eng-servidor-app` e, depois de `pnpm build`, `cargo run -p eng-comercial` (o
`Eng.exe`).

### Build de release (no Windows)

```powershell
cd app; pnpm install; pnpm build; cd ..
cargo build --release -p eng-comercial --features custom-protocol  # Eng.exe (o Eng Comercial)
cargo build --release -p eng-servidor-app                      # EngServidor.exe
cargo build --release -p eng-cli                              # target\release\eng.exe
# instalador NSIS: cd app; pnpm dlx @tauri-apps/cli build
```

Compilação cruzada a partir do Linux: `scripts/build-windows.sh` gera `Eng.exe` (o Eng Comercial),
`EngServidor.exe`, `cli\eng.exe`, o zip portátil e o instalador `Eng-<versão>-setup.exe` (NSIS). Nada de terceiros vai no pacote: o
instalador baixa PostgreSQL, llama.cpp, Visual C++ e WebView2 na versão mais nova (ADR 0011).

Sem o target `x86_64-pc-windows-gnu` do rustup (ambiente sem acesso a static.rust-lang.org), o script usa o Rust do
Ubuntu com `build-std`. Preparação, uma vez:

```bash
apt-get install mingw-w64 nsis zip rustc-1.91 cargo-1.91 rust-1.91-src
cp -rL /usr/src/rustc-1.91.1 /opt/rust-src-win
# o pacote do Ubuntu tira a dependência windows-targets da std; devolve:
printf '\n[target.'"'"'cfg(windows)'"'"'.dependencies.windows-targets]\npath = "../windows_targets"\n' \
  >> /opt/rust-src-win/library/std/Cargo.toml
D=/usr/lib/rust-1.91/lib/rustlib/x86_64-pc-windows-gnu/lib/self-contained; mkdir -p $D
for f in rsbegin rsend; do RUSTC_BOOTSTRAP=1 rustc-1.91 --target x86_64-pc-windows-gnu --emit=obj \
  -o $D/$f.o /opt/rust-src-win/library/rtstartup/$f.rs -C panic=abort -C opt-level=3 --crate-type=lib; done
cp tools/mingw-ligador.sh /opt/mingw-ligador.sh   # passa o caminho completo de rsbegin.o/rsend.o ao mingw
```

### PostgreSQL embutido

`crates/sistema/src/servidor_postgres.rs`. Se existir `<pasta do exe>\pgsql\bin\postgres.exe` (ou `..\pgsql` para a CLI)
e não houver conexão configurada, o Eng:

1. na primeira vez roda `initdb` em `%LOCALAPPDATA%\Eng\pg-dados` com senha aleatória de 24 caracteres
   (scram-sha-256, guardada em `pg-credencial.toml`) e ordenação ICU pt-BR;
2. liga o `postgres` (sem janela, porta 5433, só 127.0.0.1) se a porta estiver fechada e espera aceitar conexões;
3. ao fechar, roda `pg_ctl stop -m fast` — só se foi ele quem ligou (CLI e app podem rodar juntos).

Nunca recria uma pasta de dados existente. Variáveis para testar fora do Windows: `ENG_PG_DIR` (ex.:
`/usr/lib/postgresql/16`), `ENG_DADOS_DIR`, `ENG_CONFIG`. No Linux o `initdb` não roda como root.

### Testes

```bash
cargo test --workspace                             # unitários
ENG_TEST_PG='postgres:senha@127.0.0.1:5432' cargo test --workspace   # + integração em PostgreSQL real
cd app && pnpm check && pnpm test                  # tipos do frontend + Vitest
```

Os testes de integração criam um banco temporário `eng_teste_*` por teste e o apagam no fim.

Conferências extras (veja `AGENTS.md`):

```bash
# estrutura do código: nada pode piorar (ADR 0022)
python3 tools/metricas.py --conferir
# prepara no PostgreSQL cada SQL literal do código e lista os que o banco rejeita
python3 tools/auditar_sql.py "dbname=<banco com o esquema> user=postgres password=... host=127.0.0.1" crates/*/src/*.rs
```

### Estrutura

```
eng/
├─ crates/protocolo/   contrato entre programas e servidor (erro, endereço, cliente, lista de programas)
├─ crates/plataforma/  eng-plataforma: base comum dos módulos (erro, banco, estados, eventos, dinheiro — ADR 0022)
├─ crates/sistema/     conexão e migrações, configuração, PostgreSQL embutido, IA local, cofre de arquivos, módulos
├─ crates/base/        empresas, contatos, setores, CNAE, escritório e agenda
├─ crates/crm/         oportunidades, atividades, funil, propostas (revisões, aceite, impressão), catálogo
├─ crates/prospeccao/  base da Receita, campanhas, fila, pesquisa, validação, Raio-X, radar, e-mail, vendas
├─ crates/assistente/  Prumo (ferramentas → comandos)
├─ crates/core/        eng-core: junta os módulos (App::chamar, tarefas de fundo, reações, visões, painel, varredura)
├─ crates/servidor/    Eng Servidor: API local com token sobre o núcleo
├─ crates/shell/       casca Tauri do Eng (repassa `chamar` ao servidor)
├─ crates/cli/         binário `eng` + servidor local `eng serve`
├─ apps/servidor/      EngServidor.exe (segundo plano)
├─ apps/comercial/     Eng.exe (o Eng Comercial)
├─ app/                SPA (Svelte 5 + Vite + Tailwind 4)
│  ├─ src/modulos/     telas por módulo (`<módulo>/telas/`, rotas em `<módulo>/rotas.ts`)
│  └─ src/lib/         api.ts, gerado/api.ts (tipos gerados do Rust), tipos.ts, formato.ts, ui/, kit/
├─ migrations/         PostgreSQL (nunca editar uma já publicada; as tabelas dos módulos que saíram continuam)
├─ installer/          eng.nsi (instalador NSIS) e LEIA-ME
├─ tools/              auditoria de SQL, métricas de estrutura (metricas.py), ícones (gerar_icones.py) e imagens do instalador
└─ docs/decisoes/      ADRs
```

### Contrato frontend ↔ núcleo

Um só ponto de entrada: `App::chamar(cmd, args)`, que roda no Eng Servidor (ADR 0012). No desktop,
`invoke('chamar', { cmd, args })` → casca → `POST http://127.0.0.1:<porta>/api/<cmd>` com o token `x-eng-token`;
no navegador, `POST /api/<cmd>` com `args` no corpo. Erros chegam sempre como
`{ tipo, mensagem, campo? }`. Os comandos de cada módulo ficam em `crates/<módulo>/src/comandos/` e são registrados em `crates/core/src/comandos/`.

### Regras de negócio garantidas pelo núcleo (com teste)

1. Mudança de estado só pela função `transicao()` de cada módulo; transição inválida → `TransicaoInvalida`.
2. Toda escrita grava `auditoria` na mesma transação (valor antigo e novo em JSON).
3. Proposta enviada é imutável; "Gerar revisão" cria Rev.N+1 e marca a anterior como substituída.
4. O aceite da proposta fecha a venda: proposta aceita, oportunidade ganha com o valor fechado e o comprovante no
   cofre, numa única transação (ADR 0025).
5. Oportunidade aberta sem próximo follow-up aparece em alerta no painel.
6. Perder oportunidade exige motivo.
7. Códigos legíveis por tipo e ano (`EMP-2026-0001`, `OP-`, `PR-`), gerados com `SELECT … FOR UPDATE`.
8. Nada é apagado: exclusão é lógica (`arquivado_em`).
