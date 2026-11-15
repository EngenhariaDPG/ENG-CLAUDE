# ADR 0032 — Qualificação, roteiro da visita, objeções e margem mínima (2.29)

**Estado:** aceita (06/11/2026). Fase 3 do Eng como apoiador de vendas (ADR 0029).

**Contexto.** Com mais contatos entrando (carteira e entradas), pesa mais filtrar quem vale proposta e acertar o
escopo na visita do que achar empresa. Até a 2.28 a oportunidade tinha estágios (prospecção, qualificação, visita,
proposta, negociação), mas nada do que se descobre em cada um ficava guardado; o checklist de cada serviço no catálogo
não era usado; a composição do preço avisava só do prejuízo e da margem desejada da própria proposta.

**Decisão.**

1. **Tabela `crm.qualificacao`** (migração 0019), uma por oportunidade: por que compra agora (obrigação legal,
   fiscalização, acidente, cliente exige, seguradora, licitação, melhoria), o detalhe, até quando precisa, quem decide
   e se já falou com ele, verba (tem, precisa aprovar, não tem, não sabe), concorrentes, tamanho, data e resumo da
   visita técnica, o roteiro e as objeções. Toda gravação auditada.
2. **Nota de 0 a 100**, sem IA: motivo, prazo, ter falado com quem decide e verba aprovada valem 25 cada; a tela diz o
   que falta saber.
3. **Roteiro da visita técnica** = o checklist do serviço no catálogo (`checklist_padrao`), marcado na visita com as
   medidas e quantidades de cada item; dá para acrescentar itens na oportunidade.
4. **Objeções**: oito tipos (preço, prazo, já tem fornecedor, não é prioridade, sem verba, precisa de aprovação, não
   conhece o escritório, outra) com a resposta sugerida (texto fixo, consultivo). Registrar a objeção guarda na ficha
   e na história da empresa — é o que mostra, com o tempo, o que mais trava as vendas.
5. **Margem mínima do escritório** (Configurações → Comercial, padrão 15% do preço): a composição do preço avisa
   quando a proposta fica abaixo, com a sugestão de tirar escopo ou dividir em etapas antes de baixar o preço. Não
   bloqueia o envio.
6. Ficam para depois: opções (básica/completa) na mesma proposta e o checklist de início depois do aceite
   (documentos do catálogo).

**Consequências.** O número da fase é a taxa de propostas que viram venda; as objeções registradas dizem por que as
outras não viraram.
