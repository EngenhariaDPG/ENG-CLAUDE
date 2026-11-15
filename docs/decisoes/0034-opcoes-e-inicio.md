# ADR 0034 — Opções na mesma proposta e checklist de início (2.31)

**Estado:** aceita (06/11/2026). Pilar E do documento "Eng como apoiador de vendas" (ADR 0029).

**Contexto.** O documento de estratégia deixou para depois duas peças da proposta e do fechamento: oferecer opções lado
a lado (básica, completa), usando os pacotes que o catálogo já tem, e organizar o que falta para começar depois do
aceite (sinal, ART, dados da nota, data de início). A ADR 0025 tirou a execução do Eng; o checklist é a passagem da
venda, não o controle da obra.

**Decisão.**

1. **Opções** (`proposta.opcoes` JSONB, migração 0021): duas ou três, com nome, o que muda e uma recomendada (sem
   nenhuma marcada, a primeira). O número da opção é a posição na lista.
2. **Cada item** é comum (`proposta_item.opcao` vazio) ou de uma opção (1 a 3). Tirar uma opção devolve os itens dela
   para "todas".
3. **O total da proposta é o da recomendada** (comuns + itens dela − desconto): é o que vai para o funil, a composição
   do preço e o aviso de margem. O desconto vale para todas e não passa da menor soma. Cada opção mostra o seu total.
4. **Montar pelos pacotes**: cada pacote do serviço vira uma opção com um item (até três; a segunda fica recomendada);
   o item comum do serviço e os itens de opções anteriores são arquivados.
5. **Enviar** exige ao menos um item em cada opção. **A revisão** copia as opções e a opção de cada item.
6. **Aceite**: com opções, escolher a opção é obrigatório (`proposta.aceite_opcao`); o valor fechado padrão é o total
   dela e a carteira recebe só os itens comuns e os da escolhida. O documento aceito diz a opção escolhida, e as
   parcelas passam a ser do valor fechado.
7. **Checklist de início** (`proposta.inicio` JSONB): nasce no aceite com os passos padrão (sinal pela primeira
   parcela do valor fechado, dados da nota, ART, data de início e, sem comprovante nem aceite por e-mail ou WhatsApp, o
   aceite por escrito). Cada passo tem texto, feito, observação e, quando depende do cliente, como pedir a ele.
   Gravar é auditado; só na proposta aceita. Propostas aceitas antes mostram os passos padrão até serem salvos.
8. **Agenda**: a varredura cria `inicio_venda` ("Preparar o início") para as propostas aceitas nos últimos 60 dias com
   passo aberto; a mensagem pronta lê o checklist na hora e pede só o que depende do cliente. A tarefa fecha sozinha
   quando tudo estiver feito.

**Consequências.** Dá para mandar "básica × completa" numa proposta só e fechar pela opção escolhida, sem gerar
revisão. Fica de fora (depende do endereço na internet, ainda em decisão): o cliente escolher e aceitar sozinho.
