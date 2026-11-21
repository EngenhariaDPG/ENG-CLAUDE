# Eng HVAC

Projeto de climatização completo, da planta civil à folha: enquadramento normativo, carga térmica, vazões de ar
externo, exaustão e pressurização, seleção de equipamentos e terminais, redes (dutos, frigorígena, dreno,
venezianas, filtros, ventiladores), memorial, especificação e folhas. É um **terceiro produto** no repositório do
Eng, ao lado do Eng CRM e do Eng ERP, e usa a mesma base (proposta na ADR 0050, `docs/decisoes/`).

**Situação (20/11/2026): só documentação.** Nenhum código ainda. A fase 0 começa depois que o Denys aceitar a
ADR 0050.

## Documentos

| Documento | O que tem |
| --- | --- |
| [docs/especificacao.md](docs/especificacao.md) | O que o software faz: escopo, normas, processo do projeto (2D e BIM), módulos e como calculam, bibliotecas, interface, validação, fases |
| [docs/documentacao-tecnica.md](docs/documentacao-tecnica.md) | Como será feito: tecnologia, divisão front-end × back-end, crates, modelo de dados, motores, API interna, janelas e ações, integrações, bibliotecas, qualidade, instalação, plano |
| [ROADMAP.md](ROADMAP.md) | Fases e situação de cada uma |
| [../docs/decisoes/0050-eng-hvac-produto.md](../docs/decisoes/0050-eng-hvac-produto.md) | A decisão de criar o produto neste repositório (proposta) |

Os dois documentos têm uma versão viva, editável e com comentários:

- Especificação: https://claude.ai/artifact/UYC2WiKkP8zBpYi7Y96ZPB
- Documentação técnica: https://claude.ai/artifact/UVipBisJxQy3k7ziaHJsck

As cópias desta pasta são as que valem para o código. Quando o documento vivo mudar, atualize a cópia aqui no mesmo
commit da mudança de código que depende dela.

## Onde vai ficar cada coisa

| Parte | Pasta | O que vai ter |
| --- | --- | --- |
| Motor de cálculo | `crates/` (`hvac-*`) | um crate por assunto: unidades, modelo, geometria, psicrometria, normas, carga térmica, ar, seleção, traçado, dutos, frigorígena, orquestração, armazenamento, entrada e saída |
| API interna | `crates/` (`hvac-app-api`) | comandos, consultas e eventos entre telas e motor |
| Programa | `apps/desktop` (`EngHVAC.exe`) | a janela (Tauri) com o motor no mesmo processo |
| Telas | `../app/src/hvac` | telas em Svelte, com `$lib/ui` e `$lib/kit` do Eng |
| Bibliotecas iniciais | `dados/` | clima, materiais, tabelas Carrier, regras normativas, padrão de folha |
| Testes de referência | `testes/referencia/` | projetos com resultado esperado (primeiro: o Laboratório Veterinário) |
| Instalador | `instalador/` | script do instalador, como o do ERP |

## Regras

As mesmas do repositório (`../AGENTS.md`) e do ERP (`../erp/LEIA-ME.md`), mais estas do produto:

- **Código sempre comentado e fácil de manter**: `//!` em todo arquivo, `///` em todo item público; arquivo até 800
  linhas, função até 80. Toda fórmula cita a norma, o item ou a equação de onde vem.
- **Nenhum cálculo de engenharia no front-end.** A tela recebe do motor números e geometria prontos.
- **Cada número calculado sabe de onde veio** (entrada, tabela da norma ou equação), para o memorial e para o
  "ver a conta".
- **Normas são dados, não código**: regra nova ou revisada é registro novo nas bibliotecas, com norma, edição e item.
  O texto da norma não entra no repositório (direito autoral da ABNT), só os parâmetros e a referência.
- **Marcas e modelos não vêm de fábrica**: o cadastro de equipamentos é do usuário.
- **O contorno dos ambientes no 2D é manual** (o reconhecimento automático de polilinhas erra demais); paredes,
  orientação e áreas por direção saem do contorno automaticamente.
- **Tudo funciona à mão**; automação (traçado semiautomático, sugestões) sempre pode ser editada.

## Referência do fluxo atual

As planilhas do Laboratório Veterinário (classificação dos ambientes, carga térmica pelo método Carrier, dutos de
renovação) mostram o fluxo que o Eng HVAC substitui. Elas não estão no repositório, porque têm dados de cliente e
quase 30 MB. Na fase 1, os números delas viram o teste de referência em `testes/referencia/`, só com os dados de
entrada e os resultados esperados.
