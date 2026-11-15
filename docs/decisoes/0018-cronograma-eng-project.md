# ADR 0018 — Cronograma do projeto no Eng Project (2.9)

**Estado:** aceita (18/10/2026), implementada na 2.9.0 (não validada no Windows real).

**Contexto.** O Denys enviou o código do EngProject (um clone do MS Project em Rust/egui: tarefas, dependências,
recursos, custos, linha de base, Gantt, rede, calendário, relatórios, importação/exportação do XML do MS Project) e
pediu: "um projeto tem que ser abrido assim no Eng através desse clone de MS Project — isso é uma adição, não remova o
que ele já tem, a menos que seja algo que vai ficar duplicado".

**Decisões.**

1. **O EngProject entra na suíte como programa** ("Eng Project", `EngProject.exe`, id `project` em
   `eng-protocolo::PROGRAMAS`): aparece no lançador e no menu Iniciar, é instalado e atualizado pelo mesmo instalador
   (ADR 0011). O código veio inteiro (`crates/engp-core`, `crates/engp-io`, `apps/project`); só ganhou o ícone da suíte,
   a abertura de um arquivo pela linha de comando e ajustes de lint.
2. **Um arquivo por projeto, na pasta do projeto**: `<código>.engp` (formato nativo do EngProject) dentro da pasta de
   trabalho do projeto (ADR 0014). Assim o cronograma vai junto com os documentos e o backup.
3. **O Eng monta a primeira versão** (`cronograma.rs`, só quando o arquivo não existe): para cada fase do projeto uma
   tarefa-resumo "Elaboração — fase" com o marco "Entrega — fase" (prazo-limite = previsão da fase), as OS agendadas
   como tarefas "não começar antes de" e o marco "Entrega final" na data prevista. Depois disso o arquivo é do
   engenheiro: o Eng **não sobrescreve**.
4. **O Eng lê, não edita**: a aba Cronograma do projeto mostra o resumo lido do arquivo (início, término, avanço,
   tarefas concluídas, caminho crítico, atrasadas e a variação para a linha de base). Editar é no Eng Project
   ("Abrir cronograma").
5. **Nada duplicado foi removido**: as fases, OS, horas e prazos do Eng continuam sendo a fonte do que o Eng controla
   (faturamento, agenda, campo); o cronograma é o plano detalhado. Nada saiu.

**Consequências.** O arquivo `.engp` não é associado no Windows (abre pelo Eng ou pelo menu do Eng Project). Se o
engenheiro mudar fases no Eng depois de criado o cronograma, ajusta à mão no Eng Project (ou renomeia o arquivo
para o Eng montar um novo).
