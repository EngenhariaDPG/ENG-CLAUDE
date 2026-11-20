# Fase 5 — Eng ERP 1.6 e Eng CRM 2.44: um dono para cada coisa

**Situação da fase:** feita
**Início:** 6de9644
**Entrega:** 20/11/2026, com o ponta a ponta `tools/ponta_a_ponta/fase5.py`
**Versões:** Eng ERP 1.6.0 e Eng CRM 2.44.0

**Objetivo:** com os dois programas instalados, cada informação é editada num lugar só. O outro programa mostra a
informação e leva até o dono. O Denys decidiu em 16/11 que o ERP é o dono do catálogo e do preço.

**Limites:** esta fase muda a ligação entre os dois programas. Com o ERP desligado, o CRM continua dono de tudo,
como hoje.

### F5-R01 — Juntar os dois catálogos

**Situação:** aceito

**Requisito:** uma tela de conferência junta o catálogo do CRM com o do ERP. O Denys confirma cada par. O serviço do
CRM fica arquivado. Nada é apagado.

**Como fazer:**
1. Case os serviços pelo nome normalizado.
2. Mostre os pares e os serviços sem par.
3. Grave a ligação de cada par só depois da confirmação.
4. Arquive o serviço do CRM e guarde a ligação dele com o do ERP.

**Como conferir:** teste do servidor `[F5-R01]` nos dois programas e o ponta a ponta `fase5.py`.

### F5-R02 — O CRM recebe o catálogo do ERP

**Situação:** aceito

**Requisito:** o CRM recebe o catálogo do ERP pela integração. O CRM mostra o catálogo só para ler, com o botão
"Editar no Eng ERP".

**Como fazer:**
1. Crie a versão 2 da rota da integração para o catálogo.
2. Atualize o catálogo do CRM a cada sincronia.
3. Desligue a edição do catálogo no CRM quando o ERP está ligado.

**Como conferir:** teste da integração `[F5-R02]` nos dois sentidos.

### F5-R03 — As obrigações apontam para o catálogo do ERP

**Situação:** aceito

**Requisito:** as obrigações por atividade (NR por CNAE) continuam no CRM. Cada obrigação aponta para o serviço do
catálogo do ERP.

**Como fazer:**
1. Troque a ligação da obrigação para o código do serviço do ERP.
2. Mantenha a ligação antiga para o CRM sem o ERP.

**Como conferir:** teste do servidor `[F5-R03]`.

### F5-R04 — O preço é feito no ERP

**Situação:** aceito

**Requisito:** com o ERP ligado, "Orçar no Eng ERP" é o único caminho de preço. A proposta do CRM mostra o valor e a
situação do orçamento do ERP.

**Como fazer:**
1. Esconda a composição de preço da proposta do CRM quando o ERP está ligado.
2. Mostre o valor e a situação que vêm do orçamento do ERP.

**Como conferir:** teste da integração `[F5-R04]` e o ponta a ponta `fase5.py`.

### F5-R05 — A carteira mostra os contratos do ERP

**Situação:** aceito

**Requisito:** a carteira do CRM mostra os contratos ativos do ERP, só para ler.

**Como fazer:**
1. Leia os contratos ativos do ERP pela integração.
2. Mostre os contratos na carteira com o link "Abrir no Eng ERP".

**Como conferir:** teste da integração `[F5-R05]`.

### F5-R06 — Os dados da empresa passam sozinhos

**Situação:** aceito

**Requisito:** os dados da empresa passam do CRM para o ERP a cada sincronia. O botão "Trazer do Eng CRM" sai.

**Como fazer:**
1. Leia `/integracao/v1/escritorio` em cada sincronia do ERP.
2. Grave os dados no ERP com auditoria, só quando mudaram.

**Como conferir:** teste da integração `[F5-R06]`.

### F5-R07 — Atalho de uma ficha para a outra

**Situação:** aceito

**Requisito:** a ficha do cliente de cada programa tem o atalho para a ficha do mesmo cliente no outro programa.

**Como fazer:**
1. Use o vínculo de cliente que a integração já tem.
2. Mostre "Abrir no Eng CRM" ou "Abrir no Eng ERP" no menu de ações.

**Como conferir:** ponta a ponta `fase5.py` com o código `[F5-R07]`.

### F5-R08 — O CRM sem o ERP continua igual

**Situação:** aceito

**Requisito:** com o ERP desligado, o CRM edita o catálogo, faz o preço e mostra a carteira dele, como hoje.

**Como fazer:**
1. Teste cada requisito desta fase também com a integração desligada.

**Como conferir:** teste do servidor `[F5-R08]` com a integração desligada.
