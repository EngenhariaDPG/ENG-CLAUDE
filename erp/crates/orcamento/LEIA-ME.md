# Orçamento (Eng ERP)

Do custo à proposta aceita: o orçamento parte do catálogo, recebe o preço pela margem e pelos impostos, vira a proposta
(impressa ou salva em PDF), é enviado, revisado e aceito ou recusado.

| O quê | Onde |
| --- | --- |
| Área no banco | `orcamento` |
| Tabelas | `orcamento` (opções e itens em JSONB; aceite e recusa em JSONB) |
| Comandos | `orcamento_listar`, `orcamento_ver`, `orcamento_novo`, `orcamento_salvar`, `orcamento_calcular`, `orcamento_item_do_catalogo`, `orcamento_enviar`, `orcamento_aceitar`, `orcamento_recusar`, `orcamento_revisar`, `orcamento_arquivar`, `orcamento_documento` |
| Regras | `src/modelo.rs` (`conferir`): cliente, título, validade 1–365 dias, impostos + margem abaixo de 95 %, opções com nome (quando há mais de uma), uma recomendada, itens com descrição, quantidade e custo congelado |
| A conta | `src/calculo.rs`: preço sugerido = custo ÷ (1 − (impostos + margem) ÷ 100); mínimo = custo ÷ (1 − impostos ÷ 100); lucro = preço − imposto − custo |
| Status | `src/aceite.rs` (`permite`): só o rascunho se edita; enviado muda por nova revisão; aceite e recusa a partir do rascunho ou do enviado; aceito e substituído não mudam |
| Hora congelada | `servico::congelar_horas`: ao entrar no orçamento, cada linha de horas leva o valor da hora daquele dia |
| Proposta | `src/documento.rs` (`html`): A4, sem nenhum custo, margem ou lucro; rascunho sai com marca d'água |
| Depende de | `eng-erp-cadastro` (empresa, cliente, contatos, custo da hora) e `eng-erp-catalogo` (serviços) |
| Avisos que emite | auditoria de `orcamento` (`criar`, `editar`, `enviar`, `aceitar`, `recusar`, `revisar`, `arquivar`) |
