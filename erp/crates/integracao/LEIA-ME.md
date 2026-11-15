# Integração com o Eng CRM (Eng ERP)

A conversa com o Eng CRM (o antigo Eng Comercial) pelo contrato v1 (`docs/integracao/eng-erp-v1.md`, ADR 0043).
O ERP é quem chama: a cada minuto, com a integração ligada, e pelo botão "Conversar agora".

| O quê | Onde |
| --- | --- |
| Área no banco | `integracao` |
| Tabelas | `conexao` (uma linha: endereço, chave, ligada, até onde leu, carga e Gestão feitos, último erro), `vinculo` (o id no Eng CRM ↔ o id no ERP, por tipo: `cliente`, `servico`, `oportunidade_orcamento`, `oportunidade_contrato`, `oportunidade_os`, `legado_contrato`, `legado_titulo`), `entrada` (a caixa de entrada: `venda`, `perda`, `orcar`, uma por oportunidade e tipo), `saida` (a fila dos avisos de volta) |
| Comandos | `integracao_ver`, `integracao_salvar`, `integracao_criar_contrato`, `integracao_criar_os`, `integracao_criar_orcamento`, `integracao_descartar`, `integracao_reenviar`; no núcleo, `crm_conversar` e `crm_importar_legado` (falam com o Financeiro) |
| Conexão | `src/modelo.rs` (`conferir_conexao`): põe `http://` se faltar, tira a `/` do fim, pede a chave para ligar; `src/servico.rs` (`salvar`): chave vazia mantém a gravada; ligar testa o `/info` antes |
| Cliente HTTP | `src/cliente.rs`: `Authorization: Bearer`, 30 s, mensagens de erro em português (porta fechada, chave errada, versão do contrato) |
| Uma conversa | `src/sincronia.rs` (`conversar`): confere a versão do contrato; a carga inicial na primeira vez (clientes cliente/fornecedor e serviços; um com dado ruim não para o resto); até 20 páginas de avisos e o `confirmar`; gera e manda os avisos de volta |
| Entrada | `src/entrada.rs`: cliente pelo vínculo ou CNPJ (campos que só o ERP tem ficam), serviço, venda (a de oportunidade orçada aqui se resolve como `ja_orcado`), perda, orçar |
| Ações (clique) | `src/acoes.rs`: venda → contrato rascunho (`modelo::contrato_da_venda`: recorrente = valor mensal por 12 meses a partir do mês seguinte; avulso = parcela em 30 dias) ou OS (`os_da_venda`); orçar → orçamento rascunho com o serviço do catálogo; descartar/ciente |
| Avisos de volta | `src/saida.rs`: só dos clientes ligados; `proposta` (segue as revisões), `contrato`, `os`, `fatura` (atrasada; paga só depois de atrasar), cada um com id que não se repete |
| Eng Gestão | `src/legado.rs`: contrato ativo que não acaba antes do mês que vem → contrato rascunho a partir do mês que vem (dia 1–28, índice de reajuste pelo nome); conta em aberto → título do Financeiro; ligado ao de origem, não repete |
| Depende de | `eng-erp-cadastro`, `eng-erp-catalogo`, `eng-erp-orcamento`, `eng-erp-contrato`, `eng-erp-os`, `eng-erp-complemento` (a chave da parcela e a situação dela) e `eng-protocolo` (os tipos do contrato v1) |
| Avisos que emite | auditoria de `integracao` (`conexao`, `vincular`, `receber`, `resolver`, `reenviar`) |
| Testes | `src/modelo.rs`, `src/legado.rs` e `erp/crates/nucleo/tests/crm.rs` (um Eng CRM simulado pela rede) |
