# ADR 0002 — Ajustes em relação à stack do briefing

| Briefing | Implementado | Motivo |
| --- | --- | --- |
| SvelteKit (SPA/static) | Svelte 5 + Vite, roteador por hash | Sem SSR nem rotas de servidor; menos configuração para empacotar no Tauri |
| `sqlx::query!` checado em compilação | `sqlx::query`/`query_as` em tempo de execução | Compilar sem banco ligado (inclusive a compilação cruzada); cobertura por testes de integração |
| Tipos TS gerados com `ts-rs` | Gerados desde a 2.14 (ADR 0022, etapa 2) | Até a 2.13 `tipos.ts` era mantido à mão; o `bigint` do `i64` foi resolvido com `with_large_int("number")` |
| PDF com typst embutido | HTML de impressão + "Salvar como PDF" do Windows | Evita ~40 MB de fontes/compilador no executável; resultado A4 idêntico |
| Senha do MySQL no keyring | Senha em `%APPDATA%\eng\eng.toml` | Máquina de uso pessoal; keyring fica para a próxima versão |
| `crates/db` separado | SQL dentro de cada módulo do `core` | Transações atravessam módulos (aceite → projeto → títulos); separar exigiria repositório genérico |

Tudo continua com regra no `core`, migrations versionadas, `rust_decimal` para dinheiro e auditoria em toda escrita.
