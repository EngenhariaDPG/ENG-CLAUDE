# Núcleo (Eng ERP)

Junta os módulos do ERP e entrega às telas uma porta só (`App::chamar`).

| O quê | Onde |
| --- | --- |
| O programa em execução (banco embutido, configuração, IA, tarefas de fundo) | `src/app.rs` |
| Migrações (`erp/migrations`) e áreas do banco | `src/banco.rs` |
| Quem é dono de quê (áreas, tabelas, prefixos de comando) | `src/modulos.rs` |
| Registro dos comandos e geração dos tipos das telas | `src/comandos/mod.rs` |
| Comandos do núcleo (área `plataforma`): `sistema_status`, `sistema_abrir`, `sistema_abrir_pasta`, `ia_*`, `backup_*` | `src/comandos/sistema.rs` |
| Testes com PostgreSQL (`ENG_TEST_PG`) | `tests/comum/` (banco novo por teste), `tests/banco.rs` (0.1), `tests/cadastros.rs` (0.2), `tests/orcamentos.rs` (0.3), `tests/contratos.rs` (0.4), `tests/os.rs` (0.5), `tests/financeiro.rs` (0.6) |

Tabelas da área `plataforma`: `auditoria` (toda gravação; também a fila de avisos para os outros programas),
`parametro`, `sequencia`.
