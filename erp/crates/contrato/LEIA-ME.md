# Contrato (Eng ERP)

O orçamento aceito vira contrato; o contrato gera as parcelas previstas (o que o cliente deve pagar e quando) e,
depois de ativo, muda só por alteração registrada.

| O quê | Onde |
| --- | --- |
| Área no banco | `contrato` |
| Tabelas | `contrato` (escopo, plano de pagamento e retenções em JSONB), `parcela` (as previstas e as canceladas), `alteracao` (aditivos, reajustes e renovações, com o antes e o depois) |
| Comandos | `contrato_listar`, `contrato_painel`, `contrato_ver`, `contrato_novo`, `contrato_do_orcamento`, `contrato_salvar`, `contrato_previa`, `contrato_ativar`, `contrato_arquivar`, `contrato_aditivo`, `contrato_reajustar`, `contrato_renovar`, `contrato_terminar`, `contrato_documento` |
| Tipos | **avulso** (o pagamento é uma lista de parcelas: entrada, na entrega…) e **recorrente** (um valor por período — mensal, trimestral… — durante a vigência, mais cobranças únicas se houver) |
| Status | `src/alteracao.rs` (`permite`): rascunho (edita, ativa, descarta) → ativo (aditivo, reajuste, renovação, encerrar) → encerrado ou cancelado (não mudam) |
| Regras para gravar | `src/modelo.rs` (`conferir`): cliente, título e início; recorrente com fim, valor e período de 1 a 12 meses; avulso com pelo menos uma parcela; vencimento dia 1–31; retenções abaixo de 50 %; data-base do reajuste um ano após o início |
| Parcelas | `src/parcelas.rs`: competências numa grade fixa a partir do mês do início (pedaço de mês conta como mês); vencimento no dia combinado do mês seguinte ao período (ou do mesmo mês); o que cada mudança faz com elas (`ao_terminar`, `fora_da_vigencia`, `do_periodo_desde`) |
| Do orçamento | `src/origem.rs`: escopo da opção aceita; sem item recorrente = avulso de parcela única; com recorrente = valor do mês somado (quantidade em "mês"/"visita" é duração), vigência pela quantidade de meses (ou 12), itens não recorrentes como cobrança única |
| Mudanças | `src/mudancas.rs`: aditivo (valor do período a partir de um mês, valor a mais numa parcela própria, fim novo que gera ou cancela parcelas, escopo novo), reajuste (% sobre as previstas desde a data-base; a data-base anda um ano), renovação (período novo, com reajuste junto se pedir), encerrar ou cancelar (as que sobram são canceladas; no encerramento, a "na entrega" passa a vencer no dia) |
| Documento | `src/documento.rs`: o contrato de prestação de serviços (partes, objeto, vigência, preço e pagamento, reajuste, obrigações, rescisão, foro) e o termo de cada alteração, em A4 para imprimir ou salvar em PDF; nunca mostra custo. É um modelo de referência: a tela lembra de conferir com o advogado |
| Depende de | `eng-erp-cadastro` (empresa, cliente, contatos), `eng-erp-catalogo` (documentos do serviço) e `eng-erp-orcamento` (o orçamento aceito, o estilo dos documentos) |
| Avisos que emite | auditoria de `contrato` (`criar`, `editar`, `ativar`, `arquivar`, `aditivo`, `reajustar`, `renovar`, `encerrar`, `cancelar`) |
| Para depois | as OS do período (0.5) saem dos itens recorrentes; o Financeiro (0.6) fatura e dá baixa nas parcelas previstas; o código CTR-ano-nº não muda (Eng Comercial e Eng Projetos guardam ele) |
