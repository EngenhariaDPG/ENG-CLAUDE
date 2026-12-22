# Manual do Eng ERP

O Eng ERP cuida da execução e do dinheiro da empresa de engenharia: clientes e fornecedores, catálogo de serviços,
orçamentos, contratos, ordens de serviço (OS), projetos (cronograma e tudo do trabalho de cada cliente), documentos (ART,
laudos, projetos) e, com o complemento, o financeiro. Ele conversa com o Eng CRM, onde
ficam a prospecção e o funil de vendas. Este manual é também o que o Prumo consulta para tirar dúvidas.

## Instalar e atualizar

Os instaladores mais novos ficam na página de Releases do GitHub do projeto (Ajuda, o "?" no alto → "Ver se há versão
nova" abre a página). A ordem, num computador novo: primeiro o **Eng ERP**, depois o **Eng ERP Financeiro** (o
complemento). Para atualizar, rode o instalador novo por cima: os dados, a configuração e a IA ficam.

O instalador ainda não tem assinatura digital, então o Windows pode mostrar "O Windows protegeu o computador". Clique
em **Mais informações** e depois em **Executar assim mesmo**.

Na primeira vez o ERP prepara o banco de dados (cerca de um minuto). A última tela do instalador lembra como ligar ao
Eng CRM.

## O menu e a tela Hoje

Desde a 1.4 o menu do alto segue o trabalho: **Hoje · Projetos · Clientes · Orçamentos e contratos · Ordens de serviço ·
Documentos · Financeiro**. À direita ficam a busca (Ctrl K: acha cliente, projeto, orçamento, contrato, OS e documento
pelo nome ou pelo código), o sininho, o Prumo (Ctrl J), a ajuda (F1) e a engrenagem, que abre as **Configurações**:
dados da empresa, catálogo de serviços, custo da hora, tela inicial, integração com o Eng CRM, IA local e backup.
Projetos e Clientes têm duas abas no alto, Lista e Mapa. Alt+1 a 9 e 0 continuam valendo (Alt+3 catálogo, Alt+8 dados da
empresa, Alt+9 Configurações).

**Hoje** abre no que precisa de você: uma lista só, o mais urgente no alto (vermelho passou do prazo, amarelo vence
logo), cada linha com o botão da tela que resolve: projetos e etapas atrasadas, etapas que terminam na semana,
documentos vencidos ou vencendo, a receber e a pagar vencidos (com o Financeiro), pedidos do Eng CRM, OS do dia,
contratos a renovar e OS a faturar. Ao lado: os projetos **fixados** (a estrela ☆ na ficha do projeto), os **recentes**
e três números do mês (cada um abre a lista dele). O **sininho** mostra quantas coisas urgentes há, em qualquer tela.

**Tela inicial:** em Configurações → Tela inicial, escolha o que abre primeiro neste computador: Hoje, Projetos, o
mapa dos projetos ou o último projeto aberto (se ele foi arquivado, abre a lista de projetos).

## Inspeções em obra (1.9 e 1.10)

Para quem é RT de uma locadora (elevadores cremalheira, balancins, gruas): o equipamento é da locadora e fica na
obra da construtora que alugou. O ERP marca as inspeções e o celular faz o resto, sem internet.

1. **Configurações → Inspeções:** confira o tipo "Elevador cremalheira" (ou crie os seus): os campos próprios (texto,
   número, data ou escolha), o checklist modelo e a periodicidade padrão. Ali ficam também o aviso (7 dias) e o
   título, o rodapé e o logotipo do relatório.
2. **Equipamentos → Obras → Nova obra:** o nome, a construtora, o contato no canteiro e o **Número do CNO** (o
   Cadastro Nacional de Obras da Receita, `00.000.00000/00`; veja abaixo).
3. **Equipamentos → Novo equipamento:** a locadora, o tipo e como chamar ("Elevador 3"). Na ficha, complete os dados
   e use **Levar a uma obra** com a data da **liberação inicial** e a periodicidade ("a cada 1 mês", "a cada 15
   dias"). A próxima inspeção é a última feita (ou a liberação) mais o período. **Marcar a saída** para as inspeções;
   levar a outra obra fecha a anterior. O histórico das obras fica na ficha.
4. **O prazo:** a lista, o **Calendário** e o Hoje mostram em vermelho a atrasada e em amarelo a que vence nos
   próximos dias. "Baixar o calendário (.ics)" leva as inspeções para o Mitra, o Google Agenda ou o Outlook.
5. **A inspeção:** pelo celular (Eng Campo, abaixo) ou na ficha, em **Fazer a inspeção**: responda cada item
   (conforme, não conforme, não se aplica), anote, fotografe, acrescente ou tire itens. As pendências abertas aparecem
   no começo, para "Corrigido" ou "Ainda pendente". Ao concluir, o ERP gera o **relatório em PDF** e guarda nos
   documentos da locadora; a ficha do equipamento lista as inspeções, as fotos e o PDF.
6. **As vistorias do período (1.26):** em **Equipamentos → Vistorias**, escolha o período (abre no mês atual; o
   "Período rápido" tem este mês, o mês passado, os últimos 3 meses e o ano) e, se quiser, o cliente, a obra ou o
   equipamento. As abas agrupam **por cliente, por obra, por equipamento ou por mês**; no alto ficam os totais
   (vistorias, equipamentos, itens não conformes, pendências abertas e corrigidas). A linha abre a vistoria. As
   arquivadas ficam de fora. **Relatório do período** gera um PDF com o período, os filtros e o agrupamento da tela:
   **só o resumo** (os totais e uma tabela por grupo) ou **o resumo e o relatório completo de cada vistoria** (até
   120 vistorias), com o **Baixar**.

### O Eng Campo (o celular Android)

**Computador novo ou formatado (Eng Campo 1.11):** pareie o celular com o Eng ERP novo e, no celular, vá em
**Ajustes → Enviar tudo para um computador novo**. No computador, **Equipamentos → Vindos do celular → Aceitar
tudo**. Antes, gere a **Cópia de segurança** (Ajustes) e guarde o arquivo no Drive. As fotos das vistorias que já
tinham ido para o computador antigo não voltam: a vistoria entra sem elas, com a nota nas observações.

1. Instale o **Eng Campo** pelo arquivo `.apk` (o Android pede para permitir "instalar apps desconhecidos").
2. No computador: **Configurações → Eng Campo (celular) → Ligar o servidor de campo.** Aparece um código QR. O celular
   e o computador precisam estar no mesmo Wi-Fi; se o Windows perguntar, deixe o Eng ERP usar a rede privada.
3. No celular: **Parear → Ler o código QR.** Na primeira vez, o Android pergunta se o Eng Campo pode usar a câmera:
   toque em **Permitir** ("Durante o uso do app"). Aponte para o código; **Cancelar** volta sem ler. Os equipamentos em obra vão para o
   celular. Se a câmera foi negada, abra as configurações do Android, em **Aplicativos → Eng Campo → Permissões → Câmera**,
   permita e leia de novo. Depois de ler, aparece "Conectando ao Eng ERP…". Se não conectar, o Eng Campo mostra o
   que conferir; o teste mais rápido: abra no navegador do celular o endereço que ele mostra, terminado em
   `/campo/dados`. Se aparecer "Celular não pareado…", a rede está boa; se não abrir, é o Wi-Fi ou o firewall do
   Windows (permita o Eng ERP e deixe a rede do escritório como "Privada").
4. Na obra, sem internet: escolha o equipamento, faça a inspeção e conclua. Em **Para enviar**, "Relatório em PDF e
   compartilhar" abre o menu do Android (e-mail, WhatsApp).
5. No escritório: **Sincronizar.** As inspeções vão para o ERP (a mesma não entra duas vezes) e o celular recebe os
   prazos e as pendências atualizados. "Trocar a chave" no computador desliga um celular perdido.

### Os modelos prontos da locação (1.21 e Eng Campo 1.10)

1. Em **Modelos de checklist**, use o pronto de mini grua, grua de torre, elevador de cremalheira ou balancim.
2. As perguntas da obra já vêm com **Pendência de: Obra**; confira e troque se precisar.
3. Confira cada pergunta com a norma em vigor e com o manual do fabricante do equipamento.

### O lugar da obra: mapa, satélite e Raio-X (1.23)

1. Abra a obra. O cartão **Onde fica** mostra o ponto da obra no satélite. O botão **Mapa** troca para o mapa de ruas.
2. Clique em **Atualizar dados**. O ERP lê a data da foto de satélite no ponto, o município, a altitude e o endereço.
3. Embaixo do satélite aparece a data da foto. Uma foto antiga mostra a obra como estava naquele dia.
4. Para acertar o ponto, clique em **Acertar o ponto** e depois no lugar certo do mapa. A mudança fica na auditoria.
5. Clique em **Buscar fotos antigas** para ver as fotos do lugar ao longo dos anos. Clique numa foto para ver no mapa.
6. Os botões **Google Maps**, **Street View** e **Google Earth** abrem o mesmo ponto fora do ERP.
7. O **Raio-X da obra** junta o cadastro, o CNO, as fotos, os dados públicos, os equipamentos e as pendências.
   **Gerar com a IA** usa a IA local; **Sem a IA** monta na hora, com regras. **Copiar** leva o texto.
8. O fornecedor do satélite fica em **Configurações, Mapas e satélite**. O Esri funciona sem chave. O Mapbox e o
   Google pedem chave. O botão **Testar** confere a chave.
9. Desde a 1.24, **Atualizar dados** também traz o prédio no ponto (área do contorno e andares, do OpenStreetMap),
   as obras federais em execução na cidade (Obrasgov.br) e os diários oficiais que citam o CNO da obra.
10. Desde a 1.25, na obra de Juiz de Fora, **Atualizar dados** também procura o CNO no Diário Oficial do município
    (Atos do Governo): a data, o tipo do ato, o trecho e o link.

### O botão Áreas do topo (1.22 e Eng CRM 2.50)

1. No topo, clique em **Áreas** para ver todas as telas em blocos, de qualquer tela.
2. Clique no bloco para abrir a tela. **Esc** ou um clique fora fecha.
3. Ao lado do botão aparece o nome da tela aberta.
4. As teclas **Alt+número** continuam; o bloco mostra a tecla dele.

### Os blocos da tela Hoje (1.20, Eng Campo 1.9 e Eng CRM 2.49)

1. **Hoje** abre nos blocos das áreas. Clique no bloco para abrir a área.
2. O número do bloco pede ação. A borda amarela é o que precisa de você; o ponto vermelho, o que já venceu.
3. Cada área tem o seu ícone e a sua cor, iguais no botão **Áreas** do topo e no celular.
4. Para ir de uma área a outra sem voltar à tela Hoje, use o botão **Áreas** do topo (1.22).

### As pendências da obra e as do dono do equipamento (1.19 e Eng Campo 1.8)

1. **Quem resolve:** na pergunta não conforme, escolha **Quem resolve**: o dono do equipamento (pelo nome) ou
   **Obra**. Faça o mesmo na pendência fora do checklist e nas pendências da última visita.
2. **O padrão:** no modelo de checklist, cada pergunta tem **Pendência de**. A inspeção começa com essa escolha.
3. **O relatório:** o resumo no fim separa as pendências do dono do equipamento e as da obra.
4. **O relatório da obra:** no cadastro da obra, escolha **Relatório da obra**: completo ou só a parte da obra. Com
   "só a parte da obra", a inspeção mostra **Relatório da obra**, só com as perguntas e as pendências dela.

### O histórico, o laudo e os modelos no celular (1.18 e Eng Campo 1.7)

1. **As pendências da última visita:** a inspeção começa por elas. Em cada uma, toque **Corrigido** ou **Ainda
   pendente**; o **Concluir** só libera depois de todas. Se a última inspeção ainda espera a importação no ERP, o
   celular avisa: as pendências dela aparecem depois da importação.
2. **Histórico:** na ficha do equipamento, a parte **Histórico** mostra as inspeções e os laudos do ERP. Toque para
   abrir o PDF. Na primeira vez, o celular baixa do ERP (no Wi-Fi do escritório); depois, abre sem internet.
3. **Laudo técnico:** em **Inspeções**, abra a inspeção e toque **Laudo técnico**. Confira a sugestão, escreva o
   parecer e toque **Guardar o laudo no celular**. **Laudo em PDF e compartilhar** gera o PDF; até a importação, ele
   sai com o número provisório. No ERP, aceite em **Vindos do celular**: o laudo ganha o número LAU.
4. **Modelos:** o ícone **Modelos** lista os modelos de checklist. **Modelo novo, do zero** ou **De um modelo pronto**
   abre o editor (perguntas, assinaturas, relatório e laudo). **Prévia** abre o PDF de exemplo. **Salvar no celular**
   guarda; depois, **Criar o tipo de equipamento** faz o tipo que usa o modelo, já disponível no equipamento novo.
5. Os temas novos e as imagens novas continuam no ERP; o celular usa os que vieram na sincronia.

### O Eng Campo mais independente (1.17 e Eng Campo 1.6)

1. **A tela inicial:** o Eng Campo abre com os ícones Equipamentos, Clientes, Obras, Inspeções, Para enviar e
   Ajustes. O "‹" do alto e o voltar do celular voltam uma tela; "Eng Campo" no alto volta ao início.
2. **Clientes:** toque no cliente para ver a ficha; **Corrigir** muda o nome, o CNPJ, o telefone, o e-mail, a cidade e
   a UF. **Novo cliente** cadastra na rua.
3. **Obras:** em **Nova obra** ou em **Corrigir**, toque em **Usar a minha localização** no canteiro. Com internet, a
   rua, a cidade e a UF vêm sozinhas: confira antes de salvar. A ficha da obra tem **Abrir no mapa**.
4. **Equipamentos:** **Corrigir**, no alto da ficha, muda a identificação, os dados e o cliente dono.
5. **Inspeções:** a lista mostra as do celular e as últimas do ERP. Abra uma para ver as respostas e gerar o PDF.
   **Corrigir** abre a mesma tela da inspeção. A correção da inspeção que já está no ERP vai para **Vindos do
   celular**; ao aceitar, o PDF ganha a revisão nova e as pendências se acertam.
6. Tudo o que muda no celular continua passando por **Vindos do celular** no ERP.

### O resumo das pendências e a pendência fora do checklist (1.16 e Eng Campo 1.5)

1. **O resumo no fim:** o relatório da inspeção termina com a lista numerada do que ficou pendente. No editor do
   modelo, o bloco **Resumo das pendências** pode mudar de lugar ou sair, como os outros.
2. **A pendência fora do checklist:** na inspeção, em **Pendências fora do checklist**, toque em **Acrescentar
   pendência**. Escolha a categoria (uma seção do checklist ou **Nova categoria…**), escreva o que está pendente e
   ponha a observação e as fotos.
3. A pendência abre com a inspeção, com a categoria antes do texto. Na inspeção seguinte, ela aparece entre as
   pendências abertas, com **Corrigido** e **Ainda pendente**.

### Começar sem o computador (1.15 e Eng Campo 1.4)

1. **No primeiro uso:** na tela de parear, preencha se quiser a empresa, o responsável técnico e o CREA e toque em
   **Começar sem o computador**. Esses dados saem no relatório em PDF do celular.
2. **Inspecionar:** **Novo equipamento**, com o cliente novo, a obra nova e o tipo. Em **Modelos prontos** estão o
   elevador, o balancim, a grua e os outros. Na ficha, **Fazer a inspeção** segue as perguntas e as assinaturas do
   modelo. Em **Para enviar**, o relatório em PDF sai como sempre.
3. **Parear depois:** em **Para enviar**, **Parear com o Eng ERP**, e leia o código QR. O celular manda tudo sozinho.
4. **No ERP:** em **Equipamentos → Vindos do celular**, **Aceitar tudo**. O equipamento entra no tipo que já usa o
   modelo pronto; sem ele, o ERP cria o modelo e o tipo (confira as perguntas com a norma em vigor).

### Criar e mudar pelo celular, na rua (1.10 e Eng Campo 1.1)

1. **Obra nova antes da visita:** no celular, **Nova obra**, com o nome, o endereço, a construtora e o contato.
2. **Equipamento novo:** **Novo equipamento**: o cliente (um do ERP ou **Cliente novo…**, só com o nome), o tipo, a
   identificação, o número de série e onde está (uma obra, uma **Obra nova…** ou fora de obra, com a liberação
   inicial). Na ficha dele, **Fazer a inspeção** já na mesma visita; o relatório em PDF sai no celular.
3. **Na ficha de qualquer equipamento:** **Outra obra** (ou **Levar a uma obra**), **Saída da obra**, **Corrigir a
   ficha** e **Corrigir a obra**. O celular mostra a ficha já com a mudança e a marca "com mudança para o ERP".
4. **Arquivos:** na ficha do equipamento no ERP, aba **Arquivos**, anexe a ART de instalação, o livro e o manual. Eles
   vão para o celular na sincronia e abrem na obra sem internet (o Android pergunta com que aplicativo abrir). No
   celular, **Anexar arquivo** manda uma foto ou um arquivo para o ERP.
5. **No escritório:** **Sincronizar** no celular. Tudo vai para o ERP, em **Equipamentos → Vindos do celular** (o Hoje
   avisa), e nada muda nas fichas antes de você aceitar. Em cada coisa nova, escolha **Criar novo** ou **É o mesmo
   que** uma ficha parecida; depois **Aceitar** uma a uma ou **Aceitar tudo**. **Recusar** arquiva junto o que
   depende dela (a ida para a obra recusada, a inspeção do equipamento recusado). Sincronize o celular de novo: ele
   troca o que fez pelas fichas do ERP.

### A obra no Cadastro Nacional de Obras (1.11)

1. **O número:** na ficha da obra (ou no celular), **Número do CNO**, com ou sem a máscara. O mesmo número não entra
   em duas obras.
2. **Conferir no CNO:** no cartão "Cadastro Nacional de Obras" da ficha (ou no botão da lista das obras). O ERP baixa
   o arquivo aberto da Receita (cerca de 300 MB, em segundo plano, com o andamento e **Parar**) e mostra a situação
   (ativa, paralisada, suspensa, encerrada ou nula), desde quando, o início e o responsável. Ele também confere
   sozinho uma vez por semana; a cópia do arquivo fica no computador e serve enquanto a Receita não muda.
3. **O Hoje avisa** de cada obra com equipamento que parou, acabou ou não está no CNO: confira com a construtora e,
   se for o caso, marque a saída do equipamento. Se a Receita não responder, o cartão mostra o erro e a data da última
   conferência boa.

## Laudo técnico (1.14)

1. **Fazer:** na ficha do equipamento, aba Inspeções, abra a inspeção e clique **Laudo técnico**.
2. **Conferir a sugestão:** o laudo novo já vem com a conclusão e as recomendações sugeridas pela inspeção. Escolha
   apto, apto com restrição ou inapto, escreva o parecer e ajuste as recomendações. A prévia ao lado mostra o PDF.
3. **Emitir:** **Emitir o laudo** dá o número (LAU-…) e põe o PDF nos documentos do cliente. Mudou algo depois?
   **Emitir de novo** guarda a revisão nova do mesmo documento.
4. **Do seu jeito:** na ficha do modelo de checklist, a parte **Laudo técnico** monta o laudo com os blocos e o tema,
   como o relatório. O bloco **Conclusão** mostra a situação, o parecer e as recomendações.

## Modelos de checklist (1.13)

1. **Começar:** em Equipamentos → **Modelos de checklist**, use um modelo pronto ("Usar este") ou **Novo modelo**. O
   modelo pronto é um ponto de partida: confira as perguntas com a norma em vigor e com o manual do fabricante.
2. **Perguntas:** escreva o texto, escolha o formato (conformidade, medição, sim ou não, lista, texto), a seção e a
   norma. Na medição, a unidade e a faixa aceitável: fora dela, a resposta é "não conforme". Marque a foto obrigatória
   onde precisar. Em **Assinaturas pedidas**, quem assina no fim (o responsável na obra, por exemplo).
3. **Relatório:** acrescente, suba, desça e tire os blocos. Escolha um **tema** (ou ajuste a fonte, o tamanho e a cor
   dos títulos, dos subtítulos e do texto) e guarde o seu em **Salvar como meu tema**. A prévia ao lado mostra o PDF.
4. **Imagens:** ponha o logo, o selo do CREA e o carimbo em **Imagens do relatório**; o logo de cada cliente fica na
   ficha do cliente, aba Equipamentos.
5. **Usar:** em Configurações → Inspeções, no tipo de equipamento, escolha o **Modelo de checklist**. A próxima
   inspeção (no ERP ou no Eng Campo, depois de sincronizar) começa pelas perguntas dele.

## Preços de referência do SINAPI (1.12)

1. **Importar:** em Catálogo, **Importar o SINAPI**. Abra a página do SINAPI na Caixa pelo link da janela, baixe o pacote
   do mês (em Excel) e escolha o zip ou a planilha "SINAPI_Referência". O ERP mostra o mês e quantos itens leu.
2. **Usar:** na composição do serviço (Catálogo) ou do item do orçamento, **Buscar no SINAPI**. Escreva o código ou
   palavras da descrição, escolha a UF e se é desonerado, e clique em **Usar**: a linha entra com o código, a
   descrição, a unidade, o preço e o mês de referência. Ajuste a quantidade e o tipo de custo.
3. Importe o mês novo quando a Caixa publicar; os meses anteriores ficam guardados e a busca usa o mais novo.

## A primeira abertura (1.8)

Na primeira vez, um assistente de cinco passos prepara o programa: a empresa (com o Eng CRM ligado, os dados de lá
já vêm preenchidos), o custo da hora (quanto o mês custa e quantas horas você vende), o catálogo (marque os modelos
dos serviços que você vende), os clientes (trazer do Eng CRM ou cadastrar os primeiros) e a tela inicial. "Pular o
assistente" fecha; ele volta em Configurações → Primeira abertura. Abrir de novo não apaga nada.

## As listas e o "Novo" (1.7)

Toda lista tem a mesma cara: o título e uma linha dizendo o que ela mostra, a **busca à esquerda**, os filtros
("Ver arquivados"), a **ação principal à direita** (Novo…) e as **abas com a contagem** (Em aberto 4, Vencidos 1…).
Clique em qualquer lugar da linha para abrir a ficha.

**Novo** abre uma janela curta, só com o mínimo: o cliente e o título (o contrato pede também o início, o fim, o
período e o valor; o cliente novo, o CNPJ ou CPF, o nome e o papel). **Criar** abre a ficha da coisa nova, onde você
completa o resto. Pela ficha do cliente, o cliente já vem escolhido; pela aba "Orçamentos, contratos e OS" do projeto,
o orçamento e a OS nascem ligados ao projeto.

## As fichas (1.5)

Desde a 1.5, cada ficha (cliente, projeto, orçamento, contrato e OS) abre na situação da coisa:

- **No alto, o caminho:** Clientes › cliente › projeto › item. Clique num pedaço para voltar a ele. O orçamento, o
  contrato e a OS de um projeto mostram o cliente e o projeto no caminho.
- **O nome, o código e a situação** (rascunho, enviado, ativo, aberta…), e a **barra de etapas** com o caminho normal
  da coisa: a etapa de agora em destaque, as passadas com ✓. Recusado e cancelado aparecem no fim, em vermelho.
- **Uma ação principal** (o botão azul) com o próximo passo: Enviar, Registrar a resposta, Fazer o contrato, Ativar,
  Fazer aditivo, Iniciar, Concluir. As outras ações ficam no menu **…** (Mais ações): nova revisão, reajuste,
  renovar, ligar ou mover para outro projeto, encerrar, cancelar, descartar.
- **Só de leitura fora do rascunho:** o orçamento enviado, o contrato ativo e a OS concluída ou cancelada mostram os
  campos como texto. Para mudar, use a ação certa: Nova revisão no orçamento, Fazer aditivo no contrato, Reabrir na OS.
- **Histórico** na coluna da direita: as últimas 10 mudanças, com o dia, a hora, o que mudou e quem fez.

## Primeiros passos

Enquanto falta algo do essencial, o Hoje mostra "Para começar". Comece por Configurações → Dados da empresa: razão social, CNPJ, regime tributário (Simples, presumido ou real), anexo do
Simples e a alíquota de ISS. Com o ERP ligado ao Eng CRM (1.6), o nome, o CNPJ, o CREA, o responsável, o contato, o
endereço e os dados bancários vêm de lá a cada conversa (mude no Eng CRM); o regime, o ISS e os impostos são só daqui. Esses dados saem nos orçamentos, nos contratos e nos relatórios de OS.

Depois, em Configurações → Custo da hora, informe quanto custa a hora de cada pessoa ou do escritório (custo mensal
dividido pelas horas trabalhadas). O custo dos serviços e a margem dos orçamentos são calculados a partir dele.

Depois o catálogo de serviços e os clientes. Cada passo feito sai do "Para começar".

## Clientes e fornecedores

Clientes (Alt+2). A ficha do cliente abre no **Resumo**: no alto o nome, o CNPJ, a cidade, o telefone (com o link do
WhatsApp) e o e-mail; a ação principal "Novo projeto" e, ao lado, "Novo orçamento". Três números abrem a aba deles:
projetos abertos, vencido a receber (com o Financeiro; sem ele, os contratos ativos) e documentos que vencem. O Resumo
mostra os projetos, os orçamentos e contratos em aberto, o quadro "Precisa de você" e o histórico. As abas: Resumo,
Projetos, Orçamentos e contratos, OS, Documentos, Contatos e **Dados** (o formulário).

"Novo" abre o formulário: nome ou razão social, CNPJ ou CPF, se é cliente, fornecedor ou os dois, telefone, e-mail,
endereço e os contatos (marque um como principal). "Buscar na Receita" preenche os dados públicos pelo CNPJ. Ao sair
do campo do nome ou do CNPJ, o ERP avisa se já existe um cadastro parecido (mesmo CNPJ ou mesmo nome), com o botão
"Abrir o que já existe". O aviso não impede salvar.

Para "apagar" um cliente, use Arquivar na ficha: ele sai das listas, mas nada se perde e dá para desarquivar. CNPJ
repetido não é aceito. A busca acha por parte do nome, do nome fantasia ou do CNPJ, com ou sem acento.

## Mapa dos clientes

Clientes → aba Mapa: cada cliente (ou fornecedor, pelo filtro) num ponto do mapa, pelo endereço do cadastro. O
fundo do mapa é o do OpenStreetMap e precisa de internet. Enquanto o endereço não foi procurado, o ponto fica no centro
da cidade (tracejado); "Localizar os endereços" procura cada um na internet, um por segundo, e guarda o resultado (mudou
o endereço, ele é procurado de novo). Clique no ponto para o nome, a cidade e "Abrir" a ficha. Quem não tem cidade e UF
(nem CEP) aparece na lista embaixo do mapa.

## Catálogo de serviços

Configurações → Catálogo de serviços (Alt+3). Cada serviço tem código, nome, unidade, preço base, se exige ART, validade
em meses, se é recorrente (e de quantos em quantos meses), o checklist da execução e os documentos que gera ou exige.

A composição de custo do serviço soma horas (pelo custo da hora), deslocamento em km, materiais, equipamentos,
terceiros e a taxa da ART. A tela mostra o custo, a margem sobre o preço base e avisa quando o preço está abaixo do
custo. "Usar um modelo" traz serviços prontos (PMOC, NR-13, linha de vida, rigging e outros) para ajustar.

## Orçamentos e propostas

Orçamentos e contratos → Orçamentos (Alt+4). "Novo" pede o cliente, o título e as opções. Cada opção tem itens: do catálogo (o preço
e o custo vêm do serviço) ou livres. A tela mostra o total, o custo, a margem e o preço mínimo de cada opção; marque a
opção recomendada.

"Enviar" gera a proposta em PDF (para imprimir ou salvar) e a mensagem para mandar por WhatsApp ou e-mail. Depois de
enviado, o orçamento não muda: para mudar, use "Nova revisão", que cria a revisão seguinte e guarda a anterior.

Quando o cliente responder, use "Registrar a resposta": "Aceitou" (qual opção, quem aceitou, quando e por onde) ou
"Recusou" (com o motivo). O orçamento aceito vira contrato ("Fazer o contrato") ou OS ("Gerar OS", no menu …).

## Contratos

Orçamentos e contratos → Contratos (Alt+5). O contrato é avulso (parcelas soltas) ou recorrente (valor por período, de quantos em
quantos meses, dia do vencimento, início e fim). Os serviços do contrato vêm do catálogo. As parcelas previstas
aparecem na prévia antes de ativar.

O contrato nasce em rascunho e só o rascunho se edita. "Ativar" fixa as parcelas e, no recorrente, gera as OS do cronograma. Contrato ativo
muda por aditivo ("Fazer aditivo": valor, prazo ou serviços, com o motivo); reajuste e renovação ficam no menu …. O reajuste usa o índice escolhido (IPCA, IGP-M, INCC, INPC ou nenhum) e
o percentual do período; a renovação estende o fim. "Encerrar" ou "Cancelar" pede o motivo.

O painel dos contratos avisa quais estão perto do fim (a renovar), quais fazem aniversário de reajuste, as parcelas
vencidas e as dos próximos 30 dias.

## Ordens de serviço

Ordens de serviço (Alt+6, no menu de cima). A OS vem do contrato recorrente (gerada pelo cronograma), do orçamento aceito
ou é avulsa (chamado do cliente). "Gerar as do período" cria as OS dos contratos para os próximos 30 dias; o que já
existe não repete.

A OS abre no trabalho de campo: primeiro o checklist, o que foi feito e as fotos; os dados da OS vêm embaixo.
Na OS: data e hora previstas, responsável, o checklist do serviço, as horas de cada pessoa, os materiais, as fotos e
as não conformidades com a recomendação. "Iniciar" marca em execução. "Concluir" pede o checklist obrigatório marcado e
o relato do que foi feito. A OS concluída pode ser reaberta; a cancelada pede o motivo.

O relatório da OS (A4, para imprimir ou salvar em PDF) leva o pedido, o checklist, o que foi feito, as não
conformidades, os materiais, as horas, as fotos e as assinaturas. O custo da OS (horas e materiais) é só para você e
não sai no relatório.

## Projetos

O projeto junta todo o trabalho de um cliente num lugar só: **cliente → projeto → tudo dentro**. Abra Projetos no menu
(ou o quadro Projetos na ficha do cliente) e clique em "Novo projeto": cliente, título, responsável, local, começo,
entrega combinada, valor previsto e o calendário do cronograma (dias úteis ou corridos).

Dentro do projeto ficam as abas:

- **Resumo** (só de leitura): o % feito, o fim pelo cronograma e a entrega combinada, as etapas atrasadas, o resultado
  (receita, despesa e margem), as três próximas etapas, o que falta (documentos que os serviços pedem e parcelas
  vencidas) e o histórico. Cada quadro abre a aba onde a coisa se resolve.
- **Dados:** a ficha do projeto (título, responsável, local, datas, valor previsto, calendário) e "Gravar a ficha".
- **Cronograma:** a tabela das etapas à esquerda e o Gantt à direita, como no MS Project. "+ Etapa" e "+ Marco" criam
  linhas (cada nova depende da de cima). ⇥ recua a etapa para dentro do grupo de cima (o grupo soma as de dentro) e ⇤
  tira. Em **Predec.** use o número da linha: **2** (começa quando a 2 termina), **2II** (começa junto com a 2), **2TT**
  (termina junto) e **2+3** (3 dias depois; **2-1** adianta). As durações contam dias úteis (segunda a sexta) ou
  corridos, conforme a ficha. As datas são calculadas enquanto você edita; "Salvar o cronograma" grava. Clique numa
  linha para o detalhe: não começar antes de, começou em, terminou em ("Terminou hoje"), responsável e observação.
  Em vermelho, o **caminho crítico** (atrasar essas etapas atrasa o projeto); o losango é o marco; a linha azul é hoje e
  a tracejada vermelha, a entrega combinada. **Guardar linha de base** guarda as datas de agora; depois o Gantt mostra o
  planejado em cinza embaixo de cada barra e o Resumo diz quantos dias o projeto andou além dele.
- **Orçamentos, contratos e OS:** "Ligar" um orçamento, contrato ou OS do mesmo cliente. O que vem de um item ligado
  entra sozinho: ligue o orçamento e o contrato feito dele e as OS desse contrato aparecem no projeto. "Novo orçamento"
  e "Nova OS" já nascem ligados. Cada item fica em um projeto só. Na tela do orçamento, do contrato e da OS aparece o
  projeto dele (ou "Ligar a um projeto"); no contrato, "Criar projeto deste contrato".
- **Documentos:** os do projeto e os dos contratos, OS e orçamentos dele, e o que os serviços pedem e ainda falta.
- **Financeiro:** o contratado (parcelas dos contratos ativos e OS fora de contrato com valor), o que já venceu, o
  custo das OS (horas e materiais) e o resultado com a margem. Com o Financeiro ligado: o recebido, as contas do
  projeto e "Lançar despesa" / "Lançar receita" (material, laboratório, deslocamento, taxa da ART), que entram no
  resultado. No Financeiro, a conta nova também tem o campo Projeto.

Os botões de cima mudam a situação: Começar, Pausar (com o motivo), Retomar, Concluir (com a data da entrega), Cancelar
(com o motivo) e Reabrir. "Arquivar" tira das listas e do Hoje; nada é apagado. O Hoje mostra os projetos atrasados
e as etapas atrasadas ou que terminam nesta semana. A estrela ☆ ao lado do nome fixa o projeto no Hoje.

**Mapa dos projetos** (Projetos → aba Mapa, 1.4): cada projeto aberto no ponto do cliente dele, na cor da situação
(planejado, em andamento, pausado); marque para ver também os concluídos e cancelados. As posições são as mesmas do mapa
dos clientes, e "Localizar os endereços" vale para os dois.

## Documentos (GED)

Documentos (Alt+0) guarda as ART, os laudos, os projetos, os memoriais, os planos (PMOC, rigging), os contratos e as
propostas assinados, os certificados, as licenças e certidões (CREA, alvará), as notas e as fotos — e o que mais
precisar: o **Tipo** aceita escrever ("Boleto", "Orçamento do fornecedor"), e o tipo escrito passa a aparecer na lista e
no filtro. Cada documento tem
uma ficha — tipo, título, número, data de emissão, **vale até** e de quem é: a própria empresa, um cliente ou
fornecedor, um contrato, uma OS ou um orçamento — e o arquivo (PDF, DWG, foto, planilha, qualquer um).

"Novo documento" abre a ficha; "Escolher arquivo…" anexa. Dá para cadastrar a ficha agora (o número da ART, por
exemplo) e anexar o arquivo depois. No documento, **Nova revisão** anexa o arquivo corrigido: a revisão nova passa a
valer e a antiga continua guardada. "Ver" mostra o PDF ou a foto dentro do ERP; "Abrir" abre no programa do computador
(o DWG no programa de CAD); "Mostrar na pasta" abre o Explorador no arquivo. Os arquivos ficam no computador, fora do
banco de dados, e entram no backup.

A validade avisa 30 dias antes ("vence em breve") e depois ("vencido"), na lista e no Hoje. A lista acha por parte do
título, do número, do código, do nome do arquivo ou do cliente, com ou sem acento, e filtra pelo tipo e pela validade.
Documento que não serve mais: "Arquivar" (sai das listas e dos avisos; nada é apagado).

O cliente, o contrato, a OS e o orçamento têm o quadro **Documentos** na própria tela. No contrato, na OS e no
orçamento, ele mostra o que os serviços pedem (os documentos que o serviço gera ou exige no catálogo, e a ART quando o
item exige ART): ✓ o que já está anexado, ○ o que falta, com "Anexar" já com o nome. No cliente aparecem também os
documentos dos contratos, das OS e dos orçamentos dele.

## Financeiro

O Financeiro é um complemento com instalador próprio (Eng ERP Financeiro). Sem ele, a tela Financeiro mostra o que
está a faturar: parcelas previstas dos contratos e OS concluídas com valor. Com ele, as telas do Financeiro abrem
dentro do ERP: contas a receber e a pagar, baixas, contas e caixa, despesas fixas, fluxo de caixa, conciliação pelo
extrato OFX, cobrança dos atrasados, impostos do regime, DRE e o pacote do contador.

Desde o Financeiro 1.4 são seis abas: **Resumo · A receber · A pagar · Conciliação · Cobrança · Relatórios**. A pagar
tem Contas a pagar e Despesas fixas; Relatórios tem Impostos, DRE e Contador. As **contas (banco e caixa) e o plano de
contas** se ajustam uma vez, então moram na engrenagem: Configurações → Financeiro → Contas e plano de contas.

Impostos e retenções ficam em tabelas com data de início (Financeiro → Relatórios → Impostos): quando a lei muda, cadastre a linha
nova a partir do dia em que vale; os meses de antes continuam com a regra antiga.

## Passo a passo: do pedido ao dinheiro

O caminho de um serviço, do pedido do cliente até o dinheiro na conta:

1. **Cliente:** Clientes → Novo (ou ele já veio do Eng CRM). Com o CNPJ, "Buscar na
   Receita" preenche o resto. Na ficha do cliente, "Novo projeto" abre o projeto do trabalho; o orçamento, o contrato,
   as OS, os documentos e as contas dele ficam dentro do projeto.
2. **Orçamento:** Orçamentos e contratos → Orçamentos → Novo. Escolha o cliente, dê um título e traga os itens do catálogo ("+ Do
   catálogo") ou deixe a IA sugerir pelo pedido ("Sugerir pelo pedido…"). Confira a margem e o preço mínimo de cada
   opção e preencha o prazo e as condições de pagamento. Salve.
3. **Proposta:** "Enviar" gera o PDF e a mensagem para o WhatsApp ou o e-mail. Mandou, o orçamento fica travado; para
   mudar, "Nova revisão" cria a revisão seguinte.
4. **Aceite:** quando o cliente responder, "Aceitou" (qual opção, quem, quando e por onde) ou "Recusou" (com o motivo).
5. **Contrato ou OS:** no orçamento aceito, "Gerar contrato" (serviço que se repete: PMOC, manutenção, RT) ou "Gerar
   OS" (serviço de uma vez). O contrato nasce em rascunho: confira a vigência, o valor, o dia do vencimento e o
   reajuste, veja a prévia das parcelas e clique em "Ativar".
6. **Execução:** menu Ordens de serviço. O contrato recorrente gera as OS sozinho ("Gerar as do período"). Na
   OS, "Iniciar", marque o checklist, aponte as horas e os materiais, tire as fotos, escreva o que foi feito (ou
   "Sugerir o relato") e "Concluir". O relatório sai em PDF para o cliente. A ART, o laudo e o que mais o serviço
   gera vão no quadro Documentos do contrato ou da OS (ele mostra o que falta).
7. **Cobrança:** com o Financeiro, as parcelas do contrato e as OS concluídas com valor viram contas a receber
   sozinhas. Lance a nota emitida no título, registre o pagamento ("Receber" no título) ou importe o extrato do banco em Conciliação. O que
   atrasar aparece em Cobrança, com a mensagem pronta.
8. **Resultado:** na tela do contrato, "Resultado até hoje" mostra o faturado, o recebido, o custo das OS (horas e
   materiais) e a margem. No Financeiro, o DRE do mês e do ano.

## Integração com o Eng CRM

Orçamentos e contratos → Do Eng CRM. No Eng CRM, abra Configurações → Integração com o Eng ERP e clique para abrir a porta; copie o
endereço e a chave para esta tela e clique em Ligar. Com a integração ligada, o ERP conversa a cada minuto, e
"Conversar agora" faz na hora.

Na primeira conversa vêm os clientes e o catálogo do CRM. Depois, a caixa de entrada recebe as vendas fechadas no CRM
("Abrir contrato" ou "Abrir OS" criam o rascunho) e os pedidos "Orçar no ERP" ("Fazer o orçamento"). Nada vira
documento sozinho. A oportunidade perdida aparece só para saber ("Ciente").

O ERP avisa o CRM quando o orçamento é enviado, aceito ou recusado (a oportunidade anda no funil), quando o contrato
fica ativo ou termina, quando a OS é concluída e quando a fatura atrasa ou é paga. Aviso que não chegou fica na fila;
"Mandar de novo" no aviso com erro.

Desde a 1.6 o **ERP é o dono do catálogo e do preço**: a cada conversa ele manda ao Eng CRM o catálogo (lá fica só
para ler) e os contratos ativos (a carteira de lá mostra), e traz os dados da empresa. O serviço novo é feito aqui, em
Configurações → Catálogo de serviços; o preço da oportunidade sai do "Orçar no Eng ERP". No menu "…" do cliente, "Abrir
no Eng CRM" leva à ficha do mesmo cliente lá (e o "Abrir no Eng ERP" de lá chega aqui).

Na primeira vez que o ERP liga ao Eng CRM, se o antigo **Eng Gestão** tiver dados, aparece uma janela com quantos
contratos ativos e contas em aberto ele tem: "Importar agora" traz os contratos como rascunho a partir do mês que vem
(confira e ative) e as contas em aberto para o Financeiro. A janela aparece até a importação ser feita, uma vez só.

## IA local e Prumo

Configurações → IA local: escolha e baixe o modelo, que roda neste computador, sem internet depois. Se o
Eng CRM já baixou um modelo, "Usar este" aproveita o mesmo arquivo, sem baixar de novo.

O Prumo (Ctrl+J ou o botão na barra de cima) tira dúvidas sobre o ERP e faz coisas por você: procura clientes,
orçamentos, contratos, OS, projetos ("quais projetos estão atrasados?") e documentos ("quais laudos vencem este
mês?"), mostra os resumos, cadastra e edita
clientes, gera as OS do período e abre a tela certa.
Antes de gravar ou arquivar, ele mostra o que vai fazer e espera você confirmar.

## Ajuda

F1 (ou o "?" no alto) abre este manual dentro do ERP: as seções ficam do lado, a busca acha as palavras em qualquer
seção (com ou sem acento) e "Perguntar ao Prumo" abre o assistente para o que o manual não responder.

## Sugestões da IA

A IA local só sugere: nada é gravado sem você. Cada sugestão funciona também sem a IA instalada (mais simples), e a
tela diz de onde ela veio.

- **Orçamento → Sugerir pelo pedido…** (abaixo dos itens): cole o pedido do cliente como ele escreveu; a sugestão traz
  os serviços do catálogo e as quantidades. Marque os que quer, ajuste a quantidade e clique em "Adicionar os
  marcados" (cada um vem do catálogo, com preço e custo de hoje).
- **Orçamento → Sugerir a apresentação** (em Textos da proposta): um texto para o começo da proposta, feito com o
  cliente, os itens, o preço, o prazo e as condições já salvos. "Usar este texto" põe no campo; depois salve.
- **OS → Sugerir o relato** (em O que foi feito): o relato a partir do checklist, das horas, dos materiais e das
  não conformidades salvos.
- **Contrato → Resumir o contrato** (ao lado dos valores): o que é, quanto, até quando e o que pede atenção; "Copiar"
  para mandar ao cliente.
- **Financeiro → nova conta → Ler a nota (XML ou PDF)**: o XML da NF-e ou da NFS-e é lido por inteiro; do PDF saem
  CNPJ, valor, datas e número, e a IA completa o nome de quem emitiu. Foto ou PDF escaneado não dá para ler: digite.

A sugestão parte do que está **salvo**: salve antes de pedir.

## Backup

Configurações → Backup: o backup automático roda uma vez por dia com o programa aberto, e "Fazer backup
agora" faz na hora. Os arquivos ficam em Documentos\Eng ERP\backups. Os arquivos anexados (documentos e fotos das OS)
vão junto, na pasta "arquivos" do backup.
