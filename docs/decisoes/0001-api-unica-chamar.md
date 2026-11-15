# ADR 0001 — Uma porta única `App::chamar(cmd, args)`

**Contexto.** O briefing pede comandos Tauri no formato `<modulo>_<verbo>` e uma CLI com os mesmos verbos.
Manter dezenas de comandos Tauri tipados, rotas HTTP e subcomandos em paralelo triplica o código de cola.

**Decisão.** O núcleo expõe um único dispatcher `App::chamar(cmd, args)` em `crates/core/src/api.rs`.
O Tauri registra um único comando (`chamar`); o `eng serve` expõe `POST /api/<cmd>`; a CLI chama o mesmo
dispatcher. Os nomes dos comandos continuam no formato `<modulo>_<verbo>`.

**Consequência.** Regras e validações ficam num só lugar e o app funciona igual no desktop e no navegador.
Em troca, a checagem de tipos entre Rust e TypeScript era manual (`app/src/lib/tipos.ts`). Desde a 2.14 (ADR 0022,
etapa 2) cada comando é um tipo registrado pelo módulo e os tipos das telas são gerados do Rust.
