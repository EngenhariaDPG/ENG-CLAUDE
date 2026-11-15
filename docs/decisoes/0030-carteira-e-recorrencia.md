# ADR 0030 — Carteira: o que foi vendido, entrega, vencimento e pós-venda (2.27)

**Estado:** aceita (06/11/2026). Fase 1 do Eng como apoiador de vendas (ADR 0029).

**Contexto.** O dinheiro mais barato de um escritório de engenharia é o cliente que já comprou: laudo anual, inspeção
NR-13, PMOC e laudo de munck vencem e precisam ser refeitos, e quem gostou do serviço indica. Até a 2.26 o Eng parava
no aceite (ADR 0025: o aceite só fecha a venda) e não guardava o que foi vendido nem quando vence; a validade do
catálogo (`validade_meses`) e as regras da agenda (`renovacao_dias`, `indicacao_dias`, `relacionado_dias`) estavam sem
uso desde a 2.22.

**Decisão.**

1. **Tabela `crm.carteira_item`** (migração 0017): um item por item da venda (empresa, venda, proposta e item da
   proposta, serviço, descrição, valor, recorrente e valor mensal, validade em meses, entrega, vencimento, situação,
   renovação, motivo, avaliação 0–10, pedido de indicação). Nada é apagado (arquivar) e toda gravação é auditada.
2. **A venda entra sozinha.** O CRM avisa `OportunidadeGanha` quando a oportunidade vai para "ganha" (aceite da proposta
   ou o funil); a carteira reage (`carteira::ao_ganhar_oportunidade`, registrada em `core/reacoes`) e grava os itens da
   última proposta aceita — ou a própria oportunidade, sem proposta — com a validade e a recorrência do catálogo. O
   índice único (venda, item) impede repetir quando a mesma venda é reaberta e ganha de novo. As vendas ganhas antes da
   2.27 entram pela migração, "a entregar".
3. **Situações:** a entregar → entregue → em renovação → renovado; entregue ou em renovação → não renova (com motivo);
   renovação perdida ou "não renova" desfeito voltam para entregue. Marcar a entrega calcula o vencimento (entrega +
   validade); a data pode ser trocada à mão. Isto não é controle de execução (a ADR 0025 continua): só a data em que o
   serviço foi entregue.
4. **Renovação = oportunidade.** "Abrir renovação" cria a oportunidade no funil (origem `renovacao`, mesmo serviço,
   valor da última venda, próximo passo hoje) e liga ao item; quando ela é ganha, o item fica renovado e a venda nova
   entra na carteira.
5. **Agenda.** A varredura volta a usar as regras guardadas: `renovacao` 60 e 30 dias antes do vencimento (o passo
   mais recente), `pedir_indicacao` 7 dias depois da entrega (avaliação e indicação) e `proximo_servico` 30 dias depois
   da entrega para os serviços relacionados no catálogo que o cliente ainda não tem; cada tarefa tem a mensagem pronta
   e some sozinha quando a causa se resolve.
6. **Tela Carteira** (menu, Alt+6): números (clientes, a entregar, vencem em 90 dias, vencidos sem tratar, receita
   recorrente por mês, renovável em 12 meses, taxa de renovação dos últimos 12 meses, nota média), abas, seleção e lote
   (marcar entregue, abrir renovação, não renova, indicação pedida), edição do item com a avaliação (que entra na
   história da empresa) e a lista "para oferecer" com "Criar oportunidade" (origem cliente antigo). A ficha da empresa
   ganha a aba Carteira.

**Consequências.** A taxa de renovação e a receita recorrente passam a ser medidas; o funil mostra as renovações pela
origem. O número da fase (ADR 0029) é "renovações no prazo".
