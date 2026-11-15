# ADR 0029 — O Eng apoia a venda inteira, não só a pesquisa (2.26 em diante)

**Estado:** aceita (06/11/2026). Abre mais uma exceção à ADR 0022 ("até a 3.0 só correções").

**Contexto.** Depois da 2.25 o Denys pediu para parar e entender as etapas da venda antes de seguir: o Eng virou um bom
apoio de *pesquisa comercial*, mas a venda de serviço de engenharia tem dez etapas (mercado e oferta, prospecção ativa,
atração, indicação e parceria, licitações, qualificação, diagnóstico e visita, proposta e negociação, fechamento,
pós-venda e recorrência) e a gestão por cima delas. O documento *Eng como apoiador de vendas: etapas, situação atual e
estratégia* mostrou que o Eng cobre bem três etapas (1, 2 e 8), em parte três (6, 7 e 9) e quase nada de quatro (3, 4, 5
e 10), e propôs quatro fases, uma por versão: carteira e recorrência, atração (inbound), qualificação e proposta,
parcerias e licitações — com a pesquisa comercial e a gestão por canal andando junto. O Denys respondeu "implemente
essas evoluções" e pediu, antes, mais filtros e trabalho em lote na campanha.

**Decisão.**

1. As fases do documento entram como funções novas, uma por versão, na ordem combinada; a pesquisa comercial continua
   recebendo melhorias em paralelo. Tudo continua com as regras da 3.0 (tamanho de arquivo e função, SQL só no
   repositório, auditoria, nada apagado, sem ciclo entre módulos) e com "tudo funciona à mão; a IA só sugere".
2. **2.26 — trabalho em lote na campanha.** A lista de leads ganha filtros (UF, cidade, porte, CNAE, nota, contato,
   site, Raio-X, necessidade, serviço indicado, resposta, último contato, idade da pesquisa, urgentes, tipo de erro) e
   seleção; a mesma ação vale para os selecionados ou para todos os do filtro (até 5.000 de uma vez): pesquisar de novo,
   gerar mensagens, aprovar, validar contatos, passar na frente da fila, registrar contato, descartar e exportar em
   CSV. Cada lead passa pela mesma função da ação feita um a um (transição validada, linha do tempo, auditoria); quem
   não pode receber a ação fica de fora com o motivo. Os erros da fila aparecem agrupados pelo motivo (o começo da
   mensagem sem endereços nem números), para repesquisar um grupo de uma vez.
3. O que depende de decisão do Denys e ainda não foi respondido fica de fora até ele decidir: endereço do Eng na
   internet (abertura da proposta e aceite online), automação de WhatsApp (continua só link) e juntar o Radar de
   Licitações separado.

**Consequências.** O ROADMAP ganha uma linha por fase. Cada fase mede um número (renovações no prazo, horas até
responder, propostas que viram venda, vendas por indicação) que a gestão mostra por canal.
