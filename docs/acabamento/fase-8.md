# Fase 8 — inspeção de equipamentos em obra, pelo celular

**Situação da fase:** a fazer
**Versões:** as versões seguintes do Eng ERP, com o aplicativo de celular

**Objetivo:** o RT de uma locadora inspeciona os equipamentos alugados nas obras pelo celular, sem internet, e
manda o relatório em PDF para a locadora. O calendário mostra o prazo de cada inspeção.

**Exemplo que define a fase (Denys, 22/11):** o Denys é o RT de uma locadora de elevadores cremalheira. Os elevadores
ficam em obras de construtoras que alugaram da locadora.

O Denys inspeciona cada elevador na periodicidade combinada. Ele tira as fotos e monta o checklist no celular. No
fim, o celular gera um PDF por elevador para a locadora.

**Limites:**
1. A cobrança fica fora desta fase: o valor fixo do RT já está no contrato com a locadora.
2. Ninguém assina o relatório nesta versão.
3. O relatório vai só para a locadora (o cliente), não para a construtora.
4. Os dados ficam no computador e no celular do Denys, sem servidor na nuvem.

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| equipamento | A máquina da locadora que fica na obra (um elevador cremalheira, por exemplo). | máquina, ativo |
| obra | O lugar onde o equipamento está, com a construtora que alugou. | canteiro (como cadastro), local |
| construtora | A empresa da obra que alugou o equipamento da locadora. | locatária |
| inspeção | A visita periódica do RT a um equipamento, com checklist e fotos. | vistoria, visita técnica |
| liberação inicial | A data em que o RT libera o equipamento na obra. A periodicidade conta a partir dela. | instalação (para o prazo) |
| pendência | Um item não conforme que espera a correção. | problema, ocorrência |
| aplicativo de celular | O programa do Eng ERP no celular do RT. | app de campo, PWA |

### F8-R01 — Equipamento e obra

**Situação:** proposto

**Requisito:** o ERP tem o cadastro do equipamento e da obra. O equipamento pertence a um cliente (a locadora) e
está numa obra de cada vez, com o histórico das obras anteriores.

**Como fazer:**
1. Crie a ficha do equipamento: tipo, fabricante, modelo, número de série, capacidade e o cliente dono.
2. Crie a ficha da obra: nome, endereço, construtora e o contato no canteiro.
3. Ligue o equipamento à obra atual com a data da liberação inicial.
4. Guarde as obras anteriores do equipamento, com as datas de entrada e de saída.
5. Mostre os equipamentos na ficha do cliente e na ficha da obra.

**Como conferir:** teste do ERP `[F8-R01]` que cadastra um equipamento, muda a obra e lê o histórico.

### F8-R02 — Periodicidade a partir da liberação inicial

**Situação:** proposto

**Requisito:** cada equipamento numa obra tem uma periodicidade de inspeção. O RT escolhe a periodicidade e a data
da liberação inicial. O ERP calcula a data da próxima inspeção.

**Como fazer:**
1. Dê a escolha da periodicidade por equipamento: semanal, quinzenal ou mensal. O padrão é mensal.
2. Calcule a próxima inspeção a partir da liberação inicial e da última inspeção feita.
3. Pare o cálculo quando o equipamento sai da obra.

**Como conferir:** teste do ERP `[F8-R02]` com as três periodicidades e a troca de obra.

### F8-R03 — Calendário das inspeções

**Situação:** proposto

**Requisito:** o ERP tem um calendário do mês com as inspeções. O Hoje e o sininho avisam as inspeções que vencem.

**Como fazer:**
1. Crie a tela do calendário com as inspeções de cada dia, agrupadas por obra.
2. Use as cinco cores de situação: vermelho para atrasada, amarelo para a semana, azul para depois, verde para feita.
3. Ponha no Hoje as inspeções atrasadas e as que vencem em 7 dias.
4. Abra a ficha do equipamento com um clique na inspeção do calendário.

**Como conferir:** ponta a ponta `fase8.py` com o código `[F8-R03]`.

### F8-R04 — Checklist montado no celular

**Situação:** proposto

**Requisito:** o RT monta o checklist no celular, durante a inspeção. Cada equipamento guarda o checklist dele. A
inspeção seguinte começa com os mesmos itens.

**Como fazer:**
1. Dê no celular as ações de acrescentar, mudar, mudar de ordem e tirar um item.
2. Dê a cada item a resposta conforme, não conforme ou não se aplica, com uma observação.
3. Dê a cada item uma ou mais fotos da câmera do celular.
4. Guarde os itens no equipamento para a inspeção seguinte.

**Como conferir:** ponta a ponta `fase8.py` com o código `[F8-R04]`, numa tela do tamanho de um celular.

### F8-R05 — Pendências até a correção

**Situação:** proposto

**Requisito:** um item não conforme vira uma pendência do equipamento. A pendência volta em cada inspeção até o RT
marcar a correção.

**Como fazer:**
1. Crie a pendência quando o RT marca um item como não conforme.
2. Mostre as pendências abertas no começo da inspeção seguinte.
3. Dê ao RT as respostas "corrigido" e "ainda pendente", com uma foto nova.
4. Mostre na ficha do equipamento as pendências abertas e a data de cada uma.

**Como conferir:** teste do ERP `[F8-R05]` e ponta a ponta `fase8.py` com o código `[F8-R05]`.

### F8-R06 — Relatório em PDF no celular, um por equipamento

**Situação:** proposto

**Requisito:** no fim da inspeção, o celular gera um PDF do equipamento, sem internet. O RT manda o PDF à locadora
pelo próprio celular.

**Como fazer:**
1. Ponha no PDF a locadora, a obra, a construtora, o equipamento, a data e o RT com o CREA.
2. Ponha no PDF cada item do checklist com a resposta, a observação e as fotos.
3. Ponha no PDF as pendências novas, as corrigidas e as que continuam.
4. Abra o compartilhamento do celular com o PDF (e-mail ou WhatsApp, à escolha do RT).

**Como conferir:** ponta a ponta `fase8.py` com o código `[F8-R06]` que abre o PDF e confere as páginas.

### F8-R07 — Celular sem internet, com sincronia no Wi-Fi

**Situação:** proposto

**Requisito:** o aplicativo de celular funciona na obra sem internet. No Wi-Fi do escritório, ele troca os dados com
o ERP do computador.

**Como fazer:**
1. Ligue o celular ao ERP uma vez, com um código QR que o ERP mostra.
2. Leve ao celular os equipamentos, as obras, os checklists e as pendências abertas.
3. Guarde no celular as inspeções, as fotos e os PDFs feitos sem internet.
4. Mande ao ERP as inspeções, as fotos e os PDFs quando o celular volta ao Wi-Fi.
5. Grave cada inspeção recebida no ERP com a auditoria, na mesma transação.

**Como conferir:** teste do ERP `[F8-R07]` da sincronia e ponta a ponta `fase8.py` com o celular sem rede.

### F8-R08 — A inspeção no ERP

**Situação:** proposto

**Requisito:** a inspeção sincronizada aparece na ficha do equipamento. O PDF fica nos documentos do cliente.

**Como fazer:**
1. Mostre na ficha do equipamento a lista das inspeções, com a data e a situação.
2. Guarde o PDF de cada inspeção nos documentos do cliente, ligado ao equipamento.
3. Abra o PDF e as fotos de uma inspeção na ficha do equipamento.

**Como conferir:** ponta a ponta `fase8.py` com o código `[F8-R08]`.

## Perguntas abertas (antes de aceitar os requisitos)

1. O celular do Denys é Android ou iPhone? A resposta muda o jeito de fazer o aplicativo de celular.
2. A periodicidade é semanal ou mensal? O F8-R02 deixa as duas (e a quinzenal) à escolha.
3. O aviso de 7 dias antes da inspeção serve (F8-R03)?
4. O nome do aplicativo de celular: "Eng ERP Campo"?
