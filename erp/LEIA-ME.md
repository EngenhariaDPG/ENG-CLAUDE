# Eng ERP

Orçamentos, contratos, ordens de serviço e financeiro para empresas de engenharia de uma pessoa só. É **outro
produto**, ao lado do Eng CRM (o antigo Eng Comercial), no mesmo repositório para usar a mesma base (ADR 0040). A definição da 1ª versão
(decisões, módulos, etapas E0–E8) está no documento "Eng ERP — definição da 1ª versão".

## Onde fica cada coisa

| Parte | Pasta | O que tem |
| --- | --- | --- |
| Núcleo | `crates/nucleo` (`eng-erp-nucleo`) | `App` (banco, configuração, IA, despacho), migrações, registro de módulos e de comandos |
| Cadastro | `crates/cadastro` (`eng-erp-cadastro`) | dados da própria empresa (0.1); clientes, fornecedores, contatos, custo da hora (0.2) |
| Catálogo | `crates/catalogo` (`eng-erp-catalogo`) | serviços com checklist, documentos, composição de custo, margem e modelos prontos (0.2) |
| Orçamento | `crates/orcamento` (`eng-erp-orcamento`) | orçamento com custo, impostos e margem, opções, proposta, envio, revisão, aceite e recusa (0.3) |
| Contrato | `crates/contrato` (`eng-erp-contrato`) | contrato avulso e recorrente, parcelas previstas, aditivo, reajuste, renovação, encerramento e o documento (0.4) |
| Ordens de serviço | `crates/os` (`eng-erp-os`) | OS geradas pelo contrato recorrente, do orçamento ou avulsas; checklist, horas, materiais, fotos, relatório (0.5) |
| Integração com o Eng CRM | `crates/integracao` (`eng-erp-integracao`) | Clientes e serviços do CRM, caixa de entrada (venda → contrato ou OS, "Orçar no ERP" → orçamento), avisos de volta, importação do Eng Gestão (0.7, ADR 0043) |
| Contrato com os complementos | `crates/complemento` (`eng-erp-complemento`) | mensagens, origens a cobrar, pacote assinado e a ferramenta de assinar (0.6, ADR 0041) |
| Financeiro (complemento) | `complementos/financeiro` (`eng-erp-financeiro`) | programa à parte com instalador próprio: receber, pagar, baixas, contas, despesas fixas, fluxo (Financeiro 1.0) |
| ERP no navegador | `crates/servidor` (`eng-erp-servidor`, binário `eng-erp`) | `serve`, `componentes instalar`, `db parar` |
| Programa | `apps/desktop` (`EngERP.exe`) | a janela (Tauri) com o núcleo no mesmo processo |
| Banco | `migrations/` | uma migração nova a cada mudança (nunca editar uma publicada) |
| Telas | `../app/src/erp` | `App.svelte`, `rotas.ts`, `telas/`, `ui/Icone.svelte`, `tema.css` (paleta índigo) |
| Instalador | `instalador/` | `erp.nsi`, imagens, `build-windows.sh` |

Base comum (não copiar): `eng-plataforma`, `eng-sistema` (com `eng_protocolo::identidade` escolhendo as pastas, portas
e banco do ERP), `$lib/ui`, `$lib/kit`, `$lib/canal` no front.

## Regras (as mesmas do Comercial, `AGENTS.md`)

- Código comentado: `//!` em todo arquivo (o que faz, onde se encaixa), `///` em todo item público, `LEIA-ME.md` em
  cada módulo; função até 80 linhas, arquivo até 800.
- Regra de negócio só no crate do módulo (modelo testável sem banco), SQL só no `repositorio.rs` do dono, toda
  gravação auditada na mesma transação, nada é apagado (`arquivado_em`), dinheiro em `Decimal`.
- Tabela nova: na área (schema) do módulo dono e registrada em `crates/nucleo/src/modulos.rs` (o teste confere com as
  migrações). Comando novo: no crate do módulo, registrado em `crates/nucleo/src/comandos/mod.rs`; os tipos das telas
  saem de `ENG_GERAR_TIPOS=1 cargo test -p eng-erp-nucleo tipos_das_telas_em_dia`.
- A IA só sugere; tudo funciona à mão.

## Verificações

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
ENG_TEST_PG='postgres:<senha>@127.0.0.1:5432' cargo test -p eng-erp-cadastro -p eng-erp-catalogo -p eng-erp-orcamento -p eng-erp-contrato -p eng-erp-os -p eng-erp-integracao -p eng-erp-complemento -p eng-erp-financeiro -p eng-erp-nucleo -p eng-erp-servidor
cd app && pnpm check && pnpm test && pnpm build:erp
# no navegador: ENG_CONFIG=<pasta>/eng-erp.toml ENG_DADOS_DIR=<pasta>/dados eng-erp serve --porta 8798
bash erp/instalador/build-windows.sh   # instalador em dist-windows-erp/
```
