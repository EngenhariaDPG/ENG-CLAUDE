# Fase 8 — inspeção de equipamentos em obra, pelo celular

**Situação da fase:** feita (F8-R01 a F8-R10 em 26/11; F8-R11 a F8-R14 em 27/11)
**Início:** 0966608
**Versões:** Eng ERP 1.9.0 e Eng Campo 1.0.5 (o aplicativo de celular, para Android); depois Eng ERP 1.10.0 e Eng Campo 1.1.0 (F8-R11 a F8-R14)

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
5. O Eng Campo é só para Android nesta versão (o celular do Denys).

**Decisões do Denys (22/11):** o celular é Android; o aplicativo se chama Eng Campo; a periodicidade é livre; o aviso
padrão é 7 dias antes. O Denys pediu tudo o mais personalizável possível (F8-R09).

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| equipamento | A máquina da locadora que fica na obra (um elevador cremalheira, por exemplo). | máquina, ativo |
| obra | O lugar onde o equipamento está, com a construtora que alugou. | canteiro (como cadastro), local |
| construtora | A empresa da obra que alugou o equipamento da locadora. | locatária |
| inspeção | A visita periódica do RT a um equipamento, com checklist e fotos. | vistoria, visita técnica |
| liberação inicial | A data em que o RT libera o equipamento na obra. A periodicidade conta a partir dela. | instalação (para o prazo) |
| pendência | Um item não conforme que espera a correção. | problema, ocorrência |
| Eng Campo | O aplicativo do Eng ERP no celular Android do RT. | app de campo, PWA |

### F8-R01 — Equipamento e obra

**Situação:** aceito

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

**Situação:** aceito

**Requisito:** cada equipamento numa obra tem uma periodicidade de inspeção livre: "a cada N dias, semanas ou
meses". O RT escolhe a periodicidade e a data da liberação inicial. O ERP calcula a data da próxima inspeção.

**Como fazer:**
1. Dê a periodicidade por equipamento como um número e uma unidade: dias, semanas ou meses. O padrão é 1 mês.
2. Calcule a próxima inspeção a partir da liberação inicial e da última inspeção feita.
3. Pare o cálculo quando o equipamento sai da obra.

**Como conferir:** teste do ERP `[F8-R02]` com 7 dias, 2 semanas, 1 mês e a troca de obra.

### F8-R03 — Calendário das inspeções

**Situação:** aceito

**Requisito:** o ERP tem um calendário do mês com as inspeções. O Hoje e o sininho avisam as inspeções que vencem.

**Como fazer:**
1. Crie a tela do calendário com as inspeções de cada dia, agrupadas por obra.
2. Use as cinco cores de situação: vermelho para atrasada, amarelo para a semana, azul para depois, verde para feita.
3. Ponha no Hoje as inspeções atrasadas e as que vencem nos próximos 7 dias (o número muda no F8-R09).
4. Abra a ficha do equipamento com um clique na inspeção do calendário.

**Como conferir:** ponta a ponta `fase8.py` com o código `[F8-R03]`.

### F8-R04 — Checklist montado no celular

**Situação:** aceito

**Requisito:** o RT monta o checklist no celular, durante a inspeção. Cada equipamento guarda o checklist dele. A
inspeção seguinte começa com os mesmos itens.

**Como fazer:**
1. Dê no celular as ações de acrescentar, mudar, mudar de ordem e tirar um item.
2. Dê a cada item a resposta conforme, não conforme ou não se aplica, com uma observação.
3. Dê a cada item uma ou mais fotos da câmera do celular.
4. Guarde os itens no equipamento para a inspeção seguinte.

**Como conferir:** ponta a ponta `fase8.py` com o código `[F8-R04]`, numa tela do tamanho de um celular.

### F8-R05 — Pendências até a correção

**Situação:** aceito

**Requisito:** um item não conforme vira uma pendência do equipamento. A pendência volta em cada inspeção até o RT
marcar a correção.

**Como fazer:**
1. Crie a pendência quando o RT marca um item como não conforme.
2. Mostre as pendências abertas no começo da inspeção seguinte.
3. Dê ao RT as respostas "corrigido" e "ainda pendente", com uma foto nova.
4. Mostre na ficha do equipamento as pendências abertas e a data de cada uma.

**Como conferir:** teste do ERP `[F8-R05]` e ponta a ponta `fase8.py` com o código `[F8-R05]`.

### F8-R06 — Relatório em PDF no celular, um por equipamento

**Situação:** aceito

**Requisito:** no fim da inspeção, o celular gera um PDF do equipamento, sem internet. O RT manda o PDF à locadora
pelo próprio celular.

**Como fazer:**
1. Ponha no PDF a locadora, a obra, a construtora, o equipamento, a data e o RT com o CREA.
2. Ponha no PDF cada item do checklist com a resposta, a observação e as fotos.
3. Ponha no PDF as pendências novas, as corrigidas e as que continuam.
4. Abra o compartilhamento do celular com o PDF (e-mail ou WhatsApp, à escolha do RT).

**Como conferir:** ponta a ponta `fase8.py` com o código `[F8-R06]` que abre o PDF e confere as páginas.

### F8-R07 — Celular sem internet, com sincronia no Wi-Fi

**Situação:** aceito

**Requisito:** o Eng Campo funciona na obra sem internet. No Wi-Fi do escritório, ele troca os dados com o ERP do
computador.

**Como fazer:**
1. Instale o Eng Campo no celular Android pelo arquivo APK, sem loja de aplicativos.
2. Ligue o celular ao ERP uma vez, com um código QR que o ERP mostra.
3. Leve ao celular os equipamentos, as obras, os checklists e as pendências abertas.
4. Guarde no celular as inspeções, as fotos e os PDFs feitos sem internet.
5. Mande ao ERP as inspeções, as fotos e os PDFs quando o celular volta ao Wi-Fi.
6. Grave cada inspeção recebida no ERP com a auditoria, na mesma transação.

**Como conferir:** teste do ERP `[F8-R07]` da sincronia e ponta a ponta `fase8.py` com o celular sem rede.

### F8-R08 — A inspeção no ERP

**Situação:** aceito

**Requisito:** a inspeção sincronizada aparece na ficha do equipamento. O PDF fica nos documentos do cliente.

**Como fazer:**
1. Mostre na ficha do equipamento a lista das inspeções, com a data e a situação.
2. Guarde o PDF de cada inspeção nos documentos do cliente, ligado ao equipamento.
3. Abra o PDF e as fotos de uma inspeção na ficha do equipamento.

**Como conferir:** ponta a ponta `fase8.py` com o código `[F8-R08]`.

### F8-R09 — Personalização

**Situação:** aceito

**Requisito:** o RT muda nas Configurações o que cada empresa faz de um jeito diferente. O ERP não fixa os tipos de
equipamento, os campos, os checklists, o aviso nem o relatório.

**Como fazer:**
1. Dê os tipos de equipamento como uma lista que o RT edita (elevador cremalheira, balancim, grua).
2. Dê a cada tipo os campos próprios que o RT cria (texto, número, data ou escolha).
3. Dê a cada tipo um checklist modelo; a primeira inspeção de um equipamento começa por ele.
4. Guarde o checklist montado no celular como modelo do tipo, quando o RT pede.
5. Dê o número de dias do aviso, com 7 como padrão, e a periodicidade padrão de cada tipo.
6. Dê o logotipo, o título e o texto de rodapé do relatório.

**Como conferir:** teste do ERP `[F8-R09]` e ponta a ponta `fase8.py` com o código `[F8-R09]`.

## Como o Eng Campo é feito (para quem implementa)

O Eng Campo usa o mesmo código das telas (Svelte) e o Tauri 2 para Android. O Tauri 2 gera um APK com o banco no
próprio celular. A sincronia usa a rede do escritório, com a chave do código QR.

A compilação para Android precisa do Android SDK e do NDK no ambiente de build. A chave de assinatura do APK fica
fora do repositório, como a chave dos complementos.

### F8-R10 — Calendário no estilo do Mitra (adição posterior)

**Situação:** aceito

**Requisito:** o calendário das inspeções ganha as vistas e o jeito de usar do Mitra (github.com/a11delavar/mitra).
O Denys pediu isso em 25/11, para depois do calendário do F8-R03.

**Decisão do Denys (25/11):** o código do Mitra pode entrar no Eng ERP. A licença dele é AGPL-3.0, e o Denys vende
outro produto, não o Eng ERP.

**Como fazer:**
1. Use as vistas do Mitra: semana, mês, ano e tabela.
2. Ponha as inspeções e as tarefas na mesma vista, como o Mitra faz.
3. Guarde o aviso da licença AGPL-3.0 e o nome do Mitra nos arquivos que vierem dele.
4. Dê ao ERP um endereço de calendário (iCalendar) com as inspeções, para outros calendários lerem.

**Como conferir:** ponta a ponta `fase8.py` com o código `[F8-R10]`.

## Mais autonomia no celular (pedido do Denys em 27/11)

**Pedido do Denys (27/11):** "tenho que ter como add equipamentos por lá também, e obras também". O Denys está na
rua, longe do computador, e precisa registrar uma obra antes da visita. Depois, o ERP importa o que veio do celular.

Ele pediu também um arquivo por equipamento: "a ART de instalação, o livro, o manual".

**Decisões do Denys (27/11):**
1. O ERP mostra o que veio do celular antes de gravar. O Denys confirma cada coisa.
2. O dono do equipamento novo é um cliente do ERP ou um cliente novo, com o nome digitado.
3. O RT libera e inspeciona o equipamento novo na mesma visita, antes da importação.
4. O celular também muda o equipamento de obra, marca a saída e corrige a obra e o equipamento.

**Versões:** Eng ERP 1.10.0 e Eng Campo 1.1.0.

### F8-R11 — Obra e equipamento novos no celular

**Situação:** aceito

**Requisito:** o RT cria no Eng Campo uma obra e um equipamento, sem internet. Ele libera e inspeciona o equipamento
novo na mesma visita.

**Como fazer:**
1. Leve ao celular os clientes, os tipos de equipamento e as obras do ERP.
2. Crie a obra no celular: nome, endereço, cidade, UF, construtora e o contato.
3. Crie o equipamento no celular: cliente, tipo, identificação, fabricante, modelo, número de série e capacidade.
4. Aceite como dono um cliente do ERP ou o nome de um cliente novo.
5. Ponha o equipamento novo numa obra, com a liberação inicial e a periodicidade do tipo.
6. Faça a inspeção do equipamento novo com o checklist modelo do tipo, e gere o PDF.
7. Marque na lista do celular o que ainda não foi para o ERP.

**Como conferir:** ponta a ponta `fase8.py` com o código `[F8-R11]`.

### F8-R12 — Mudanças no celular

**Situação:** aceito

**Requisito:** o RT muda no Eng Campo os equipamentos e as obras que vieram do ERP, sem internet.

**Como fazer:**
1. Leve um equipamento para outra obra, com a liberação inicial nova.
2. Marque a saída do equipamento da obra, com a data.
3. Corrija a ficha da obra: endereço, construtora e o contato.
4. Corrija a ficha do equipamento: fabricante, modelo, número de série e capacidade.
5. Mostre no celular a ficha já com a mudança, antes da importação.

**Como conferir:** ponta a ponta `fase8.py` com o código `[F8-R12]`.

### F8-R13 — Importação no ERP

**Situação:** aceito

**Requisito:** o ERP recebe na sincronia o que o celular criou ou mudou. O ERP só grava depois que o RT confirma.

**Como fazer:**
1. Guarde no ERP as mudanças do celular na lista "Vindos do celular", sem mudar as fichas.
2. Mostre para cada obra, equipamento ou cliente novo as fichas parecidas que já existem no ERP.
3. Dê para cada coisa nova duas escolhas: "Criar novo" ou "É o mesmo que" uma ficha parecida.
4. Grave cada mudança aceita com a auditoria, na mesma transação.
5. Grave a inspeção de um equipamento novo quando o RT aceita o equipamento.
6. Arquive a mudança recusada e as inspeções que dependem dela. Não apague nada.
7. Dê a ação "Aceitar tudo", na ordem: clientes, obras, equipamentos, idas para obra, saídas e correções.
8. Mostre no Hoje quantas mudanças esperam a importação.

**Como conferir:** teste do ERP `[F8-R13]` e ponta a ponta `fase8.py` com o código `[F8-R13]`.

### F8-R14 — Arquivos do equipamento

**Situação:** aceito

**Requisito:** cada equipamento tem os arquivos dele no ERP: a ART de instalação, o livro do equipamento, o manual e
outros. O RT vê esses arquivos no celular, sem internet.

**Como fazer:**
1. Anexe arquivos na ficha do equipamento, nos documentos do ERP, com o tipo e o título.
2. Dê os tipos "ART", "Livro do equipamento" e "Manual", e aceite um tipo escrito.
3. Leve ao celular uma cópia dos arquivos dos equipamentos que estão em obra.
4. Abra o arquivo no celular, sem internet.
5. Anexe no celular uma foto ou um arquivo ao equipamento; ele vai para a lista "Vindos do celular".

**Como conferir:** teste do ERP `[F8-R14]` e ponta a ponta `fase8.py` com o código `[F8-R14]`.
