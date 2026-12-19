# Manual do Eng (uma página por tela)

O Eng é o programa comercial do escritório: clientes, funil, propostas e prospecção (desde a 2.22 é só isso; ADR 0025).
O atalho "Eng" abre direto no Hoje.

**Primeira abertura** (2.46). Na primeira vez, um assistente pede os dados do escritório (com o CNPJ, "Buscar na
Receita" preenche o resto), os serviços do catálogo, o e-mail e a IA local; os dois últimos podem ficar para depois.
"Pular o assistente" fecha; ele volta em Configurações → Primeira abertura.

**Listas** (2.45). Toda lista tem a mesma cara do Eng ERP: o título e uma linha de explicação, a busca à esquerda,
os filtros ("Ver arquivadas"), a ação principal à direita e as abas com a contagem (por exemplo, nas Entradas: Todas ·
Sem resposta · Respondido · Virou oportunidade · Descartado). As situações usam as mesmas cinco cores nos dois
programas: cinza, azul, amarelo, vermelho e verde.

**Menu** (2.42; botão **Áreas** desde a 2.50). No topo, o botão **Áreas** abre todas as telas em blocos, de qualquer
tela; ao lado dele fica o nome da tela aberta. Esc ou um clique fora fecha. Os blocos seguem a ordem do dia de trabalho:

| Seção | O que tem |
| --- | --- |
| Hoje | o painel do dia, com a aba Agenda |
| Vender | Entradas (quem chegou), Funil, Propostas, Carteira |
| Clientes | Empresas (abas Lista e Mapa), Parceiros |
| Prospectar | Campanhas (abas Personas e Setores), Licitações, Obras do CNO, Setores da cidade, Base da Receita, Raio-X de negócios, E-mail |
| Resultados | meta do mês, revisão da semana, mercado e motivos de compra |

À direita da barra ficam a busca (Ctrl K), o Prumo (Ctrl J) e a engrenagem, que abre as **Configurações**: dados do
escritório, catálogo de serviços, obrigações por atividade, e-mail, mensagens, IA, integração com o Eng ERP, backup e o
resto do que se ajusta uma vez. Clique no grupo para abrir a lista; Esc fecha. Alt+0 a 9 e "/" continuam valendo
(Alt+2 abre a Agenda). Telas que servem a outra aparecem como abas no alto dela: Hoje · Agenda, Lista · Mapa,
Campanhas · Personas · Setores.

**Hoje (o painel).** Abre todo dia. Desde a 2.43, uma lista só, **Precisa de você**, a mais urgente no alto (ponto
vermelho: passou do prazo; amarelo: pede atenção; cinza: para saber): os retornos vencidos (uma linha por oportunidade),
os contatos sem resposta nas Entradas, os serviços vencidos da carteira, as propostas enviadas há 7 dias ou mais sem
retorno, as oportunidades sem próximo passo, as respostas de e-mail e as renovações dos próximos 90 dias. Cada linha
tem o botão da tela que resolve (as listas já abrem filtradas). Em cima, três números que abrem a lista deles (funil
aberto, contatos em 30 dias, clientes na carteira); à direita, a agenda de hoje (marque como feito ali mesmo) e o
Raio-X de oportunidades.

**Sininho e tela inicial** (2.43). O sininho no alto, ao lado do Prumo, mostra quantas coisas precisam de você e as
primeiras da lista, de qualquer tela. Em Configurações → Tela inicial escolha o que abre primeiro neste computador:
Hoje, Funil, Empresas ou a última oportunidade aberta.

**Agenda.** Tudo o que o Eng não faz sozinho vira tarefa com data: follow-up de proposta (3, 7 e 15 dias), proposta
vencida, primeiro contato dos leads aprovados, responder cliente que procurou (em até 2 h), retornos
combinados com leads, decisão de piloto, revisão comercial (segunda) e questionário (sexta). Abas Hoje, Próximos 7 dias
e Feitas. Concluir pede "o que aconteceu" (vai para o histórico da empresa); "Amanhã" adia para o próximo dia útil.
Tarefas automáticas nunca caem em fim de semana ou feriado (cadastre os da sua cidade em Feriados), respeitam o limite
por dia e fecham sozinhas quando o assunto se resolve. Tarefas de contato têm o botão **Mensagem**: o texto já vem
escrito (modelo + dados do cliente), com "Enviar pelo Gmail", "WhatsApp", "Copiar" e "Melhorar com a IA".

**E-mail.** Situação do envio, primeiros contatos do dia × limite, fila, enviados, erros e **Respostas**. Cada resposta
chega classificada (interessado, pediu retorno, sem interesse, SAIR, automática); confira com um clique — isso
atualiza o lead, o placar do piloto e a agenda. "Ler respostas agora" não espera os 5 minutos.

**Empresas.** Lista de clientes e prospects. Digite para filtrar por nome, CNPJ, cidade ou contato. `N` cadastra;
"Importar CSV" aceita planilha do Excel salva como CSV (colunas: razao_social, cnpj, cidade, uf, telefone, email…).

**Mapa dos clientes** (2.41; desde a 2.42 é a aba Mapa de Clientes → Empresas). Cada cliente num ponto do mapa (o fundo é o do OpenStreetMap e precisa
de internet). "Todas as empresas" mostra também as que não são clientes; escolher uma campanha acrescenta os contatos
dela em laranja (os que já viraram empresa não repetem), para ver a prospecção perto de quem já é cliente. Enquanto o
endereço não foi procurado, o ponto fica no centro da cidade (tracejado); "Localizar os endereços" procura cada um na
internet, um por segundo, e guarda: cada endereço é procurado uma vez. Clique no ponto para o nome e "Abrir".

**Ficha da empresa.** No alto (2.43), o caminho Empresas › empresa, o CNPJ e a cidade; "Nova oportunidade" é a ação
principal, Editar e Registrar atividade ficam ao lado e Arquivar está no menu "…". Tudo do cliente numa tela: resumo (vendas fechadas e valor vendido), Raio-X, contatos,
oportunidades e propostas. À direita, o histórico de interações. `N` cria algo na aba aberta.

**Funil.** Kanban das oportunidades. Arraste o card para mudar de estágio; solte em "Perdida" para informar o motivo.
Desde a 2.43 as colunas dividem a largura da tela (Ganha e Perdida sempre à vista) e cada card mostra o **próximo
passo** e a data dele; "Sem próximo passo" em vermelho significa que ninguém sabe o que fazer a seguir.

**Oportunidade.** No molde das fichas (2.43): o caminho Empresas › empresa › oportunidade, a situação, a ação
principal (Nova proposta; Reabrir quando fechada) e o menu "…" (Editar, Orçar no ERP, Marcar como ganha, Marcar como
perdida). A barra de etapas mostra os estágios do funil: clique num estágio para mover. Abas: **Resumo** (valor,
probabilidade, origem, o próximo passo, tarefas e as últimas atividades), **Qualificação e visita** (o que falta saber,
"Preencher" abre as perguntas, o roteiro da visita e as objeções; na ganha ou perdida as objeções e as perguntas
abertas saem), **Propostas** e **Atividades**. A origem
(campanha, indicação, parceiro, cliente procurou…) é obrigatória: é o que mostra de onde vêm as vendas. Registre cada ligação ou WhatsApp e já marque
o próximo follow-up. "Nova proposta" cria a Rev.0 com o serviço e o valor da oportunidade.

**Proposta (técnica e comercial).** É o documento que formaliza o pedido que chegou por WhatsApp, visita, reunião ou
ligação. Três abas:
*Documento* — de onde veio a demanda (canal, data e o que o cliente pediu, com as palavras dele); as **seções** do
texto (objeto, escopo, fora do escopo, premissas, entregáveis, prazo, responsabilidades… adicione, tire, renomeie e
reordene à vontade); os itens; o desconto; "valor global" (esconde o preço de cada item); e as **parcelas** (por
marco, por data, mensal… em % do total ou em R$, do jeito que foi combinado). "Aplicar modelo" troca o texto pelo de
um modelo; "Salvar como modelo" guarda o desta proposta para as próximas. A prévia ao lado é o que sai no PDF.
*Composição do preço* — horas por etapa × custo da hora, despesas, impostos e margem: mostra o preço sugerido e a
margem do preço que você está pedindo (só para você; não sai no documento).
*Negociação* — as revisões, cada uma com o motivo (desconto, escopo, prazo, pagamento…) e uma nota.
"Imprimir / PDF" abre a impressão do Windows: escolha "Microsoft Print to PDF". No alto (2.43), o caminho até a
proposta e a barra Rascunho › Enviada › Aceita. A ação principal muda com a situação: **Enviar** no rascunho (congela a
revisão: fora do rascunho tudo abre só para ler); **Registrar o aceite** na enviada, com **Registrar a recusa** ao lado;
**Gerar revisão** na recusada ou expirada (pede o motivo; na enviada fica no menu "…"). "Registrar o aceite" abre o
**aceite da proposta**: registra **como o cliente aceitou** (WhatsApp, e-mail, de boca,
assinatura, pedido de compra…), quando, quem, o nº do pedido, o **valor fechado** (se negociou abaixo do proposto) e o
comprovante (print ou PDF, guardado no cofre). O aceite fecha a venda: a proposta fica aceita e a oportunidade, ganha,
com o valor fechado. "Marcar como ganha" na oportunidade (ou soltar o card em Ganha no funil) faz o mesmo com a
proposta enviada.
**Opções lado a lado** (2.31): em "Itens e valor", "Oferecer opções" cria duas (Básica e Completa; até três, com nome,
o que muda e qual você recomenda). Cada item fica "em todas as opções" ou "só na opção N". "Opções pelos pacotes de…"
monta uma opção por pacote do catálogo (o item comum daquele serviço sai, guardado). O documento mostra o que vale
para todas e, em seguida, cada opção com os itens e o total; o total da proposta, que vai para o funil, é o da
recomendada. No aceite você escolhe a opção que o cliente fechou: o valor fechado e a carteira passam a ser os dela.
**Para começar** (2.31): a proposta aceita ganha um checklist com o sinal (pela primeira parcela), os dados da nota,
a ART, a data de início e, sem comprovante, o aceite por escrito. Marque, anote (nº da ART, data combinada) e
acrescente passos. Enquanto houver passo aberto, a agenda traz "Preparar o início", com a mensagem que pede ao cliente
só o que depende dele; a tarefa fecha sozinha quando tudo estiver feito.

**Prumo (assistente).** O botão "Prumo" (na barra de cima, ou no canto do painel) ou Ctrl+J abre a
conversa. Pergunte como fazer algo no
Eng ou peça: "cadastre a empresa X de Juiz de Fora", "liste os setores", "crie uma campanha de linha de vida para
construtoras de MG", "arquive a campanha Y", "quais oportunidades estão sem próximo passo?". Consultas ele faz na hora;
antes de gravar ou arquivar mostra um cartão para você confirmar. Precisa da IA local instalada (Configurações → IA
local); o modelo de 3B ou 8B acerta mais.

**Modelos da IA** (Configurações → IA local). A lista tem 12 modelos conferidos (Llama, Qwen, Gemma, Phi e Mistral, de
1 a 12 bilhões de parâmetros), cada um com o tamanho, a memória e se cabe na sua placa de vídeo. Para outro modelo,
abra "Procurar outro modelo no Hugging Face", digite o nome (ex.: *qwen3 8b*) ou o repositório (ex.:
*bartowski/Qwen2.5-7B-Instruct-GGUF*), escolha o arquivo (o Q4_K_M é o sugerido) e clique em "Adicionar"; depois é o
mesmo "Baixar e instalar". Serve qualquer modelo de instrução em GGUF; repositório que pede aceite de licença no
Hugging Face não baixa sem login.

**Setores** (Prospectar → Campanhas → aba Setores). Nome, CNAEs da tabela oficial do IBGE (digite atividade ou código; a classe mostra
as subclasses; código que não existe é recusado), se inclui atividade secundária e palavras no nome. Campanhas e
segmentos escolhem setores daqui. Arquivar tira da lista sem perder o histórico.

**Catálogo de serviços** (Configurações → Catálogo de serviços). Marque em cada serviço **as necessidades que ele atende** (trabalho em altura, vasos de
pressão, climatização, saúde…): é assim que o Raio-X indica o serviço certo para cada empresa. Preço base, texto
padrão da proposta, pacotes prontos (viram item de proposta com um clique), serviços relacionados e motivos de compra.

**Campanhas.** Lista das campanhas com o andamento dos leads e a situação da fila (o que a IA está fazendo agora,
quantos faltam e a estimativa de término). A fila só trabalha com o Eng aberto e retoma de onde parou. "Pausar" e
"Retomar" ficam na própria faixa da fila (2.35), que mostra também o buscador em uso.

**Nova campanha.** Três passos. *Quem procurar*: estados (vários), cidades, atividades (CNAE, com opção de incluir as
secundárias), palavras no nome, porte, tempo de abertura, capital e exigência de telefone/celular/e-mail; o painel à
direita conta ao vivo e mostra os primeiros da fila. Estado ainda não baixado pode ser importado ali mesmo.
*Como abordar*: serviço do catálogo e/ou descrição da oferta, gancho (por que agora), canais, tom, **modelos de
mensagem** por canal (com campos como `{primeiro_nome}` e `{empresa}`), se a IA pesquisa e/ou escreve, e se é um
**piloto** de hipótese (amostra sorteada, metas e prazo). *Revisar e criar*. "Salvar filtros como segmento" guarda o
passo 1 para usar em Vendas.

**Campanha.** Leads por etapa (na fila → pesquisado → mensagens prontas → aprovado → contatado → convertido ou
descartado), em ordem de chance. No alto (2.43), o caminho Campanhas › campanha e a situação; a ação principal é "Enviar
e-mails dos aprovados" (quando há) ou Retomar a campanha pausada; Pausar e Editar ficam ao lado; "Buscar novas empresas"
e Arquivar estão no menu "…". "Enviar e-mails dos aprovados" põe na fila do Gmail. "Buscar novas empresas" acrescenta quem apareceu depois de atualizar a base. A faixa *Contatos validados*
mostra quantos leads têm o contato confirmado, sem confirmação ou sem contato bom (clique para filtrar), com "Validar os
pendentes". Em piloto,
o placar (abordadas, resposta, conversas, propostas, fechadas, recusas) e a sugestão; você decide escalar (cria a
campanha completa), ajustar ou abandonar.
**Cadência** (2.32): a faixa mostra os toques depois do primeiro contato (padrão: WhatsApp no dia 3, ligação no dia 7,
último e-mail no dia 14). "Editar" muda o dia e o canal de cada toque (até seis, até o dia 90). Enquanto o lead não
responde, a agenda traz o toque do dia: WhatsApp e e-mail com a mensagem pronta, ligação com o roteiro. Lead atrasado
recebe só o toque mais recente; o toque anterior fecha sozinho quando o seguinte chega, e tudo fecha quando o lead
responde (e-mail lido ou contato registrado). Campanha pausada não puxa toques.
**Roteiro de ligação** (2.32): "Ligar (roteiro)" no lead, ou "Roteiro" na tarefa da agenda. Traz a abertura pronta
(quem fala, com quem quer falar, por que liga: o gancho da campanha ou a necessidade do Raio-X), as perguntas, as
objeções comuns ("já tenho quem faça", "manda por e-mail"…) com a resposta e o histórico do lead. O resultado se
registra em um clique (não atendeu, pediu retorno com a data, interessado, sem interesse, não ligar mais), com a nota
da conversa, e a tarefa da agenda fecha junto.

**Números por canal** (Resultados → Revisão da semana, 2.33): para prospecção ativa, quem procura (inbound), indicação
e parceiros, licitações e a carteira — contatos, oportunidades, propostas, vendas, valor, ticket, conversão, dias até
fechar e, no inbound, o custo por venda (dos custos lançados em Entradas); 30, 90, 180 ou 365 dias. Com meta, a
coluna "da meta que falta" reparte o que falta pela parte de cada canal no vendido. A previsão separa a venda nova
(funil) das renovações da carteira (o que vence na janela), e a meta mostra quanto do vendido veio da carteira.

**Trabalho em lote na campanha.** *Filtros* abre os filtros a mais (UF, cidade, CNAE, porte, nota de/até, contato que o
lead tem, site, Raio-X com/sem/fonte que falhou, necessidade e serviço do Raio-X, respondeu, último contato, pesquisados
há mais de N dias, só os da frente da fila). Marque leads na primeira coluna (o quadrado do cabeçalho marca a página);
sem nada marcado, a barra vale para **todos os do filtro** (até 5.000). Ações: pesquisar de novo, gerar mensagens,
aprovar, validar contatos, passar na frente da fila, registrar contato (sem resposta, enviado, sem interesse…),
descartar (motivo e não contatar) e exportar em CSV (pasta *Exportações* dos arquivos do Eng). Quem não pode receber a
ação fica de fora e o aviso no fim diz quantos e por quê. Em *Com erro*, os erros aparecem agrupados pelo motivo: clique
no grupo para ver só aqueles leads e use "Pesquisar de novo".

**Parceiros** (menu). Quem indica clientes: tipo, contato, telefone, cidade e a comissão combinada (% do vendido). Na
oportunidade com origem "Indicação" ou "Parceiro", escolha o parceiro: a tela soma indicações, abertas, vendas, valor
vendido, comissão e a última indicação; o botão WhatsApp abre uma mensagem lembrando a parceria. Quando uma indicação
vira venda, a agenda lembra de agradecer (mensagem pronta para o parceiro).

**Licitações** (menu, Alt+8). Editais com proposta aberta no PNCP cujo objeto tem alguma das suas palavras. *O que
buscar*: UFs, modalidades (pregão, dispensa, concorrência…), as palavras (uma por linha) e até quantos dias à frente.
*Buscar agora* roda em segundo plano (1 a 3 minutos por UF). Cada edital mostra quando encerra, o órgão, o objeto, as
palavras que casaram e o valor estimado; *Abrir edital* leva ao portal; *Interesse* pede o serviço (e o valor da sua
proposta) e cria a oportunidade com origem "Licitação" e o próximo passo 3 dias antes do fim; *Descartar* tira da lista
(*Reabrir* desfaz).

**Obras do CNO** (menu Prospectar, 2.47). As obras novas das suas cidades no Cadastro Nacional de Obras da Receita, com
a construtora. *O que guardar*: as cidades (uma por linha, como "Juiz de Fora/MG", até 30), as situações (ativa,
paralisada…) e o início nos últimos tantos meses. *Atualizar agora* baixa o arquivo da Receita (cerca de 300 MB; a
primeira vez leva alguns minutos, depois só quando a Receita muda o arquivo) e guarda só as obras das suas cidades.
Cada obra mostra o início, o nome, o endereço, a situação, o número do CNO, a área e o responsável, com o telefone e o
e-mail quando a base da Receita (CNPJ) tem a empresa. *Tenho interesse* pede o serviço (e o valor, se souber), acha ou
cadastra a empresa pelo CNPJ e cria a oportunidade com origem "Obra nova (CNO)". Quando o responsável é pessoa física,
o CNO não traz o CPF: descarte ou cadastre a empresa à mão. *Descartar* pede o motivo (aba Descartadas); *Reabrir*
volta para as novas. O Hoje conta as obras novas desde a última vez que você abriu a lista.

Desde a 2.57 (fase 30), as Obras do CNO trazem as mesmas obras do JF Obras: o padrão é qualquer início (0 meses). A
tela abre na aba *Todas* e mostra 200 obras por página, com o total e *Anterior*/*Próxima*. Na obra de uma empresa,
*Ver a empresa (Raio-X)* mostra a empresa da base da Receita (porte, capital, abertura, atividades, sócios e
contatos) e o Raio-X dela com as bases importadas, sem internet. *Raio-X completo* cadastra a empresa e abre a ficha
dela no Raio-X, que pesquisa também na internet e usa a IA.

Na barra da lista (2.53): o *tamanho* pelas faixas de m² ou *Escolher os m²…* (acima de / até), *Só pessoa jurídica*
ou *Só pessoa física* (sem CNPJ no CNO) e a *ordem* (mais novas, maior ou menor área, responsável, PJ ou PF
primeiro). As faixas (nome e limite; a última não tem limite) ficam em *O que guardar*.

**As bases nas campanhas** (2.55). A análise e o Raio-X de cada lead cruzam o CNPJ com as bases importadas em
Configurações › Bases públicas (sem internet). No perfil da campanha nova e na Base da Receita, *Está na base* escolhe
quem aparece numa base (qualquer uma das marcadas) e *Não está na base* tira quem aparece (ex.: dívida ativa). Uma
base ainda não importada aparece desligada. Se a importação de uma base falha, o erro fica na tela das bases.

**Relatório de funcionamento** (Configurações › Sistema, 2.54). Confere o que funciona e o que não funciona: o
programa, as integrações, as bases guardadas, os cruzamentos entre elas e o uso das fontes nos Raio-X dos últimos 90
dias. Marque *Testar as fontes na internet agora* para consultar cada fonte agora (leva alguns minutos; a empresa de
teste é a CEMIG, ou o CNPJ que você digitar). As abas mostram só as falhas e atenções, só as falhas ou tudo. O arquivo
`.md` fica na pasta de diagnóstico, sem dado de cliente, senha nem chave: é ele que se manda para o suporte.

**Base da Receita** (menu Prospectar, 2.53). A lista das empresas da base local da Receita, com os filtros da campanha
nova: estados, setores, porte, só matrizes, tirar MEI, nome e o perfil (contato, idade, capital social, número de
estabelecimentos, bairros, começo do CEP e natureza jurídica). Escolher uma *faixa de capital* preenche o mínimo e o
máximo; as faixas ficam em Configurações › Campanhas e busca. Cada linha mostra o porte, o capital (com a faixa), a
idade, os estabelecimentos e o contato; 100 por página, na ordem escolhida. *Exportar CSV* grava a lista inteira (até
50.000) na pasta Exportações; *Criar campanha com estes filtros* abre a campanha nova já preenchida.

**Bases públicas** (Configurações → Bases públicas, 2.48). Marque as bases e clique em *Importar ou atualizar*; o
Raio-X de cada empresa consulta a cópia local, sem internet. As da 2.48: *Empresas punidas (CEIS e CNEP)* — a ficha da
empresa avisa em vermelho a sanção em vigor (confira antes de fechar); *Transportadoras de carga (RNTRC)*; *Hotéis e
pousadas (Cadastur)*; *Equipamentos de saúde (CNES)* — ar-condicionado central, gerador e usina de oxigênio de
hospitais e clínicas (a base tem cerca de 740 MB; guarda só as UFs da sua base da Receita). O Raio-X também mostra as
obras ativas do CNO em que a empresa é a responsável (as cidades de Obras do CNO). Na campanha nova, *Está na base*
deixa só as empresas de uma ou mais dessas bases; as empresas punidas ficam de fora, a não ser que você marque
*Manter as empresas punidas*.

**Fontes novas do Raio-X** (2.51, fase 23). O Raio-X também consulta, pela internet e sem chave:

- *Obras federais (Obrasgov.br)*: os contratos de obra federal em que a empresa é a fornecedora.
- *Diários oficiais (Querido Diário)*: alvarás, contratos e notificações que citam o CNPJ ou a razão social.
  Juiz de Fora não está no Querido Diário; BH, Contagem, Uberlândia e Uberaba estão.
- *Planta do prédio (OpenStreetMap)*: a área do contorno do prédio no endereço, o tipo e os andares. Serve para
  ter a ordem de grandeza do telhado (linha de vida) e da área (carga térmica) antes do primeiro contato.

Na campanha nova, *Só condomínios edilícios* acha os condomínios da base da Receita (natureza jurídica 308-5).
Essa opção dispensa o setor.

**Mais fontes do Raio-X** (2.52, fase 24):

- *Contratos federais (Portal da Transparência)*: os contratos da empresa com o governo federal. Precisa da chave
  gratuita do portal: cadastre o e-mail no site do portal e cole a chave em Configurações › Validação de contatos
  (*Testar* confere a chave).
- *Diário Oficial de Juiz de Fora*: os atos da prefeitura que citam o CNPJ ou a razão social.
- *Vagas que citam equipamento*: vagas da empresa que falam de caldeira, ponte rolante, munck, câmara fria e outros,
  ligadas ao tema do catálogo. Usa a busca que o CRM já tem.
- *Site pelo Common Crawl*: quando o site da empresa não responde, o Raio-X lê a cópia mais nova do arquivo público.
- Duas bases novas em Configurações › Bases públicas, consultadas pelo Raio-X: *Atividades poluidoras (CTF do IBAMA)*
  e *Escolas privadas (Censo Escolar)*, com matrículas, salas com ar-condicionado, gerador, elevador e piscina.

**Setores da cidade** (Prospectar, 2.52). Os setores (classes do CNAE) da cidade com mais empregados (RAIS), o saldo
de empregos de 12 meses (Novo Caged) e os acidentes de trabalho comunicados ao INSS (CAT). As abas trocam a ordem:
*Mais empregados*, *Mais acidentes*, *Mais acidentes por empregado* (a partir de 50 empregados) e *Contratando mais*.
A cidade padrão é a do escritório. Antes, importe *Empregos por setor (RAIS e Novo Caged)* e *Acidentes de trabalho
(CAT do INSS)* em Configurações › Bases públicas (a RAIS e o Caged somam cerca de 400 MB e vêm do FTP do Ministério do
Trabalho).

**Qualificação** (na oportunidade). A ficha de cada oportunidade: por que precisa agora, detalhe (qual NR, qual
fiscalização), até quando, quem decide (e se você já falou com ele), verba, concorrentes, tamanho, a data e o resumo da
visita técnica. A nota (0 a 100) soma 25 para cada um destes: motivo, prazo, falou com quem decide, verba aprovada — e a
tela diz o que falta. A nota entra na probabilidade da oportunidade (2.35): cada estágio tem uma faixa (prospecção 5 a
30%, negociação 50 a 90%) e a nota põe a oportunidade dentro dela; a previsão de vendas usa essa probabilidade. O *roteiro da visita* vem do checklist do serviço no catálogo: marque o que foi feito e anote
medidas e quantidades. Em *Objeções*, escolha o tipo, anote o que o cliente disse e veja como responder; fica na ficha e
na história da empresa. A margem mínima do escritório (Configurações → Comercial) aparece na composição do preço da
proposta quando ela fica abaixo.

**Entradas** (Vender → Entradas, Alt+7). Quem procurou o escritório. O formulário do site entra sozinho pelo seu e-mail
(Configurações → E-mail → Formulário do site: o remetente do formulário e, se quiser, um trecho do assunto; "Ler
respostas" ligado). Quem ligou, mandou WhatsApp, Instagram ou foi indicado você registra em *Registrar contato* (canal,
anúncio, nome, empresa, telefone, e-mail, cidade, serviço, o que pediu). Cada contato novo vira tarefa urgente
"Responder em até 2 horas" com a mensagem pronta; *Responder* abre a mesma mensagem (WhatsApp ou e-mail) e, ao concluir,
o contato fica respondido e o tempo de resposta é medido. *Virar oportunidade* acha a empresa pelo CNPJ ou cadastra,
guarda a pessoa como contato principal e cria a oportunidade (origem "cliente procurou", com o canal e o anúncio).
Em lote: marcar respondidos e descartar (com motivo; *Reabrir* desfaz). Os três números do alto (2.43) filtram a lista:
sem resposta, os que chegaram no período e os que viraram oportunidade. Embaixo, os números por canal (chegaram, em até
2 horas, tempo médio, oportunidades, vendas, vendido, custo e custo por venda); o gasto de cada mês você lança em
*Custos de anúncio*.

**Carteira** (menu, Alt+6). O que cada cliente comprou: venda ganha entra sozinha, item por item, "a entregar".
Abas: a entregar, vencem em 90 dias, vencidos, em renovação, pós-entrega (sem avaliação nem indicação pedida),
renovados e não renova. Marque itens (ou nenhum, para valer a aba toda) e use *Marcar entregue* (com a data; o
vencimento sai da validade do catálogo), *Abrir renovação* (cria a oportunidade no funil com origem renovação), *Não
renova* (com motivo) ou *Indicação pedida*. Clicar no item abre a edição: entrega, validade, vencimento, contrato
recorrente com valor por mês e a nota do cliente (0 a 10, que entra na história da empresa); "Voltar para entregue"
desfaz uma renovação perdida ou um "não renova". Com o que o cliente disse, marque "autorizou usar como depoimento"
(2.33): o quadro *Satisfação e depoimentos* mostra quantos recomendam (9–10), os insatisfeitos (0–6), o NPS e os
depoimentos autorizados, com "Copiar" para a proposta ou o site. Em *Para oferecer*, os serviços relacionados (Catálogo → relacionados)
ao que o cliente comprou e ainda não tem, com "Criar oportunidade". A agenda lembra a renovação 60 e 30 dias antes do
vencimento, o pedido de avaliação e indicação 7 dias depois da entrega e os relacionados 30 dias depois (Configurações
→ Agenda), cada um com a mensagem pronta. A ficha da empresa tem a aba Carteira.

**Raio-X do cliente (dossiê).** No lead e na ficha da empresa (aba Raio-X). "Gerar de novo" pesquisa a empresa no
site, na busca, no Google Maps (categorias, nota, avaliações, telefone, site), no CNES (empresa de saúde: centro
cirúrgico, internação), no que as pessoas pesquisam junto com o nome, nas **licitações ganhas** (PNCP: quantas, de
quanto, para quais órgãos e o objeto das mais recentes), nos **financiamentos do BNDES** (máquina, caminhão,
ampliação), nos **processos do Diário de Justiça** (quantos, em que tribunal, se é ré e se o texto fala em acidente de
trabalho, insalubridade, periculosidade; só responde de dentro do Brasil), nas **bases públicas importadas** (dívida
ativa na PGFN, inspeção federal SIF, licenças ambientais da Semad) e, se você ligar, no **Instagram e no Facebook**
com a conta do escritório. Junta tudo em **evidências numeradas** (E1, E2…) com a fonte, o link e a data. Mostra
**do que a empresa precisa** (cada necessidade com a norma e as evidências que a mostram), os **serviços indicados**
(só do catálogo: os que atendem cada necessidade, mais o da campanha e o da hipótese), as evidências (as de **risco**,
como dívida ativa e recuperação judicial, em vermelho e em "Atenção": nunca indicam serviço), as **consultas para você
abrir** (certidão trabalhista do TST, ações no TRT, Bombeiros, tanque próprio na ANP, licitações municipais no TCE-MG,
Jusbrasil e redes pelo Google — pedem captcha ou login, e o Eng não burla) e a situação de cada fonte (ok, nada,
falhou, bloqueado, pulado). Com IA, ela lê só as evidências e cita os números; o Eng descarta necessidade sem evidência
e citação que não existe. Sem IA, sai com as regras. O Google Maps é lido pelo navegador (Configurações → Campanhas →
usar navegador); sem ele o Google costuma recusar. "Copiar" leva em texto.

**Tabela de obrigações** (Configurações → Obrigações por atividade). O que cada atividade obriga a empresa a ter: "começa com
o CNAE" (2 a 7 dígitos: 41 pega toda a construção de edifícios; 4322302 só uma subclasse), a necessidade, a exigência
e a norma. Vem com 42 regras; crie, edite e arquive as suas. Cada linha mostra os serviços do catálogo que atendem
aquela necessidade, e o aviso no alto lista as necessidades sem serviço. No Raio-X, as regras que casam com o CNAE
principal e os secundários viram evidências, junto com o **grau de risco da NR-4** (oficial, das 673 atividades) e a
faixa de empregados a partir da qual o SESMT é obrigatório.

**Bases públicas** (Configurações → Bases públicas). Marque e clique em "Importar ou atualizar": dívida ativa da União
(PGFN, trimestral: FGTS e previdenciária; a não previdenciária, de 1,4 GB, só se você marcar; só empresas das UFs da sua
base da Receita), inspeção federal de alimentos (SIF, do Ministério da Agricultura) e licenças ambientais de MG
(Semad). Depois disso o Raio-X consulta essas bases na hora, sem internet. Atualize de vez em quando (a tela mostra a
data e a versão importada).

**Redes sociais no Raio-X** (Configurações → Campanhas). Clique em "Entrar nas redes com a conta do escritório": abre o
Edge/Chrome; entre no Instagram e no Facebook com uma conta do escritório (nunca a sua pessoal) e feche a janela. Ligue
"ler o Instagram e o Facebook". O Eng só lê, uma empresa por vez, com um minuto entre perfis, e para na primeira
verificação. O perfil da empresa é o que o site dela aponta.

**Raio-X de oportunidades** (no Hoje e em Prospectar → Raio-X de negócios). O Eng lê notícias e cruza com o seu
catálogo de serviços, seus clientes e leads (e o Raio-X de cada um). Cada sugestão mostra de onde veio (notícia, com o
link, ou dados do Eng), para quem, o serviço que se encaixa, a aderência (0–100) e o primeiro passo. **Oportunidade**
cria no funil (precisa de empresa; lead, converta antes); **Tarefa** põe na agenda; **✕** descarta com um motivo e o
Eng passa a dar menos peso ao assunto. As buscas automáticas usam seus principais clientes e as palavras dos seus
serviços na sua cidade e estado; em **Fontes e palavras** você inclui feeds RSS (jornal da região, diário oficial) e
buscas próprias. Roda sozinho a cada 6 horas (com o Eng Servidor ligado) ou em **Atualizar agora**. Com a IA local
instalada, ela lê as notícias mais promissoras; sem IA, as regras fazem o cruzamento. Também sugere sem notícia: serviço
relacionado ao que o cliente já contratou, lead quente sem contato e cliente parado há mais de um ano.

**Lead.** Resumo da pesquisa com as fontes citadas, nota (75% aderência avaliada pela IA + 25% chance pelos dados da
Receita), dados da Receita e sócios. "Google" e "Maps", ao lado do CNPJ, abrem a busca da empresa no seu navegador.
**Contatos**: cada telefone e e-mail com a situação (confirmado, achado fora
da Receita, só na Receita, provável contador, inválido) e onde apareceu (Receita, site, outro site, Google Maps).
A estrela marca o que o Eng usa para abordar. "Está certo"/"Está errado" valem mais que qualquer fonte;
"+ Contato que você achou" grava um número novo; "Validar de novo" refaz a conferência. Mensagens por canal: edite, copie, abra no WhatsApp ou
no e-mail já preenchido, ligue ou veja no mapa. Depois registre o resultado; "Converter em oportunidade" leva para o
funil. Abaixo da nota mínima, "Gerar mensagens mesmo assim". "Pesquisar eu mesmo" grava site, resumo, notas, nota e
contatos sem IA; dá para escrever a mensagem de qualquer canal e registrar contato direto. "Pediu retorno" vira tarefa
na data combinada. `←` `→` passam para o lead anterior/próximo.

**Resultados** (antes Gestão → Vendas). *Revisão da semana*: meta do mês com a conta de trás para frente (abordagens → conversas → propostas →
negócios), ritmo da semana, previsão de entrada 30/60/90 (funil ponderado), de onde vêm as vendas, por que
perdeu, pilotos rodando, melhores hipóteses e o que fazer. *Mercado*: hipóteses por prioridade (tamanho × taxa ×
ticket × confiança); "Sugerir com a IA" propõe motivos, segmentos e hipóteses por serviço (marcados "IA", para
aceitar ou arquivar). *Motivos de compra*: por que o cliente compra, com força 1–5. *Segmentos*: filtros salvos da base
da Receita, com o tamanho.

**Hipótese.** Serviço × segmento × motivos. Números (empresas, força, taxa, ticket, potencial, confiança e prioridade)
com a explicação, evidências (+/− pontos), pilotos e decisões. "Rodar piloto" abre a campanha já preenchida.

**Personas e treino da IA (2.36).** Prospectar → Campanhas → aba Personas: para quem as campanhas falam (cargo, empresa, dores,
ganhos, objeções, como falar). Na campanha, "Persona" liga uma delas: a IA escreve para ela e o roteiro de ligação usa
o cargo, as dores e as objeções. Configurações → Treino da IA de vendas: o manual de vendas que a IA segue (editável) e
o que ela aprendeu com as suas correções — corrigir uma mensagem da IA na tela do lead ensina as próximas; "Esquecer"
tira uma correção dos exemplos.

**Integração com o Eng ERP (2.37).** Configurações → Integração com o Eng ERP: ligue a porta e copie o endereço e a
chave no Eng ERP. O ERP recebe os clientes, o catálogo e as vendas fechadas; devolve contratos, OS concluídas e faturas,
que entram na carteira (entrega e vencimento), na agenda (cobrança) e na história do cliente.

**O Eng ERP dono do catálogo e do preço (2.44).** Com a integração ligada, o catálogo vem do Eng ERP a cada conversa e
aqui é só para ler ("Editar no Eng ERP" abre o catálogo de lá). Em Configurações → Catálogo de serviços, o quadro
"Juntar os dois catálogos" mostra os serviços do CRM com o mesmo nome de um do ERP: "Juntar" arquiva o do CRM, ligado ao
do ERP (nada é apagado; as oportunidades antigas continuam com ele). Na oportunidade, "Orçar no Eng ERP" é a ação
principal e o Resumo mostra o orçamento de lá (número, situação e valor); a proposta não tem mais a composição do preço.
A carteira e a ficha da empresa mostram os contratos ativos do ERP, só para ler, com "Abrir no Eng ERP". Na tabela de
obrigações, cada regra pode apontar para um serviço do ERP pelo código. No menu "…" da empresa, "Abrir no Eng ERP" leva
à ficha do mesmo cliente lá. Com a integração desligada, tudo volta a ser do CRM, como antes.

**Configurações** (a engrenagem no alto, à direita). Desde a 2.42 é uma lista à esquerda, em grupos (Escritório,
Contato com clientes, Prospecção, IA e integração, Sistema), e uma página por vez. *O que está ligado* (a primeira, 2.35): cada função que depende de algo de fora (IA, e-mail, Google,
Maps, bases, PNCP, backup), se está ligada, o que se perde sem ela e o botão para ajustar. Dados do escritório (vão para as propostas e assinam as mensagens), E-mail (Gmail com senha de
app, ritmo, janela de horário, testar), Mensagens das tarefas (modelos editáveis), Agenda e vendas (prazos das
tarefas, limite por dia, taxas por força, padrões do piloto, questionário), Campanhas (nota mínima, pausar a fila,
pesquisa na internet; *Busca na internet*: buscador — o Google, lido da página, é o padrão —, quantos dos primeiros
resultados abrir, ler o Google Maps sem chave e mostrar a janela do navegador para resolver o "não sou um robô"), Validação dos contatos (chave do Google Maps com teste, limite de consultas do mês, Maps
automático, a partir de quantas empresas é contador, verificação do domínio do e-mail), IA local (modelo, onde roda, teste de velocidade, busca de modelos no Hugging Face), Base da Receita (estados importados, limite
de espaço, atualizar/remover), Bases públicas (PGFN, SIF, Semad), conexão com o banco de dados (PostgreSQL), Sistema (situação de cada peça, diagnóstico), Backup (automático
diário, rodízio) e Atualização (manifesto, procurar, baixar, instalar).
