# Catálogo (Eng ERP)

Os serviços que a empresa vende sempre (PMOC mensal, laudo NR-13, linha de vida, plano de rigging…), cada um com o
checklist da execução, os documentos que gera ou exige e a composição padrão de custo. O orçamento (0.3) começa daqui;
a ordem de serviço (0.5) traz o checklist daqui.

| O quê | Onde |
| --- | --- |
| Área no banco | `catalogo` |
| Tabelas | `servico` (checklist, documentos e composição em JSONB: só existem dentro do serviço) |
| Comandos | `servico_listar`, `servico_ver`, `servico_salvar`, `servico_arquivar`, `servico_custo`, `servico_modelos` |
| Regras | `src/servico/modelo.rs` (`conferir`): código, recorrência, validade, checklist, composição |
| Conta do custo | `src/servico/custo.rs` (`calcular`): horas × custo da hora (do Cadastro), demais itens × custo, margem sobre o preço base |
| Modelos prontos | `src/servico/modelos.rs`: pontos de partida para ajustar, nunca gravados sozinhos |
| Depende de | `eng-erp-cadastro` (o valor de cada custo da hora) |
| Avisos que emite | a auditoria de `servico` (`criar`, `editar`, `arquivar`, `desarquivar`) |
