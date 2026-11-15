# eng-erp-documentos — os documentos (GED) do Eng ERP (1.1, ADR 0046)

| Arquivo | O quê |
| --- | --- |
| `src/modelo.rs` | `TipoDeDocumento`, `AlvoDocumento`, `DadosDocumento` + `conferir`, `situacao` (vencido, vencendo em 30 dias, válido, sem validade), `casar` (o que os serviços pedem × o que está anexado) |
| `src/repositorio.rs` | todo o SQL (`Documentos`): a lista com o nome de quem é e o cliente dono, a revisão que vale, as revisões, arquivar |
| `src/servico.rs` | listar, ver, painel, salvar a ficha, guardar o arquivo no cofre (caminho ou base64), anexar (documento novo ou revisão), arquivar, conteúdo, abrir |
| `src/pendentes.rs` | o que o contrato, a OS e o orçamento pedem (itens do catálogo) e onde procurar o anexado |
| `src/comandos.rs` | `documento_listar`, `_ver`, `_painel`, `_salvar`, `_anexar`, `_arquivar`, `_pendentes`, `_conteudo`, `_abrir` |

Banco: `erp/migrations/0007_documentos.sql`. Telas: `app/src/erp/telas/Documentos.svelte`, `Documento.svelte`,
`telas/documentos/` (ficha e o que as telas dividem), `ui/NovoDocumento.svelte`, `ui/DocumentosDe.svelte` (o quadro no
cliente, contrato, OS e orçamento), `ui/VerArquivo.svelte`. Prumo: `listar_documentos`, `documentos_vencendo`.

Testes: as regras em `modelo.rs`; com banco em `erp/crates/nucleo/tests/documentos.rs` (cofre numa pasta temporária
por `ENG_DADOS_DIR`); no navegador, `tools/ponta_a_ponta/documentos.py` (sobe só o ERP com `so-erp.sh`).
