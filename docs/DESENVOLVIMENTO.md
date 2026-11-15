# Guia do desenvolvedor do Eng

Para quem vai mexer no código. O que o Eng faz para o usuário está no `MANUAL.md`; por que as coisas são como são,
nas decisões (`docs/decisoes/`). A arquitetura-alvo e o plano até a 3.0 estão na ADR 0022.

> Este guia acompanha a refatoração da 3.0. Seções marcadas **(3.0)** descrevem o jeito novo, que vale para todo
> código escrito a partir da 2.13. Desde a 2.19 todo o código do Eng está nele; desde a 2.22 todos os crates estão
> nos limites de tamanho (§4, §7). Desde a 2.22 o Eng é só o Eng Comercial (ADR 0025).

## 1. Mapa do repositório

| Pasta | O que é |
| --- | --- |
| `crates/plataforma` | `eng-plataforma`: base comum de todos os módulos (erro, banco, auditoria, códigos, estados, textos, datas, campos) |
| `crates/sistema` | `eng-sistema`: infraestrutura do servidor (configuração, PostgreSQL, migrações, registro de módulos, IA local, navegador, componentes, cofre, manutenção) |
| `crates/<módulo>` | um crate por módulo de domínio: `base`, `crm`, `prospeccao`, `assistente` (mapa e dependências em `MODULES.md`) |
| `crates/core` | `eng-core`: a camada que junta os módulos — `App` (`api.rs`), comandos, tarefas de fundo, reações, visões, painel, busca, varredura da agenda; reexporta os módulos (`eng_core::proposta`) |
| `crates/protocolo` | contrato entre os programas e o Eng Servidor (erro serializado, endereço, cliente) |
| `crates/servidor`, `apps/servidor` | Eng Servidor: API local, tarefas de fundo |
| `crates/shell`, `apps/comercial` | janela Tauri e o `Eng.exe` (fino: só escolhe o programa) |
| `crates/cli` | CLI `eng` e o modo `eng serve` (o Eng no navegador) |
| `app/` | telas (Svelte 5), usadas pelo `Eng.exe` e pelo navegador: `src/modulos/<módulo>/` (telas em `telas/`, componentes, formulários e a tabela `rotas.ts` de cada módulo, espelhando os crates) e `src/lib/` (o comum: `api`, `ui`, `kit` de formulários, `roteador`, `formato`, `tipos`, `programas`, Prumo; atalho `$lib`) |
| `migrations/` | esquema do banco, uma migração por mudança (nunca editar uma publicada) |
| `tools/` | auditoria do SQL, métricas de estrutura, geração de ícones |

## 2. Camadas (3.0)

```
programas e telas  →  Eng Servidor (comandos, tarefas de fundo)  →  módulos de domínio  →  eng-plataforma  →  PostgreSQL
```

Cada camada só usa a de baixo. Dentro de um módulo:

| Parte | Responsabilidade | Não pode |
| --- | --- | --- |
| comandos | recebe a entrada da tela já tipada, chama o serviço, devolve a saída | ter regra ou SQL |
| serviço | abre a transação, carrega pelo repositório, aplica as regras do modelo, grava, audita, publica eventos | montar SQL |
| modelo | tipos da entidade e as regras (métodos), estados (`Estado`) | acessar banco ou arquivo |
| repositório | o SQL da entidade, e só ele | decidir regra |

Módulos não chamam outros módulos: quando algo acontece, publicam um evento de domínio e quem precisa reage
(etapa 4 da ADR 0022). Cada módulo é um crate (etapa 5) e só depende dos crates de baixo: o Cargo recusa ciclo entre
crates, e a métrica `ciclos_nucleo` (0, ciclos de qualquer tamanho) cuida dos arquivos dentro de cada crate. O que
junta vários módulos mora no `eng-core`, a camada de cima, que conhece todos:

| Camada de cima | O quê |
| --- | --- |
| `comandos/` | os comandos que precisam do `App` (tarefas de fundo, fila, correio, IA, atualização) ou de várias coisas ao mesmo tempo (ex.: `LeadVer` = ficha + validação); os de um módulo só moram no crate dele |
| `visoes/` | telas só de leitura que juntam vários módulos (ficha da empresa, tela do projeto) |
| `reacoes/` | quem reage a cada evento de domínio |
| `tarefas/`, `api/` | tarefas de fundo e o estado do programa |

Se o módulo A precisa de algo do módulo B e B já usa A, não chame: ou o que é comum vai para um módulo neutro
(como `contato`, `calendario`, `publico`, `eng_plataforma::dinheiro`), ou a composição sobe para `visoes/`, ou A
avisa um evento e B reage.

## 3. Rodar e testar

```bash
service postgresql start                      # ou um PostgreSQL 14+ seu
export ENG_TEST_PG='postgres:<senha>@127.0.0.1:5432'
cargo test --workspace                        # cada teste de integração cria e apaga o próprio banco
cd app && pnpm install && pnpm check && pnpm test && pnpm build
python3 tools/metricas.py --conferir          # a catraca da 3.0: nada pode piorar
```

O instalador do Windows: `scripts/build-windows.sh` (README → Build de release).

## 4. Padrão de código

- **Tudo comum vem da plataforma.** Antes de escrever um utilitário, procure em `eng_plataforma::{texto, tempo,
  campos, banco}`. A catraca reprova `normalizar`, escape de HTML, `data_br` e afins definidos fora dela.
- **Estados.** Enum com `enum_texto!` e `impl Estado` dizendo só `pode_ir_para`; no serviço, `de.conferir(para)?`.
  Regras que dependem de outros dados (ex.: "não conclui projeto com OS aberta") vêm depois do `conferir`.
- **Gravações.** Sempre numa transação, sempre com `auditar` na mesma transação; nada é apagado (`arquivado_em`).
- **Dinheiro** em `Decimal`; **SQL** com parâmetros `$1..$n`; busca de texto com `eng_norm(coluna) LIKE padrao_like(..)`.
- **Erros** com `Erro`; mensagem escrita para o engenheiro (o que houve e o que fazer). Nada de `unwrap` fora de testes.
- **Tamanho.** Arquivo até 800 linhas, função até 80. Passou disso, é sinal de que há duas coisas juntas.

## 5. Documentação e comentários

Desde a 2.20 tudo está documentado e o compilador cuida de que continue: o `Cargo.toml` da raiz liga
`missing_docs` em `[workspace.lints]` (todo crate tem `[lints] workspace = true`), e o clippy da CI roda com
`-D warnings` — item público novo sem `///` reprova. Vale para todos os crates, inclusive CLI e os
executáveis.

- **Todo arquivo começa com `//!`**: o que o módulo faz, de quem é e o que **não** faz. O `lib.rs`/`main.rs` diz o
  que o crate ou programa é; um `build.rs` diz o que gera.
- **Todo item público tem `///`**: função (o que faz, as regras que aplica, os erros que devolve), tipo, campo,
  variante, constante. Exemplo quando ajuda — os exemplos em `///` rodam como teste.
- **Campos e variantes**: uma linha basta, dizendo o que o valor significa para o engenheiro, com unidade e valores
  possíveis ("em dias; 0 = sem lembrete", "`nova`, `aceita` ou `descartada`"). Não repita o nome do campo.
- **O que vira tela**: a descrição dos campos dos tipos com `#[derive(TS)]` vai para `app/src/lib/gerado/api.ts`
  como comentário e aparece no editor de quem escreve a tela. Mudou um `///` desses? Gere o `api.ts` de novo (§6).
- **`enum_texto!`**: o tipo leva `///` dentro da macro, antes do nome; as variantes não (o valor de texto já diz o que
  são), e os métodos que a macro gera (`TODOS`, `as_str`, `de_texto`) já vêm documentados.
- **Teste e código só de teste** não precisam de `///`; um arquivo de teste de integração começa com `//!` dizendo o
  que cobre.
- Comentário dentro da função explica **por que**, não o quê. Norma e cálculo citam a fonte
  ("NR-13, item 13.5.4.11: …").
- Em português, como o resto do projeto.
- Decisão que muda a arquitetura ou uma regra permanente vira ADR em `docs/decisoes/`. Documentos que acompanham o
  código e são atualizados no mesmo commit: `ARCHITECTURE.md`, `MODULES.md`, `ROADMAP.md`, `CHANGELOG.md`, este guia.

Para ver o que falta antes de subir: `cargo clippy --workspace --all-targets -- -D warnings` (lista cada item sem
descrição com o arquivo e a linha).

## 6. Como acrescentar…

**Um comando (3.0).** A regra fica numa função do módulo dono (`crates/<crate>/src/<modulo>/`, ver `MODULES.md`).
O comando é uma `struct` — os campos são a entrada, cada um com `///` — e um `impl Comando` com o nome
(`modulo_verbo`, prefixo listado em `comandos` do módulo em `modulos.rs`), o tipo de saída e o `executar`, que só
chama a função do módulo. Onde ele mora depende do que usa:

- **Só o módulo (e os crates de baixo):** em `crates/<crate>/src/comandos/<assunto>.rs`, genérico no contexto
  (`impl<C: Contexto> Comando<C>`; `eng_sistema::contexto::Contexto` dá `db()`, `config()` e `ia()`). Registre-o no
  `Modulo` do arquivo (`r.registrar::<X>(nome)`); um arquivo novo entra em `comandos/mod.rs` do crate e o módulo dele no
  `registro()` de `crates/core/src/comandos/mod.rs`.
- **Precisa do `App`** (fila, correio, tarefa sob pedido, estado do programa) ou junta módulos de crates sem ligação:
  em `crates/core/src/comandos/<assunto>.rs`, com `impl Comando<App>`.

```rust
/// Lista as sugestões do Raio-X numa situação.
#[derive(Debug, Deserialize, TS)]
pub struct RadarListar {
    /// `nova` (padrão), `aceita` ou `descartada`
    #[ts(optional = nullable)]
    pub situacao: Option<String>,
    /// máximo de linhas (padrão 100, até 500)
    #[ts(optional = nullable)]
    pub limite: Option<i64>,
}

impl<C: Contexto> Comando<C> for RadarListar {
    const NOME: &'static str = "radar_listar";
    type Saida = Vec<Sugestao>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        radar::listar(&app.db().await?, self.situacao, self.limite).await
    }
}
```

O `NOME` do `Modulo` é o id do registro de módulos (`eng_sistema::modulos`), não o nome do crate: o teste
`todo_comando_tem_o_dono_do_registro_de_modulos` confere. Tipos de saída comuns (`Html`, `Feito`, `PorId`,
`ArquivoAberto`…) estão em `eng_plataforma::comando`.

Depois, gere os tipos das telas: `ENG_GERAR_TIPOS=1 cargo test -p eng-core tipos_das_telas_em_dia` (o teste falha se
`app/src/lib/gerado/api.ts` ficar desatualizado). Na tela, `chamar('campanha_status', { id, status })` já sai tipado;
não passe `<T>`. Tipos que a tela importa de `lib/tipos.ts` são reexportados de lá.

Detalhes do `ts-rs`: campo opcional da entrada com `#[ts(optional = nullable)]`; `Decimal` de saída
`#[ts(type = "string")]`, de entrada `#[ts(as = "eng_plataforma::comando::Numero")]`; `Json<T>` com `#[ts(as = "T")]`;
texto do banco que só pode ter alguns valores com `#[ts(as = "OEnum")]`. Dois tipos com o mesmo nome no TypeScript
reprovam o teste: renomeie um com `#[ts(rename = "…")]`.

**Uma tarefa de fundo (3.0).** Algo que deve rodar sozinho de tempos em tempos vira um tipo em
`crates/core/src/tarefas/` com `impl TarefaDeFundo<App>`: `nome`, `intervalo`, `primeira_espera` (opcional),
`acordador` (opcional, para rodar antes da hora) e `volta`, que faz uma rodada e devolve `Resultado<()>`. Não crie
laço nem `tokio::spawn`: registre a tarefa em `tarefas::registrar` e o agendador cuida de esperar, acordar, parar e
anotar o último erro. Se precisar do banco, comece com `let Some(db) = app.banco_pronto().await else { return Ok(()) };`
— durante a partida (ou sem banco) a volta não faz nada.

**Um evento de domínio (3.0).** Quando algo que acontece num módulo precisa mudar outro, o módulo que avisa define
o evento (o tipo mora com ele) e o avisa na transação em que gravou:

```rust
/// O lead virou empresa no CRM.
#[derive(Debug, Clone)]
pub struct LeadConvertido {
    /// o lead convertido
    pub lead_id: i64,
    /// a empresa em que ele virou
    pub empresa_id: i64,
}

impl Evento for LeadConvertido {
    const NOME: &'static str = "lead convertido";
}

// no serviço, depois de gravar e antes do commit:
evento::avisar(&mut tx, &LeadConvertido { lead_id, empresa_id }).await?;
```

O módulo que reage escreve a reação, que recebe a mesma transação — `fn ao_converter_lead<'a>(tx: &'a mut
Tx<'_>, e: &'a LeadConvertido) -> Reacao<'a> { Box::pin(async move { … }) }` — e ela é registrada numa linha em
`crates/core/src/reacoes/mod.rs` (mais a linha da tabela no comentário do arquivo e no teste
`cada_evento_tem_quem_reaja`). Se a reação devolve erro, a gravação de quem avisou é desfeita junto: é assim que um
módulo recusa (ex.: o projeto não deixa o título passar do contratado). Evento sem reação registrada reprova a
métrica.

**Um trabalho sob pedido (3.0).** Comando que começa algo demorado (importar, instalar, gerar) usa
`Trabalho::rodar(titulo, "já em andamento", |t| async move { …; Ok(resumo) })`: um de cada vez, com o andamento
publicado em `t` para a tela acompanhar.

**Um arquivo num crate de domínio.** Código de um módulo vai no crate dele. Para usar outro módulo, ele precisa
estar num crate de baixo (`eng_base::empresa::…`) — se estiver em cima, é sinal de que a chamada está no sentido
errado: avise um evento ou leve a composição para o `eng-core`. Ao criar um arquivo, declare-o no `lib.rs` do crate e
reexporte-o no `crates/core/src/lib.rs` se as camadas de cima ou os programas usarem. Um crate novo entra no
`[workspace]` e no `[workspace.dependencies]` do `Cargo.toml` da raiz, em `CRATES_DOMINIO` do `tools/metricas.py` e
no mapa do `MODULES.md`.

**Um SQL.** Só no `repositorio.rs` do módulo dono da tabela (a métrica `sql_fora_de_repositorio` é 0 e a CI não
deixa subir). Repositório que passa de 800 linhas vira a pasta `repositorio/` (`mod.rs` + um arquivo por assunto). O repositório é um tipo (`Titulos`, `Leads`…); se a tabela tem `arquivado_em`, ele implementa
`eng_plataforma::Repositorio` (`TABELA`, `NOME`, `APELIDO`, `SELECT`) e ganha `buscar`, `travar` (FOR UPDATE) e
`arquivar` (com auditoria). Ler tabela de outro módulo num SELECT/JOIN pode, num tipo de apoio documentado
(`ApoioRadar`, `ApoioValidacao`); gravar, não: chame a API do dono (crate de baixo) ou avise um evento (de cima).
Valores simples por chave vão em `eng_sistema::parametros` (`ler`, `gravar`, `gravar_se_novo`, `somar`). Escreva o
SQL literal (sem `format!`) sempre que der, para o `tools/auditar_sql.py` conferir contra o banco.

**Uma tabela.** Migração nova em `migrations/`, no schema do módulo dono, registrada em `modulos.rs`; rode
`tools/auditar_sql.py` depois.

**Uma tela.** Componente em `app/src/modulos/<módulo>/telas/` e uma linha na tabela `rotas.ts` do módulo:
`{ padrao: '/propostas/:id', tela: PropostaVer }` (o `:id` chega como número; `props` para outra conversão).
Tela de lista ganha `menu: { rotulo, icone, tecla?, ordem }` e aparece no menu lateral, no Alt+número e na paleta;
detalhe que acende outra seção do menu leva `secao` (`'/leads/:id'` acende Campanhas). O padrão casa pelo começo do
caminho e o mais longo ganha (`/campanhas/nova` antes de `/campanhas/:id`); o teste `modulos/rotas.test.ts` fixa as rotas.
Se a seção é nova, ponha o primeiro trecho dela no programa dono em `app/src/lib/programas.ts`. Atalho de criação na
paleta: `criar` no `rotas.ts` do módulo. O que é comum a vários módulos vai para `app/src/lib/` (importe com `$lib/…`);
uma tela de um módulo pode usar componentes de outro, mas o `lib/` não importa de `modulos/`.

**Um formulário.** Use o kit (`$lib/kit`): o estado é um `Formulario` com a ação de gravar, e a janela é o
`FormModal` (formulário, Enter envia, rodapé Cancelar/Salvar, botão desligado enquanto grava — dois cliques não
gravam duas vezes):

```svelte
<script lang="ts">
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario, recusar } from '$lib/kit/formulario.svelte';
  // …
  const form = new Formulario(async () => {
    if (!empresaId) recusar('empresa_id', 'Escolha o cliente'); // validação da tela, igual à do servidor
    const r = await chamar('titulo_criar', { dados });
    toast.ok(`Título ${r.codigo} lançado`);
    aberto = false;
    onsalvo?.(r);
  });
</script>

<FormModal bind:aberto titulo="Novo título" {form} rotulo="Lançar">
  <Campo rotulo="Valor" erro={form.de('valor', 'Informe o valor')}><CampoValor bind:valor={d.valor} /></Campo>
</FormModal>
```

O campo que o servidor (ou `recusar`) apontou fica em `form.erro`; `form.de(campo, mensagem)` dá a mensagem só para
ele; `form.limpar()` ao abrir de novo. Uma janela de uma tela com a função de gravar já escrita usa
`new Formulario(salvarX)`. Ações extras do rodapé vão no snippet `acoes`; dentro do formulário, botão que não envia
leva `type="button"`. A métrica `rodapes_a_mao` não deixa voltar a escrever o rodapé à mão.

## 7. A catraca (`tools/metricas.py`)

A estrutura do código é medida a cada commit; `--conferir` falha se algum número piorou em relação a
`tools/metricas-base.json`, e `--gravar` grava a base nova (só quando melhorou de propósito — vai no mesmo commit).

| Métrica | O que conta | Hoje |
| --- | --- | --- |
| `arquivos_grandes` | arquivos de mais de 800 linhas (sem o módulo de testes) | lista na base |
| `funcoes_longas`, `maior_funcao` | funções de mais de 80 linhas e o tamanho da maior | na base |
| `pub_sem_doc` | funções públicas sem `///` (o `missing_docs` cobre o resto) | 0 |
| `sql_fora_de_repositorio` | `sqlx::query` fora de um `repositorio.rs` (ou da pasta `repositorio/`) | 0 |
| `ciclos_nucleo`, `ligacoes_nucleo` | ciclos entre módulos dentro de um crate e quantas ligações há | 0 e na base |
| `comandos_sem_tipo` | comandos ainda no despacho antigo por texto | 0 |
| `eventos_sem_reacao` | eventos de domínio que ninguém registrou em `reacoes/` | 0 (regra fixa) |
| `unicos_repetidos` | utilitário da plataforma definido de novo fora dela | 0 (regra fixa) |
| `telas_fora_de_modulo`, `rotas_fora_da_tabela`, `rodapes_a_mao` | telas fora de `modulos/`, rotas fora dos `rotas.ts`, rodapé de formulário escrito à mão | na base |

Crates em `CRATES_LIMPAS` (desde a 2.22, todos) não aceitam nenhum arquivo grande nem função
longa, mesmo que a base aceite. Ao trazer um crate para o padrão, ponha-o na lista.

## 8. Versão e entrega

- **A versão** está em `Cargo.toml` (`[workspace.package] version`), `app/package.json` e nos
  `apps/comercial/tauri.conf.json` — os três mudam juntos.
- **O `CHANGELOG.md`** conta o que mudou para o usuário (e, à parte, para quem mantém); o `ROADMAP.md` registra a
  etapa e a evidência de que foi validada (comandos rodados, teste do instalador).
- **O instalador** sai de `scripts/build-windows.sh` (README → Build de release). Antes de entregar, instale por cima da versão anterior (no Windows ou no Wine) e confira
  que a identidade não mudou: `HKCU\Software\Eng`, a chave de desinstalação `Eng`, as pastas
  `%LOCALAPPDATA%\Programs\Eng`, `%LOCALAPPDATA%\Eng` e `%APPDATA%\eng`, e `cli\eng.exe --version` com o número novo.
- **Regras permanentes (ADR 0011):** todo instalador é uma atualização da instalação existente; um `.exe` instala
  tudo e baixa os componentes de terceiros na hora; o modelo de IA nunca vai no instalador. Programa que deixa de
  existir sai por `PROGRAMAS_ANTIGOS` (`eng-protocolo`) e pela macro `ApagarProgramasAntigos` do `eng.nsi`.
- **Migração publicada não se edita**: corrigir é migração nova.
