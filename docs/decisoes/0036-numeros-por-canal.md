# ADR 0036 — Números por canal, receita da carteira e satisfação (2.33)

**Estado:** aceita (06/11/2026). Pilares B e G do documento "Eng como apoiador de vendas" (ADR 0029).

**Contexto.** A revisão da semana mostrava as vendas por origem comercial (só quantidade e valor). Faltavam os números
de cada canal (conversão, ticket, tempo até fechar, custo), a parte da meta que cabe a cada um, a receita da carteira
separada da venda nova e o lado da satisfação (nota consolidada e depoimentos).

**Decisão.**

1. **Canal pela origem comercial**: campanha → prospecção ativa; cliente procurou → inbound; indicação e parceiro →
   indicação; licitação → licitações; renovação, cliente antigo e recorrente → carteira; o resto, outro. A regra
   existe em Rust (`canal_da_origem`) e em SQL (`SQL_CANAL`, mesma tabela).
2. **Números do canal** (`vendas::canais`, comando `vendas_canais`, 7 a 730 dias, padrão 90): contatos (leads
   contatados na ativa, entradas no inbound, oportunidades nos outros), oportunidades criadas, com proposta enviada,
   ganhas, perdidas, valor, ticket, conversão (ganhas ÷ fechadas), dias até fechar, custo (os custos lançados em
   Entradas, só no inbound) e custo por venda, parte do valor vendido.
3. **Revisão da semana**: os canais de 90 dias com a meta que falta repartida pela parte de cada canal; sugestões
   novas (anúncio que gastou sem vender; canal que mais vendeu). A previsão ganha as **renovações da carteira** (o
   que vence na janela, entregue ou em renovação), ao lado do funil (venda nova); a meta mostra o vendido que veio da
   carteira; a receita recorrente por mês aparece na previsão.
4. **Satisfação**: o resumo da carteira conta avaliações, promotores (9–10), detratores (0–6) e o NPS. Na avaliação,
   o cliente pode autorizar o uso do que disse como **depoimento** (`carteira_item.depoimento_autorizado`, migração
   0023; exige o texto). A carteira lista os depoimentos autorizados, com "Copiar". A mensagem de pós-entrega pergunta
   se pode usar o comentário.

**Consequências.** A pergunta "de onde vem o dinheiro e quanto custa" tem resposta por canal. Fica de fora: custo da
prospecção ativa (horas) e meta definida por canal à mão (hoje a meta é do mês, repartida pela participação).
