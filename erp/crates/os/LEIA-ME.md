# Ordens de serviço (Eng ERP)

A execução de cada serviço no cliente, do agendamento ao relatório.

| O quê | Onde |
| --- | --- |
| Área no banco | `os` |
| Tabelas | `ordem` (checklist, horas, materiais, fotos e não conformidades em JSONB; as fotos em si ficam no cofre de arquivos) |
| Comandos | `os_listar`, `os_painel`, `os_ver`, `os_nova`, `os_do_contrato`, `os_do_orcamento`, `os_checklist_do_servico`, `os_salvar`, `os_iniciar`, `os_reabrir`, `os_concluir`, `os_cancelar`, `os_gerar`, `os_relatorio`, `os_foto_anexar`, `os_foto` |
| Origens | **contrato** (gerada pelo cronograma do recorrente), **orçamento** (o aceito sem contrato, com o valor a faturar) e **avulsa** (chamado do cliente, ou uma OS a mais de um contrato) |
| Status | `src/modelo.rs` (`permite`): aberta → em execução → concluída (a concluída pode ser reaberta); aberta ou em execução → cancelada (com motivo) |
| Regras para gravar | `src/modelo.rs` (`conferir`): cliente e título; hora HH:MM; linhas vazias saem; horas de 0 a 24 com quem; material com quantidade e custo não negativo |
| Concluir | `src/modelo.rs` (`pendencias`, `conferir_conclusao`): o checklist obrigatório marcado e o relato escrito; a data não é futura |
| Cronograma | `src/agenda.rs`: um por serviço recorrente do contrato a cada `periodicidade_meses` (vazio = todo mês), da competência do início, no dia do início (fim de semana vai para segunda); `src/geracao.rs` (`gerar`) grava até 30 dias à frente a partir do mês da ativação, uma vez só por serviço e competência (a cancelada não volta), e cancela as abertas de contrato que terminou. Roda uma vez por dia com o programa aberto, pelo botão "Gerar as do período" e depois de ativar ou mudar um contrato |
| Custo | `src/modelo.rs` (`custo`): horas × valor da hora congelado no dia + materiais; só para você |
| Fotos | `src/fotos.rs`: a tela reduz (1.600 px, JPEG) e manda em base64; o arquivo vai para o cofre (uma cópia por conteúdo, entra no backup) e a OS guarda o SHA-256, a extensão e a legenda |
| Relatório | `src/relatorio.rs`: A4 para imprimir ou salvar em PDF — pedido, checklist com a situação, o que foi feito, não conformidades com a recomendação, materiais (sem custo), horas, fotos e as assinaturas (quem executou e quem recebeu); rascunho até concluir |
| Depende de | `eng-erp-cadastro` (cliente, custo da hora, empresa), `eng-erp-catalogo` (checklist), `eng-erp-orcamento` (o aceito, o estilo dos documentos) e `eng-erp-contrato` (contratos e a grade de competências) |
| Avisos que emite | auditoria de `os` (`criar`, `gerar`, `editar`, `foto`, `iniciar`, `concluir`, `reabrir`, `cancelar`) |
| Para depois | o Financeiro (0.6) fatura as concluídas com valor a faturar; o código OS-ano-nº não muda (Eng Comercial e Eng Projetos guardam ele) |
