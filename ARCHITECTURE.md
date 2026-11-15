# Arquitetura do Eng

O Eng é o software comercial de um escritório de engenharia de uma pessoa só: clientes, vendas e prospecção. Desde a
2.22 (ADR 0025) é **um programa só, o Eng Comercial** (`Eng.exe`), sobre o Eng Servidor e um banco PostgreSQL
embutido; a parte técnica o Denys toca no AFFiNE e o módulo de gestão saiu. Este documento separa o que existe do que
está planejado; o andamento fica em `ROADMAP.md` e as decisões em `docs/decisoes/`.

Legenda: **[feito]** implementado e testado · **[parcial]** implementado, validação incompleta · **[plano]** só desenho.

## 1. Como é hoje (2.22) [parcial: falta validar no Windows real]

```
Eng.exe (Eng Comercial) ── janela Tauri (crates/shell) ──POST /api/<cmd> + x-eng-token──┐
navegador (eng serve) ─────────────────────────────────────────────────────────────────┤
cli\eng.exe ─────────────────────────────────────────────────────────────────────────┤
                                                   EngServidor.exe (crates/servidor, axum)
                                                   eng-core::App::chamar("modulo_verbo", args)
                                                   ├─ regras, estados, auditoria
                                                   ├─ tarefas de fundo (backup, agenda, fila, e-mail, radar)
                                                   └─ sqlx ──► PostgreSQL embutido (porta 5433), schema por módulo
```

- **Um ponto de entrada** (`App::chamar`, ADR 0001); desktop, navegador e CLI usam o mesmo.
- **Regras só nos módulos**: estados mudam por `transicao()`, toda escrita audita na mesma transação, nada é apagado
  (`arquivado_em`), códigos legíveis por sequência com trava (`EMP-2026-0001`).
- **Módulos**: Cadastros e agenda (`eng-base`), CRM (`eng-crm`: funil, propostas, aceite, catálogo), Prospecção
  (`eng-prospeccao`: base da Receita, campanhas, fila com IA local, validação, Raio-X, radar, e-mail, vendas) e o Prumo
  (`eng-assistente`, ADR 0016: assistente na IA local que só opera por comandos de `App::chamar`). Mapa em `MODULES.md`.
- **O que saiu (ADR 0025)**: Técnico (projetos, OS, documentos, equipamentos, Eng Campo), Gestão (contas, contratos,
  obrigações), Eng Fluxos, Eng Project, Eng BI e o lançador. As tabelas deles continuam no banco, sem código.
- **Banco**: PostgreSQL embutido (ADR 0010). Esquema em `migrations/`. Texto comparado com `eng_norm`.

## 2. Arquitetura da 3.0 (ADR 0022) [em andamento]

Camadas, de cima para baixo (cada uma só usa a de baixo): programas e telas → Eng Servidor (registro de comandos e
agendador de tarefas de fundo) → módulos de domínio (um crate cada: comandos → serviço → modelo → repositório) →
`eng-plataforma` → PostgreSQL. Módulos não se chamam: publicam eventos de domínio. Sete etapas; a CI barra qualquer
piora das métricas (`tools/metricas.py --conferir`). Guia: `docs/DESENVOLVIMENTO.md`.

- [feito] Etapa 1 (2.13): `crates/plataforma` — erro, banco (auditoria, códigos, origem), `trait Estado` +
  `enum_texto!`, textos (normalização igual à `eng_norm`), datas, campos.
- [feito] Etapa 2 (2.14): cada comando é um tipo (`trait Comando`) registrado pelo módulo (`trait Modulo`) em
  `crates/core/src/comandos/`; os tipos das telas são gerados do Rust (`app/src/lib/gerado/api.ts`).
- [feito] Etapa 3 (2.15): tarefas de fundo são tipos com `trait TarefaDeFundo` (`crates/core/src/tarefas/`), ligadas
  por um `Agendador` (`eng_plataforma::tarefa`) só no Eng Servidor e no `eng serve`; trabalhos sob pedido usam
  `Trabalho::rodar`.
- [feito] Etapa 4 (2.16): eventos de domínio (`eng_plataforma::evento`) que rodam na transação de quem avisa, com
  as reações registradas em `crates/core/src/reacoes/`; telas que juntam módulos em `crates/core/src/visoes/`;
  utilitários sem dono em módulos neutros (`contato`, `calendario`, `publico`, `eng_plataforma::dinheiro`). Zero
  ciclos entre os módulos do núcleo.
- [feito] Etapa 5, parte 1 (2.17): um crate por módulo; o `eng-core` é a camada que junta (estado, comandos,
  tarefas, reações, visões) e reexporta os módulos. Mapa em `MODULES.md`.
- [feito] Etapa 5, partes 2 e 3 (2.18): dentro de cada crate, cada módulo é `modelo` / `repositorio` / serviço (todo
  SQL num `repositorio.rs`: `sql_fora_de_repositorio` 658 → 0); os comandos de um módulo só moram no crate dele,
  genéricos no contexto (`eng_sistema::contexto::Contexto`); no `eng-core` ficam os que precisam do `App`.
- [feito] Etapa 6 (2.19): telas por módulo (`app/src/modulos/<módulo>/`, espelhando os crates), roteador por tabela
  (`rotas.ts` de cada módulo; menu, teclas, seção acesa e paleta saem dela) e kit de formulários (`$lib/kit`:
  `Formulario` + `FormModal`, um envio de cada vez). A catraca mede o front (telas fora de módulo, rodapés à mão,
  rotas fora da tabela).
- [feito] Etapa 7, parte 1 (2.20): documentação 100% (todo item público com `///`, todo arquivo com `//!`);
  `missing_docs` ligado em `[workspace.lints]` para todos os crates e reprovado pelo clippy da CI.
- [feito] Etapa 7, parte 2 (2.21): Eng Project e Eng BI nos limites de tamanho (arquivo até 800 linhas, função até
  80), em `CRATES_LIMPAS`.
- [feito] Etapa 7, parte 3 (2.22): o Eng Comercial nos limites (prospecção, CRM, cadastros, núcleo, IA local), com
  saída idêntica conferida por harness de ouro contra o código antigo e o banco; os crates do Comercial em
  `CRATES_LIMPAS`. No meio da etapa o Eng ficou só com o Comercial (ADR 0025).

## 3. Distribuição (ADR 0011) [feito, não validado no Windows real]

- **Um instalador só**, sempre como **atualização** da instalação existente (identidade fixa: `HKCU\Software\Eng`,
  desinstalação `Eng`, `%LOCALAPPDATA%\Programs\Eng`, `%LOCALAPPDATA%\Eng`, `%APPDATA%\eng`). Instala o `Eng.exe`, o
  Eng Servidor e a CLI e **baixa os componentes na versão mais nova** (PostgreSQL, llama.cpp, Visual C++, WebView2). O
  modelo de IA é escolhido dentro do Eng. Programas que deixaram de existir saem pelo instalador
  (`PROGRAMAS_ANTIGOS` e a macro `ApagarProgramasAntigos`).

## 4. Riscos conhecidos

- Instalador e banco embutido no Windows só foram verificados por compilação e simulação no Linux.
