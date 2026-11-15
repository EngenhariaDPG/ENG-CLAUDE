# ADR 0017 — Proposta técnica e comercial, aceite, parcelas e aditivos (2.9)

**Estado:** aceita (17/10/2026), implementada na 2.9.0 (não validada no Windows real).

**Contexto.** O Denys: "a proposta comercial/técnica é algo muito presente na rotina do engenheiro, e é um momento em
que o valor contratado pode mudar". E, sobre o modelo: "não pode ser um só tipo de proposta, isso tem que ser
totalmente editável, a forma de cobrança é muito variável, e o cliente nem sempre manda um documento; na maioria das
vezes a demanda vem no WhatsApp ou depois de uma visita ou reunião — o que formaliza é a minha proposta".
Até a 2.8 a proposta era uma lista de itens com condições, e "Aceita" copiava o valor para o projeto.

**Decisões.**

1. **A proposta é o documento que formaliza a demanda.** Ela guarda de onde a demanda veio (canal — WhatsApp,
   visita, reunião, ligação, e-mail, indicação —, a data e o pedido nas palavras do cliente), porque quase nunca há um
   documento do cliente.
2. **Texto em seções livres** (`crm.proposta.secoes`, JSONB): título + texto, quantas quiser, na ordem que quiser.
   A proposta nova vem do **modelo** padrão (objeto, escopo, fora do escopo, premissas, entregáveis, prazo,
   responsabilidades do contratante, validade); o engenheiro cria os seus modelos (`crm.modelo_proposta`) a partir de
   qualquer proposta ("Salvar como modelo") e aplica em outra ("Aplicar modelo").
3. **Cobrança livre**: parcelas (`crm.proposta.parcelas`, JSONB) com descrição, quando (texto livre: "na assinatura",
   "30 dias após a entrega do executivo") e % do total **ou** valor em R$; a última parcela em % leva o arredondamento.
   Mais desconto (R$) e "valor global" (o documento não mostra o preço de cada item).
4. **Composição do preço** (`precificacao.rs`): horas por etapa × custo da hora + despesas, com impostos e margem
   sobre o preço — dá o preço sugerido e a margem real do preço pedido. Fica só no Eng (não sai no documento).
5. **Negociação registrada**: cada revisão guarda o motivo (desconto, escopo, prazo, forma de pagamento, correção) e
   uma nota; a nova revisão copia o documento inteiro.
6. **Aceite como fato registrado**: canal (WhatsApp, e-mail, de boca, assinatura, pedido de compra, contrato), data,
   quem aceitou, referência (nº do pedido), **valor fechado** (quando negociado abaixo do proposto), observação e o
   comprovante no cofre. O projeto nasce com o valor fechado, guarda o original (`valor_original`) e recebe as
   **parcelas combinadas** (`projetos.parcela_combinada`) em R$.
7. **Faturar por parcela**: "Faturar" numa parcela combinada gera o título a receber amarrado a ela
   (`titulo_id`); a parcela faturada não muda nem é arquivada. Faturar avulso continua possível.
8. **Aditivos** (`projetos.aditivo`): acréscimo, supressão, prazo e reajuste, numerados por projeto; rascunho →
   enviado → aprovado/recusado (rascunho pode ir direto a aprovado: muitos são aceitos na conversa). **O contratado
   só muda na aprovação**, com canal e data; acréscimo/reajuste aprovado vira parcela "Aditivo NN — título";
   supressão não pode levar o contratado abaixo do já faturado. Aditivo aprovado não é arquivado (é histórico do
   contrato; corrija com outro aditivo). "Termo aditivo" imprime o documento para o cliente.
9. Tudo pelo núcleo (`proposta.rs`, `aditivos.rs`), com auditoria; nada é apagado.

**Consequências.** O preço que o cliente vê e o que o projeto fatura passam a ter a mesma origem (proposta aceita →
parcelas → títulos), e cada mudança de valor tem um registro (revisão com motivo, aceite, aditivo). Propostas antigas
continuam abrindo: sem seções, o documento mostra as condições como antes.

**2.11 — Proposta ganha → projeto.** O Denys: "propostas ganhas têm que virar alguma coisa (tem que abrir um wizard
para criar um projeto no Eng Técnico)". O aceite virou um assistente em etapas (aceite, projeto, fases e horas, parcelas,
primeiros passos, conferir) que manda tudo numa chamada só (`proposta_aceitar` com o plano): título e serviços do
projeto, fases com previsão e horas (a soma vira as horas previstas), parcelas que precisam fechar o valor fechado, a
primeira OS e o cronograma. As fases não levam valor no assistente, para não faturar duas vezes (quem fatura são as
parcelas). "Ganha" no funil e na oportunidade abre o mesmo assistente com a proposta enviada.

