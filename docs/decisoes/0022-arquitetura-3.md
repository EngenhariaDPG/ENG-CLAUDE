# ADR 0022 — Arquitetura da 3.0: plataforma, módulos em camadas e catraca de qualidade

**Estado:** aceita (28/10/2026). Etapa 1 implementada na 2.13.0; etapa 2 na 2.14.0; etapa 3 na 2.15.0; etapa 4 na 2.16.0; etapa 5, primeira parte (um crate por módulo), na 2.17.0; partes 2 e 3 (repositórios e comandos nos crates) na 2.18.0; etapa 6 (telas por módulo, roteador por tabela, kit de formulários) na 2.19.0; etapa 7, primeira parte (documentação 100%), na 2.20.0; segunda parte (Eng Project e Eng BI no padrão de tamanho) na 2.21.0; terceira parte (todos os crates no padrão de tamanho) na 2.22.0, junto com a ADR 0025 (o Eng ficou só com o Comercial; os crates dos módulos que saíram foram removidos).

**Contexto.** O Denys, ao planejar a 3.0 (versão que poderá ser vendida): "antes de ser comercial, o software precisa
ser um projeto completo, com modularidade, capacidade de expansão e manutenção de código, documentado, com o código
comentado, orientado a objeto, com integração natural e bem feita, e não um monte de gambiarras sem hierarquia de
código e sem otimização". A auditoria da 2.12 (documento "Eng 3.0 — auditoria do código e arquitetura-alvo") mediu:

- o núcleo é um crate só com 42 mil linhas; `api.rs` tem 3.236 linhas e a função `chamar_comando` 1.313;
- 47 funções do núcleo passam de 100 linhas; 17 pares de módulos se chamam mutuamente;
- 669 consultas SQL espalhadas em 38 arquivos, misturadas com as regras; 1 trait em 42 mil linhas;
- utilitários repetidos (`normalizar` em 3 versões diferentes, escape de HTML em 4, data em 3) e a máquina de estados
  escrita de novo em cada entidade;
- metade das funções públicas do núcleo sem descrição; Eng Project e Eng BI quase sem nenhuma.

**Decisões.**

1. **Estabilidade antes de função nova.** Até a 3.0 só entram correções de erro; nenhuma função nova.
2. **Arquitetura em camadas** (de cima para baixo; cada camada só usa a de baixo):
   programas e telas → Eng Servidor (registro de comandos e agendador de tarefas de fundo) → módulos de domínio (um
   crate cada) → `eng-plataforma` → PostgreSQL. Dentro de cada módulo: **comandos → serviço → modelo (tipos e
   regras) → repositório (o SQL)**. Módulos não se chamam: publicam **eventos de domínio** (proposta aceita, OS
   concluída, título pago) que rodam na mesma transação.
3. **Orientação a objeto do jeito do Rust:** classe = `struct` + `impl` com campos privados; interface = `trait`;
   herança = composição + métodos padrão do trait; polimorfismo = genéricos e `dyn Trait`. Papéis com trait próprio:
   `Estado`, `Comando`, `Modulo`, `Repositorio`, `TarefaDeFundo`.
4. **Sete etapas, cada uma uma versão que instala por cima:** (1) plataforma; (2) comandos tipados com tipos das telas
   gerados do Rust; (3) tarefas de fundo fora do `App`; (4) eventos de domínio; (5) um crate por módulo; (6) telas por
   módulo; (7) documentação completa. Antes de mexer num módulo, testes que fixam o comportamento atual.
5. **Catraca na CI** (`tools/metricas.py --conferir`): mede arquivos acima de 800 linhas, funções acima de 80,
   funções públicas sem `///`, SQL fora de repositório, ciclos e ligações entre módulos do núcleo. **Nada pode piorar**
   em relação a `tools/metricas-base.json`; quando melhora, a base é regravada (`--gravar`). Crates já no padrão
   (`CRATES_LIMPAS`) não aceitam nenhuma violação, e os utilitários da plataforma não podem ser definidos de novo.
6. **A 3.0 sai quando a tabela de metas da auditoria for atingida inteira.**

**Etapa 1 (2.13.0).** Crate `crates/plataforma` (`eng-plataforma`, `#![deny(missing_docs)]`): `erro`, `banco`
(tipos `Db`/`Tx`, auditoria, códigos legíveis, origem das gravações), `estado` (trait `EnumTexto`, trait `Estado` e a
macro `enum_texto!`), `texto` (normalização igual à `eng_norm` do banco, escape de HTML), `tempo`, `campos`. O núcleo
reexporta `crate::erro` e `crate::db` para os caminhos antigos continuarem valendo enquanto os módulos migram. Os
utilitários repetidos saíram; proposta, projeto, OS, aditivo, título, oportunidade e lead implementam `Estado`.

**Etapa 2 (2.14.0).** Cada comando é um tipo: a `struct` é a entrada, `impl Comando<App>` diz o nome, a saída e o
que fazer (`eng_plataforma::comando`). Cada módulo implementa `Modulo<App>` e registra os seus (`crates/core/src/
comandos/`, um arquivo por assunto); o `App::chamar` só procura no registro. O `chamar_comando` (1.313 linhas na 2.12)
e a leitura de argumentos por nome (`Args`) acabaram. Os tipos das telas saem do Rust com `ts-rs`
(`app/src/lib/gerado/api.ts`, conferido por teste): `chamar`/`executar` nas telas só aceitam comandos que existem,
com a entrada certa, e devolvem a saída tipada — os `i64` saem como `number` (`with_large_int`) e o `Decimal` como
`string` (saída) ou `string | number` (entrada). Saídas que eram JSON montado à mão viraram structs; textos que só
podem ter alguns valores (estágio, canal, situação) saem como enums. As tarefas que dependem do `App` (importação da
Receita, IA, validação, Raio-X, correio, atualização) foram para `api/prospeccao.rs` e `api/sistema.rs`, em métodos
que os comandos chamam; o agendador sai do `App` na etapa 3. A conferência das preferências mudou para os tipos de
configuração (`ConfigX::conferir`).

**Etapa 3 (2.15.0).** `eng_plataforma::tarefa` tem o `trait TarefaDeFundo<C>` (nome, intervalo, primeira espera,
acordador opcional e uma `volta`) e o `Agendador<C>`, dono dos laços: um por tarefa, com parada limpa e a situação de
cada uma (voltas, última volta, último erro). As oito tarefas do Eng (vigia do banco, fila viva, correio, fluxos,
radar, agenda, backup do dia, atualização) são tipos em `crates/core/src/tarefas/`; o `App` só guarda o estado que as
telas leem e o agendador, ligado por `App::ligar_tarefas` no Eng Servidor e no `eng serve`. Acabaram os laços soltos
dentro do `App` (`iniciar_supervisor`, `iniciar_vigia`, `ligar_fluxos`) e as chaves `habilitar_*`. As tarefas esperam
a partida do banco (`App::banco_pronto`). Os trabalhos sob pedido (importar a Receita, instalar a IA, Raio-X,
validação, mapa de mercado, baixar atualização) usam `Trabalho::rodar`, que junta começo, execução em segundo plano e
fim; `Trabalho`/`Progresso` foram para a plataforma. O `api.rs` foi para 480 linhas: execução dos fluxos e o Prumo
viraram `api/fluxos.rs` e `api/prumo.rs`, e o backup foi para `manutencao`.

**Etapa 4 (2.16.0).** `eng_plataforma::evento` tem o `trait Evento` (o tipo mora no módulo que avisa), as `Reacoes`
(quem reage a cada evento) e `avisar(tx, &evento)`, que roda as reações **na transação de quem avisa**: se uma
recusa, tudo é desfeito. O registro fica na camada de cima, `crates/core/src/reacoes/` (instalado pelo `App::new` e
pelos testes); a métrica reprova evento sem reação registrada. Três eventos substituem chamadas cruzadas:
`campanha::LeadConvertido` (o Raio-X do lead passa para a empresa), `financeiro::TituloDoProjetoMudou` (o projeto
confere o contratado e acerta concluído ↔ faturado) e `projeto::ProjetoFaturado` (os aditivos ligam a parcela
combinada ao título). As telas que juntam vários módulos (ficha da empresa, tela do projeto, tela do lead com a
validação) subiram para `crates/core/src/visoes/` e para os comandos. Utilitários sem dono saíram para módulos
neutros: dinheiro (`eng_plataforma::dinheiro`), calendário e feriados (`calendario`), base pública da Receita
(`publico`), telefones e e-mails (`contato`), espaço em disco (`disco`). Os ciclos entre módulos do núcleo foram de
16 para **0** — mas a métrica da 2.16.0 só via pares (A ⇄ B) e deixou passar um ciclo de quatro (agenda → proposta →
crm → agenda), desfeito na 2.17.0 levando a varredura da agenda para a camada de cima (`crates/core/src/varredura/`, uma
função por regra); desde então a métrica acha ciclos de qualquer tamanho (componentes fortemente conexos).

**Etapa 5, primeira parte (2.17.0).** Cada módulo virou um crate (`crates/<módulo>`, `eng-<módulo>`): `eng-sistema`
(infraestrutura do servidor: configuração, PostgreSQL, migrações, registro de módulos, IA local, navegador,
componentes, cofre, manutenção), `eng-base`, `eng-financeiro`, `eng-documentos`, `eng-projetos`, `eng-crm`,
`eng-contratos`, `eng-equipamentos`, `eng-campo`, `eng-prospeccao`, `eng-automacao` e `eng-assistente`. O Cargo
recusa dependência em círculo entre eles, então a ordem das camadas deixou de depender só da métrica. O `crm.rs`, que
misturava três módulos, virou `empresa.rs` (Base), `ativo.rs` (Equipamentos) e `crm.rs` (funil). O `eng-core` ficou
como a camada que junta: `App`, comandos, tarefas, reações, visões, painel, busca, BI e a varredura; ele reexporta os
módulos (`eng_core::proposta` continua valendo para servidor, CLI e testes).

**Etapa 5, partes 2 e 3 (2.18.0).** Dentro de cada crate, cada módulo virou pasta `modelo.rs` (tipos e regras),
`repositorio.rs` (o SQL) e `mod.rs` (serviço: transação, regras, auditoria, eventos), com arquivos de assunto quando
o módulo é grande. O repositório é um tipo; com `arquivado_em`, implementa `eng_plataforma::Repositorio` (`buscar`,
`travar` com FOR UPDATE, `arquivar` auditado). A regra: só o dono grava na tabela; ler tabela de outro módulo num
SELECT/JOIN fica num tipo de apoio documentado; gravar em tabela alheia vira chamada à API do dono (crate de baixo) ou
evento (crate de cima). A tabela `parametro` ganhou dono (`eng_sistema::parametros`). `sql_fora_de_repositorio` foi de
658 a **0**, e o `tools/auditar_sql.py` (que confere cada SQL contra o banco) pegou um erro de tipo novo antes da
entrega. Na parte 3, os comandos que só dependem do seu módulo foram para `crates/<módulo>/src/comandos/`, genéricos
no contexto do servidor (`impl<C: Contexto> Comando<C>`, com `eng_sistema::contexto::Contexto`: banco, configuração e
IA); o `App` implementa o trait e o `eng-core` registra os módulos dos crates. Ficaram no núcleo 64 comandos, os que
precisam do `App` (tarefas de fundo, fila, correio, IA, atualização) ou de visões que juntam módulos; 251 foram para os
crates. Os nomes, os caminhos reexportados e os tipos das telas não mudaram.

**Etapa 6 (2.19.0).** As telas seguem os módulos: `app/src/modulos/<módulo>/` tem as telas (`telas/`), os componentes,
os formulários e a tabela de rotas do módulo (`rotas.ts`), espelhando os crates; `app/src/lib/` fica com o que é comum
(api, ui, roteador, kit, formato, tipos, programas, Prumo; atalho `$lib`) e não importa dos módulos. O roteamento era
uma cadeia de 40 `if` no `App.svelte`, com o menu e as regras de seção à parte; agora cada rota é uma linha da tabela
(padrão, tela, item de menu, seção acesa) e o `$lib/roteador` casa o caminho do mesmo jeito que a cadeia fazia (pelo
começo, o mais longo ganha), o que um teste fixa caso a caso. O menu, as teclas Alt+número e a paleta (que não listava
dez telas) saem da tabela. O kit de formulários (`Formulario` + `FormModal`) tirou o rodapé Cancelar/Salvar e o
`try/catch` repetidos de 55 janelas e corrigiu um defeito comum a elas: o botão de salvar não travava enquanto gravava
e dois cliques rápidos gravavam dois registros (conferido no navegador antes e depois). A catraca ganhou três medidas
do front: telas fora de `modulos/` (0), rodapés escritos à mão (3) e decisões de rota fora da tabela (1).

**Etapa 7, primeira parte (2.20.0).** Todo item público está documentado — tipos, campos, variantes, funções e
constantes de todos os crates, inclusive Eng Project, Eng BI, CLI e executáveis (faltavam 2.941 descrições; as funções
públicas sem `///`, que a catraca conta, foram de 360 a **0**) — e todo arquivo começa com `//!`. Para que não volte
a faltar, o `Cargo.toml` da raiz liga `missing_docs` em `[workspace.lints]` e todo crate o herda; como o clippy da CI
roda com `-D warnings`, item novo sem descrição reprova. A descrição dos campos dos tipos das telas segue para o
`api.ts` gerado, como comentário. O guia do desenvolvedor ficou completo: regras de documentação, a catraca métrica
a métrica, versão e entrega, programas à parte. A segunda parte (2.21.0) traz para os limites de tamanho os arquivos
e funções que ainda passam deles, a maioria no Eng Project e no Eng BI.

**Etapa 7, segunda parte (2.21.0).** O Eng Project e o Eng BI, que vieram de programas à parte, entraram no padrão:
nenhum arquivo acima de 800 linhas, nenhuma função acima de 80 (eram 61 funções longas, a maior com 602 linhas, e 8
arquivos grandes). Os arquivos grandes viraram pastas por assunto (`taskview/`, `dialogs/`, `ribbon/`, `resview/`,
`app/`, `mspdi/`, `eval/`, `views/`) e as funções longas viraram passos com nome (o CPM do agendador em estrutura,
arestas, ordem, ida, volta, folgas, atribuições, resumos e totais; o avaliador DAX em funções por assunto). Como é
uma reorganização, a prova é o comportamento: um programa de conferência compara o código de antes com o de agora
(cronograma, XML do MS Project, DAX, consultas de visual, página de impressão) e as telas capturadas antes e depois
são iguais pixel a pixel. Os cinco crates entraram em `CRATES_LIMPAS`: a CI não aceita mais violação neles. O que
sobra fora do padrão (assistente, IA, prospecção, CLI) é a terceira parte (2.22.0).

**Consequências.** O código passa a ter um lugar certo para cada coisa, e a CI impede que volte a crescer fora dele.
Durante as etapas, convivem o jeito antigo (funções avulsas em `crates/core`) e o novo; a base da catraca registra
quanto falta. Conexão e migrações ficam no núcleo até o registro de módulos virar trait (etapa 2).
