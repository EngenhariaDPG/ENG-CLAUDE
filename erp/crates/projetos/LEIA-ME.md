# eng-erp-projetos — cliente → projeto → tudo dentro (ERP 1.2, ADR 0047)

| Arquivo | O quê |
| --- | --- |
| `src/cronograma.rs` | a conta do cronograma (calendário, ida e volta, folga, caminho crítico, grupos, marcos, linha de base) — sem banco; testes em `cronograma_testes.rs` |
| `src/modelo.rs` | `DadosProjeto` + `conferir`, `StatusProjeto` e as mudanças que valem |
| `src/repositorio.rs` | todo o SQL: `Projetos` (ficha, situação, cronograma, arquivar) e `Ligacoes` (ligar, desligar, o que pertence pela vista `projeto.membro`) |
| `src/servico.rs` | listar, ver, salvar, situação, cronograma, prévia, linha de base, ligar, desligar, projeto do contrato, painel |
| `src/comandos.rs` | `projeto_listar`, `_ver`, `_salvar`, `_situacao`, `_cronograma`, `_calcular`, `_linha_base`, `_arquivar`, `_ligar`, `_desligar`, `_de`, `_do_contrato`, `_painel` |

Banco: `erp/migrations/0008_projetos.sql`. O financeiro do projeto (`resultado_projeto`) fica no núcleo
(`erp/crates/nucleo/src/comandos/resultado_projeto.rs`), porque junta contratos, OS e o complemento.

Telas: `app/src/erp/telas/Projetos.svelte`, `Projeto.svelte`, `telas/projetos/` (ficha, cronograma, Gantt, itens,
financeiro, `cronograma.ts` com testes), `ui/NovoProjeto.svelte`, `ui/ProjetoDe.svelte`, `ui/ProjetosDoCliente.svelte`.

Testes: as regras nos módulos; com banco em `erp/crates/nucleo/tests/projetos.rs`; no navegador,
`tools/ponta_a_ponta/projetos.py` (sobe só o ERP com o complemento: `so-erp.sh`).
