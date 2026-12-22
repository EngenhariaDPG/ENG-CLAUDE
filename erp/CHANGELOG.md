# Changelog do Eng ERP

## 1.26.1 — 2026-12-22 (com o Eng Campo 1.11.0)

Fase 32 do acabamento (`docs/acabamento/fase-32.md`, F32-R01 a F32-R04). O Denys formatou o computador; os cadastros
estavam só no celular.

- **Eng Campo 1.11 → Ajustes → Enviar tudo para um computador novo:** manda de novo ao ERP pareado agora tudo o que
  o celular guarda, mesmo o que já tinha ido para o computador antigo. No ERP: Equipamentos → Vindos do celular →
  Aceitar tudo. A mudança que cita um cadastro que só o computador antigo tinha fica no celular, com o motivo.
- **Eng Campo 1.11 → Ajustes → Cópia de segurança:** tudo o que o celular guarda num arquivo JSON (sem a chave do
  pareamento), aberto no compartilhar do Android.
- **Eng Campo 1.11:** antes de a sincronia trocar a cópia do celular por uma com menos cadastros (um ERP vazio), a
  cópia de agora fica guardada.
- **ERP:** a vistoria que cita fotos do cofre do computador antigo entra sem elas; as observações dizem quantas.

## 1.26.0 — 2026-12-21

Fase 31 do acabamento (`docs/acabamento/fase-31.md`, F31-R01 e F31-R02). Pedido do Denys: uma aba que agrupa as
vistorias e gera o relatório de todas as vistorias por período.

- **Equipamentos → Vistorias:** as vistorias do período (o mês atual ao abrir), com os filtros por cliente, obra e
  equipamento, a busca e os totais. As abas agrupam por cliente, obra, equipamento ou mês. A linha abre a vistoria.
- **Relatório do período:** um PDF com o resumo (a empresa, o RT, o período, os filtros, os totais e uma tabela por
  grupo) ou com o resumo e o relatório completo de cada vistoria logo depois, num arquivo só.

## 1.25.0 — 2026-12-17 (com o Eng CRM 2.52.0)

Fase 24 do acabamento, segunda entrega (F24-R07 na ficha da obra).

- **Atualizar dados** da obra de Juiz de Fora também procura o número do CNO no Diário Oficial do município (Atos do
  Governo), com a data, o tipo do ato, o trecho e o link. O Raio-X da obra cita esses atos nas evidências.
- **Correção:** as dicas das buscas de Obras e da Ajuda e o campo Seção do modelo de inspeção cortavam o texto em
  1366 px; ficaram mais curtas (o campo Seção, mais largo).

## 1.24.0 — 2026-12-13 (com o Eng CRM 2.51.0)

Fase 23 do acabamento, primeira entrega (F23-R01, F23-R02 e F23-R08 na ficha da obra).

- **Atualizar dados** também traz o prédio no ponto (área do contorno, tipo e andares, do OpenStreetMap), as obras
  federais em execução na cidade (Obrasgov.br) e os diários oficiais que citam o número do CNO.
- O Raio-X da obra cita essas fontes nas evidências.
- As mensagens de fonte fora do ar ficaram mais claras ("IBGE: sem acesso", em vez de "a o IBGE").

## 1.23.0 — 2026-12-12

Fase 22 do acabamento, requisitos F22-R01 a F22-R06 (pedido do Denys em 12/12).

- **O lugar da obra na ficha:** o ponto no satélite e no mapa, com "Acertar o ponto" por um clique (com auditoria).
  Sem o GPS, o ERP procura o endereço no OpenStreetMap.
- **A data da foto de satélite** no ponto, com a resolução e de quem é a foto (metadados públicos do Esri).
- **Mais de um fornecedor de satélite:** Esri (padrão, sem chave), Mapbox e Google, em Configurações, Mapas e satélite.
- **As fotos antigas do lugar**, uma por data, pelo arquivo Wayback do Esri.
- **Os dados públicos do lugar:** o município do IBGE com a população, a altitude e o endereço do ponto.
- **O Raio-X da obra**, como o dos leads: evidências numeradas e o texto da IA local, ou por regras sem a IA.

## 1.22.0 — 2026-12-12 (com o Eng CRM 2.50.0)

Fase 21 do acabamento, requisitos F21-R01 a F21-R03 (pedido do Denys em 12/12).

- **O topo tem o botão Áreas:** abre as telas em blocos, de qualquer tela, com o ícone da área e a tecla Alt+número.
  Esc, um clique fora ou a escolha de uma tela fecha. Ao lado do botão fica o nome da tela aberta.
- O grupo "Orçamentos e contratos" saiu do topo e virou uma seção do painel.
- A tela Hoje não muda: os blocos com o número e a lista "Precisa de você" com a ação.

## 1.21.0 — 2026-12-12 (com o Eng Campo 1.10.0)

Fase 20 do acabamento, requisitos F20-R01 e F20-R02 (pedido do Denys em 12/12).

- **Modelos prontos da locação completos:** o elevador de cremalheira ganha a base, o prumo da torre, a tração
  (pinhões, roletes, freios dos motores, redutores), a descida de emergência, os pavimentos e o teste de carga; a mini
  grua e o balancim ganham a laje de apoio, os terminais dos cabos e os dispositivos que faltavam.
- **Novo pronto: grua de torre** — fundação, torre, lança e contralança, cabos, mecanismos, limitadores de carga e de
  momento, anemômetro, acesso e operação.
- As perguntas que a obra resolve (a laje, a área isolada, as plataformas, a fundação, o sinaleiro) já vêm com a obra
  como responsável. O modelo que você já copiou de um pronto não muda; use o pronto de novo para ter os itens novos.

## 1.20.1 — 2026-12-12 (com o Eng Campo 1.9.1 e o Eng CRM 2.49.1)

- **Correção:** no Eng Campo 1.9.0 (no Galaxy A57) os ícones das áreas sumiram. A política de segurança dos apps
  recusava as cores postas numa tag de estilo criada na hora; agora cada ícone leva as cores no próprio elemento. O
  mesmo valia para o menu e os blocos do ERP e do CRM instalados. Novo `fase19.py` confere com essa política.

## 1.20.0 — 2026-12-12 (com o Eng Campo 1.9.0 e o Eng CRM 2.49.0)

Fase 19 do acabamento, requisitos F19-R01 a F19-R03 (pedido do Denys em 11/12).

- **Hoje abre nos blocos das áreas:** Projetos, Clientes, Orçamentos, Contratos, Ordens de serviço, Equipamentos,
  Obras, Vindos do celular, Modelos de checklist, Documentos e Financeiro. O bloco mostra o número que pede ação
  (projetos atrasados, parcelas vencidas, OS de hoje, inspeções atrasadas ou perto de vencer, mudanças do celular,
  documentos vencidos, a receber vencido); a borda em destaque é o que precisa de você, e o ponto vermelho, o vencido.
- **Ícones próprios com uma cor por área** (a betoneira dos equipamentos, a obra com grua, o capacete das OS…), no
  claro e no escuro, no menu do topo e no Eng Campo.
- A lista "Precisa de você", os fixados, os recentes e o a receber em 30 dias continuam embaixo dos blocos.

## 1.19.0 — 2026-12-11 (com o Eng Campo 1.8.0)

Fase 18 do acabamento, requisitos F18-R01 a F18-R04 (pedido do Denys em 11/12).

- **Quem resolve a pendência:** cada pendência é do dono do equipamento (a locadora, pelo nome) ou da obra. Na
  pergunta não conforme, na pendência fora do checklist e nas pendências da última visita, o Denys troca com um
  toque. As pendências que já estavam abertas ficam do dono do equipamento.
- **O padrão no modelo:** no editor de perguntas, "Pendência de: dono do equipamento ou obra". A inspeção começa
  com esse padrão.
- **O resumo separado:** o relatório completo separa "Pendências de <dono>" e "Pendências da obra", e cada pendência
  diz o responsável.
- **O relatório da obra:** no cadastro da obra, "Relatório da obra: completo ou só a parte da obra". Com "só a parte
  da obra", a inspeção ganha o botão "Relatório da obra" (no ERP e no celular), com só as perguntas e as pendências
  da obra. O relatório completo continua indo para o dono do equipamento.
- Por dentro: coluna `responsavel` na pendência e `relatorio_so_da_obra` na obra (migração 0021); comando
  `equipamento_inspecao_relatorio_da_obra`.

## 1.18.0 — 2026-12-10 (com o Eng Campo 1.7.0)

Fase 16 do acabamento, requisitos F16-R01 a F16-R04 (pedidos do Denys em 08/12 e 10/12).

- **As pendências da última visita primeiro:** a inspeção (no ERP e no celular) começa por elas, da mais nova à mais
  antiga, com a data, a observação e as fotos de quando abriram. Cada uma pede "Corrigido" ou "Ainda pendente"; o
  "Concluir" espera todas. No celular, um aviso diz quando a última inspeção ainda espera a importação no ERP.
- **O histórico no celular:** a ficha do equipamento mostra as inspeções e os laudos do ERP, com a data, o número e a
  situação. O PDF desce na primeira vez que o Denys abre e fica no celular; fora do escritório, desce na sincronia.
- **O laudo técnico no celular:** "Laudo técnico" na inspeção, com a conclusão, o parecer e as recomendações,
  começando pela sugestão (a mesma do ERP). O PDF sai no celular, com o número provisório até o ERP numerar; ao
  aceitar em "Vindos do celular", o ERP dá o LAU e o celular passa a usá-lo.
- **Os modelos de checklist no celular:** o ícone Modelos, o modelo novo do zero ou de um pronto, com as perguntas,
  as assinaturas, o relatório e o laudo em blocos (os temas e as imagens do ERP) e a prévia em PDF. Com o modelo, o
  tipo de equipamento novo, que o equipamento novo já pode usar. Tudo entra pelo "Vindos do celular".
- Por dentro: mudanças `laudo`, `modelo_novo`, `modelo_editado` e `tipo_novo` (migração 0020); a cópia do celular
  leva o histórico, os laudos, todos os modelos, os temas e a biblioteca de imagens; comando nativo `previa_modelo`.

## 1.17.0 — 2026-12-08 (com o Eng Campo 1.6.0)

Fase 15 do acabamento, requisitos F15-R01 a F15-R05 (pedido do Denys em 08/12: o celular mais independente).

- **Eng Campo 1.6, a tela de ícones:** o app abre com Equipamentos, Clientes, Obras, Inspeções, Para enviar e Ajustes.
  "Para enviar" mostra quantos itens esperam. O "‹" do alto e o voltar do Android voltam uma tela.
- **Clientes no celular:** a lista com a busca, a ficha (os equipamentos e as obras do cliente), o cadastro novo com
  o CNPJ, o telefone, o e-mail, a cidade e a UF, e a correção. O celular não guarda CPF.
- **Obras com o GPS:** "Usar a minha localização" guarda o ponto e, com internet, preenche a rua, a cidade e a UF
  (OpenStreetMap); o Denys confere. Sem internet, fica só o ponto. A ficha da obra tem "Abrir no mapa". O ERP guarda
  o ponto na obra (migração 0019).
- **Equipamentos:** "Corrigir" fica no alto da ficha e troca também o dono. O equipamento, o cliente ou a obra que
  ainda não foi enviado é corrigido na própria fila.
- **Inspeções no celular:** as feitas no celular e as três últimas de cada equipamento no ERP. Abrir mostra as
  respostas e o PDF. "Corrigir" reabre a tela da inspeção: a da fila muda à vontade; a do ERP vira uma correção em
  "Vindos do celular". Ao aceitar, o ERP guarda a versão anterior na auditoria, acerta as pendências (a pergunta que
  deixou de ser não conforme fecha a dela; a que passou a ser abre uma) e grava o PDF como revisão nova.
- Correção: as fotos das pendências fora do checklist (1.16) agora sobem na sincronia do celular.
- Por dentro: mudanças `cliente_editado` e `inspecao_corrigida`, `inspecoes_correcao.rs`, `navegacao.svelte.ts`,
  plugins `geolocation` e `opener` no Eng Campo.

## 1.16.0 — 2026-12-07 (com o Eng Campo 1.5.0)

Fase 14 do acabamento, requisitos F14-R01 e F14-R02 (pedido do Denys em 07/12, depois de testar a 1.15).

- **O resumo das pendências no fim:** o relatório da inspeção termina com a lista numerada das pendências em aberto
  (as novas e as que continuam, com a data de abertura). Sem pendência, diz "Nenhuma pendência em aberto.". É o
  bloco "Resumo das pendências", antes das assinaturas; os modelos já gravados ganharam o bloco (migração 0018).
- **A pendência fora do checklist:** na inspeção (no ERP e no Eng Campo), "Acrescentar pendência" abre uma pendência
  que o checklist não pergunta. A categoria é uma seção do checklist ou uma nova; ela vai antes do texto
  ("Guarda-corpo: Corrimão solto"). A pendência abre com a inspeção e aparece entre as abertas na seguinte.
- Instale o Eng Campo 1.5.0 junto: o 1.4 não conhece o bloco novo do relatório.
- Por dentro: `Bloco::ResumoPendencias`, `NovaInspecao.fora_do_checklist`, `PendenciaForaDoChecklist.svelte`.

## 1.15.0 — 2026-12-07 (com o Eng Campo 1.4.0)

Fase 13 do acabamento, requisitos F13-R01 a F13-R03 (pedido do Denys em 07/12: inspecionar com o celular desde o
primeiro uso, antes de parear com o computador).

- **Eng Campo 1.4, começar sem o computador:** na tela de parear, "Começar sem o computador" libera o celular. A
  empresa, o responsável técnico e o CREA são opcionais e vão para o relatório em PDF do celular. A lista avisa o modo
  sem computador, e "Para enviar" diz que o envio começa ao parear.
- **Os oito modelos prontos no celular:** no equipamento novo, o tipo pode ser um modelo pronto (elevador, balancim,
  grua, betoneira e os outros). A inspeção segue as perguntas, as assinaturas e o relatório dele. Depois de parear,
  some o pronto que um tipo do ERP já usa.
- **O envio ao parear:** o celular sincroniza logo depois do pareamento, sem esperar o toque. O cliente, a obra, o
  equipamento e a inspeção chegam em "Vindos do celular", como as mudanças da rua.
- **No ERP, ao aceitar:** o equipamento de modelo pronto entra no tipo que já usa esse modelo. Sem esse tipo, o ERP
  cria o modelo (cópia do pronto) e o tipo, com a auditoria. A inspeção fica com o modelo do tipo.
- Por dentro: `EquipamentoDoCelular.modelo_pronto`, `app/src/erp/gerado/modelos_prontos.json` (gerado do Rust),
  `app/src/campo/prontos.ts`; nenhuma migração.

## 1.14.0 — 2026-12-03

Fase 12 do acabamento, requisitos F12-R01 a F12-R04 (pedido do Denys em 03/12: o laudo técnico completo, gerado a
partir da inspeção, com o modelo que ele edita).

- **O laudo técnico da inspeção:** na inspeção, "Laudo técnico" abre o laudo. A conclusão (apto, apto com restrição
  ou inapto), o parecer e as recomendações, com a prévia em PDF ao lado. O laudo novo começa pela sugestão da
  inspeção: sem pendência aberta, apto; com pendência, apto com restrição e uma recomendação por pendência.
- **Emitir:** o laudo ganha o número LAU-ano-sequência e o PDF vai para os documentos do cliente (tipo laudo), como o
  relatório da inspeção. Emitir de novo mantém o número e cria a revisão nova do mesmo documento. Nada é apagado.
- **O modelo do laudo:** a ficha do modelo de checklist ganha a parte "Laudo técnico", com os mesmos blocos e o tema
  do relatório, mais o bloco "Conclusão" e as variáveis `{laudo}`, `{conclusao}` e `{norma}`. O laudo padrão traz o
  objetivo, as normas, a metodologia, o resultado, as não conformidades, a conclusão, o registro fotográfico e as
  assinaturas. A prévia mostra o relatório ou o laudo.
- **Na ficha do equipamento:** cada inspeção mostra o número do laudo e a conclusão; o alto da ficha mostra o último.
- Por dentro: migração 0017 (`equipamento.laudo`), comandos `equipamento_laudo_*`; o Eng Campo continua 1.3.0 (o
  laudo é só do ERP).

## 1.13.0 — 2026-12-03 (com o Eng Campo 1.3.0)

Fase 11 do acabamento, requisitos F11-R01 a F11-R07 (pedidos do Denys em 29/11 e 02/12: os modelos de checklist
feitos por ele, o relatório do jeito dele, com o logo, e os temas).

- **Equipamentos → Modelos de checklist:** os modelos com o nome, a norma, as seções e as perguntas. Cada pergunta tem
  o formato da resposta: conformidade, medição (o número com a unidade e a faixa aceitável), sim ou não (com a
  resposta certa), lista ou texto; a referência da norma, a ajuda e a foto obrigatória. As perguntas sobem, descem,
  copiam e saem. O modelo pede as assinaturas (o papel e se é obrigatória). Copiar e arquivar; nada é apagado.
- **O relatório montado com blocos:** cabeçalho, imagens (até três lado a lado), título, dados (escolhidos, em 1 a 3
  colunas), checklist (pelas seções, com a referência, a observação e as fotos), pendências, fotos, texto livre,
  assinaturas, filete e página nova. O título, o texto e o rodapé aceitam `{equipamento}`, `{data}`, `{obra}`… A
  prévia em PDF, com dados de exemplo, refaz a cada mudança.
- **Temas (F11-R07):** a cor principal e, nos títulos, nos subtítulos e no texto comum, a fonte (Helvetica, Times ou
  Courier), o tamanho, a cor e o negrito. Sete temas prontos; "Salvar como meu tema" guarda o seu com um nome.
- **Imagens:** a biblioteca do relatório (o logo, o selo do CREA, o carimbo; PNG ou JPEG) e o logo do cliente na ficha
  do cliente (aba Equipamentos).
- **O tipo de equipamento escolhe o modelo:** a inspeção nova começa pelas perguntas dele e o PDF sai pelos blocos
  dele. Sem modelo, tudo continua como antes.
- **Oito modelos prontos por norma:** betoneira, mini grua, guincho de coluna, elevador de cremalheira, balancim e
  andaime suspenso, linha de vida, vaso de pressão (NR-13) e PMOC. Confira cada um antes do primeiro uso.
- **A tela da inspeção e o Eng Campo 1.3:** a medição com o teclado de números e a faixa, o sim ou não, a lista e o
  texto; a assinatura com o dedo (nome e cargo, sem CPF); o "Concluir" espera as fotos e as assinaturas obrigatórias.
  O PDF do celular sai pelo modelo, com o tema, o logo do cliente e as assinaturas.
- Por dentro: migração 0016 (`equipamento.modelo_checklist`, `imagem_relatorio`, `tema_relatorio`, `logo_cliente`;
  `tipo.modelo_id`; `inspecao.modelo_id` e `assinaturas`), comandos `equipamento_modelo_*`, `equipamento_imagem_*`,
  `equipamento_tema_*` e `equipamento_logo_cliente_*`.

## 1.12.0 — 2026-11-29

Fase 10 do acabamento, requisito F10-R07: os preços de referência do SINAPI (Caixa).

- **Catálogo → Importar o SINAPI:** escolha o pacote do mês baixado no site da Caixa (o zip ou a planilha
  "SINAPI_Referência"). O ERP lê os insumos e as composições, com e sem desoneração, de todas as UFs. Os meses
  anteriores ficam guardados.
- **Buscar no SINAPI** na composição do serviço e do item do orçamento: pelo código ou pela descrição, com a UF e a
  desoneração (lembradas no computador). "Usar" põe a linha com o código, a descrição, a unidade, o preço e o mês de
  referência.
- Por dentro: migração 0015 (`catalogo.sinapi_item`, `catalogo.sinapi_importacao`), comandos `sinapi_importar`,
  `sinapi_estado` e `sinapi_buscar`.

## 1.11.0 — 2026-11-28 (com o Eng Campo 1.2.0)

Fase 9 do acabamento, requisitos F9-R01 e F9-R02 (pedido do Denys em 28/11: "Cadastro nacional de obras, quero
adicionar esses dados também" — para conferir a situação das obras).

- **Número do CNO na obra:** o campo "Número do CNO" na ficha da obra, na janela de obra nova e no celular (Eng
  Campo 1.2). Aceita com ou sem a máscara e mostra como a Receita (`00.000.00000/00`). O mesmo número em duas obras é
  recusado.
- **Conferir no CNO:** a ficha da obra mostra o que o Cadastro Nacional de Obras diz (a situação, desde quando, o
  início e o responsável). A ação "Conferir no CNO" (na ficha e na lista das obras) baixa o arquivo aberto da Receita
  em segundo plano, com o andamento e "Parar"; o ERP também confere sozinho uma vez por semana. A cópia do arquivo
  fica no computador e serve enquanto a Receita não muda (o Eng CRM usa a mesma).
- **O Hoje avisa** de cada obra com equipamento que ficou paralisada, suspensa, encerrada ou nula no CNO, e do número
  que não está no cadastro ("Não encontrado no CNO"). Se a Receita não responde, o erro fica anotado e a última
  conferência boa continua valendo.
- Por dentro: migração 0014 (colunas `cno*` na obra e nos ajustes), crate novo `eng-cno`, comandos
  `obra_cno_conferir`, `obra_cno_estado` e `obra_cno_parar`.

## 1.10.0 — 2026-11-27 (com o Eng Campo 1.1.0)

Fase 8 do acabamento, requisitos F8-R11 a F8-R14 (pedido do Denys em 27/11: "presciso de mais autonomia no app
de celular… imagine que eu esteja na rua… não tenha como cadastrar uma obra antes de ir lá").

- **Eng Campo 1.1 — criar e mudar na rua, sem internet:** "Novo equipamento" (com um cliente do ERP ou um cliente
  novo, só com o nome, e a obra do ERP ou uma obra nova, com a liberação inicial) e "Nova obra". O equipamento novo
  já pode ser inspecionado na mesma visita, com o PDF. Na ficha do equipamento: levar para outra obra, marcar a
  saída, corrigir a ficha e corrigir a obra. O celular mostra a ficha já com a mudança até o ERP importar.
- **Vindos do celular (Equipamentos → Vindos do celular):** a sincronia só guarda; nada muda nas fichas antes de você
  aceitar. Em cada coisa nova, "Criar novo" ou "É o mesmo que" uma ficha parecida que o ERP já tem (pelo nome ou pelo
  número de série). "Aceitar tudo" grava na ordem certa (clientes, obras, equipamentos, idas, saídas, correções,
  arquivos e inspeções) e mostra o motivo do que ficou esperando. "Recusar" arquiva junto o que depende. O Hoje avisa.
- **Arquivos do equipamento:** a aba **Arquivos** na ficha do equipamento, para a ART de instalação, o livro do
  equipamento, o manual e outros (os tipos "Livro do equipamento" e "Manual" entram na lista). Os arquivos vão para o
  celular na sincronia e abrem na obra, sem internet. No celular dá para anexar uma foto ou um arquivo ao equipamento.
- O celular passa a receber também os equipamentos fora de obra (para levar a uma obra pela rua), os clientes, os
  tipos e as obras.
- Por dentro: migração 0013 (`equipamento.mudanca_campo`), rotas `POST /campo/mudancas`, `POST /campo/arquivo` e
  `GET /campo/arquivo/{revisão}` no servidor de campo, e as funções `*_na_transacao` (a importação grava pelas mesmas
  funções das telas, com a auditoria, numa transação só).

## Eng Campo 1.0.5 — 2026-11-27 (só o aplicativo do celular; o Eng ERP fica 1.9.0)

- Correção: no Android 15 o cabeçalho do Eng Campo ficava por baixo da barra de notificações (o relógio e os ícones
  em cima dos botões) e a barra de navegação ficava clara. Agora a tela começa abaixo da barra de notificações e
  termina acima da barra de navegação (e do teclado, quando ele abre); as duas barras ficam escuras, com ícones claros.
- O pareamento pela câmera (1.0.4) funcionou no Galaxy M52.

## Eng Campo 1.0.4 — 2026-11-27 (só o aplicativo do celular; o Eng ERP fica 1.9.0)

- Correção: "Ler o código QR" abria a câmera e voltava com o erro do Java "Attempt to invoke virtual method…". A
  leitura agora é feita pelo próprio Eng Campo (a câmera abre na tela do aplicativo, com a moldura e o
  **Cancelar**); o componente de leitura de código de barras do Tauri saiu. O Android pede a permissão da câmera na
  primeira leitura.
- Conferido no teste da fase 8: uma câmera simulada mostra o código QR de verdade da tela do ERP e o Eng Campo pareia.

## Eng Campo 1.0.3 — 2026-11-27 (só o aplicativo do celular; o Eng ERP fica 1.9.0)

- O pareamento mostra o que acontece depois da câmera: "Código lido. Conectando ao Eng ERP em …" (até 20 s) e, se
  o celular não alcança o ERP, o erro fica na tela (não some), com o que conferir: o mesmo Wi-Fi, o servidor de campo
  ligado, o firewall do Windows (rede "Privada") e o teste pelo navegador do celular; botão **Tentar de novo**.
- O texto lido pela câmera aparece no campo do código.

## Eng Campo 1.0.2 — 2026-11-27 (só o aplicativo do celular; o Eng ERP fica 1.9.0)

- Correção: "Ler o código QR" dava o aviso "[object Object]" e a câmera não abria. O Eng Campo agora pede a
  permissão da câmera ao Android antes de ler; negada de vez, abre as configurações do aplicativo e diz o que fazer.
- A leitura mostra a moldura e o botão **Cancelar** por cima da câmera (antes não havia como sair sem ler um código).
- Os avisos de erro dos recursos do celular (câmera, compartilhar) aparecem em texto, nunca "[object Object]".
- Atualiza por cima do 1.0.1 (a mesma assinatura); os dados guardados no celular continuam.

## 1.9.0 — 2026-11-26

**Fase 8: inspeção de equipamentos em obra, pelo celular** (`docs/acabamento/fase-8.md`). Migrações 0010 a 0012
(schema novo `equipamento`); nada do que existe muda.

- **Equipamentos e obras:** o equipamento é da locadora (o cliente), tem o tipo, os dados de placa e os campos
  próprios do tipo, e passa por uma obra de cada vez, com o histórico (entrada, liberação inicial, saída). A obra tem a
  construtora e o contato no canteiro. A ficha do cliente ganha a aba Equipamentos.
- **Periodicidade livre** ("a cada N dias, semanas ou meses", 1 mês por padrão), contada da liberação inicial e da
  última inspeção feita; para quando o equipamento sai da obra.
- **Calendário das inspeções** do mês, agrupado por obra, nas cores de situação; a atrasada aparece hoje. O Hoje e o
  sininho avisam as atrasadas e as que vencem nos próximos 7 dias (o número muda nas Configurações). O calendário sai
  também em iCalendar (.ics): "Baixar o calendário" e o link para o Mitra, o Google Agenda ou o Outlook assinarem.
- **A inspeção:** o checklist (o do equipamento ou, na primeira vez, o modelo do tipo) com conforme / não conforme /
  não se aplica, observação, fotos, acrescentar, mudar de ordem e tirar itens. O item não conforme vira **pendência**,
  que volta em cada inspeção até "Corrigido". A tela é a mesma no computador e no celular.
- **Relatório em PDF** de cada inspeção, um por equipamento, com a locadora, a obra, a construtora, o equipamento, o RT
  com o CREA, cada item com as fotos e as pendências; vai sozinho para os documentos da locadora. Título, rodapé e
  logotipo nas Configurações → Inspeções.
- **Personalização:** os tipos de equipamento (campos próprios de texto, número, data ou escolha; checklist modelo;
  periodicidade padrão) e o checklist montado no equipamento guardado como modelo do tipo.
- **Eng Campo (novo, Android):** o aplicativo do celular do RT. Pareia pelo código QR (Configurações → Eng Campo
  (celular)), leva os equipamentos para a obra, faz a inspeção sem internet, gera o PDF no celular e compartilha por
  e-mail ou WhatsApp; no Wi-Fi do escritório, manda as inspeções (uma vez só, mesmo se mandar de novo).
- Correção: a tela do documento com arquivo tinha duas ações principais.

## 1.8.0 — 2026-11-21

**Banho de loja, fase 7: instalador e primeira abertura** (ADR 0049, `docs/acabamento/fase-7.md`). Nenhum dado muda.

- **Assistente da primeira abertura:** a empresa (com os dados do Eng CRM quando a integração está ligada), o custo
  da hora, o catálogo a partir dos modelos, os clientes (trazer do Eng CRM ou cadastrar) e a tela inicial. Abre
  sozinho só na primeira abertura; quem já usa não é interrompido. Pular ou terminar marca como feito; Configurações
  → Primeira abertura abre de novo.
- **Instalador com a mesma cara do Eng CRM:** imagens no mesmo desenho, com as camadas e o índigo do ERP;
  boas-vindas em três linhas; cada etapa acima da barra ("Baixando o banco de dados, 4 de 5"); "Abrir o Eng ERP"
  marcado no fim; a desinstalação abre dizendo onde os dados ficam. A nota de como ligar ao Eng CRM ficou curta.
- **Tela de abertura igual à do Eng CRM**, com a etapa no mesmo texto.
- Financeiro 1.6.0 (instalador novo).

## 1.7.0 — 2026-11-20

**Banho de loja, fase 6: o mesmo visual nos dois programas** (ADR 0049, `docs/acabamento/fase-6.md`). Nenhum dado muda.

- **Criar numa janela curta:** Novo cliente, Novo projeto, Novo orçamento, Novo contrato e Nova OS abrem uma janela só
  com os campos mínimos (o cliente e o título; no contrato, o que o rascunho pede) e, ao criar, abrem a ficha, onde o
  resto se completa. O cliente novo mantém "Buscar na Receita" e o aviso de cadastro parecido. Da ficha do cliente,
  o cliente vem travado; de dentro do projeto, vem dele e a coisa nova fica ligada ao projeto. Os endereços antigos
  (`#/orcamentos/novo`…) e o Ctrl K abrem a mesma janela.
- **Listas no mesmo molde** (Orçamentos, Contratos, OS, Clientes, Catálogo, Documentos, Projetos, Custo da hora): o
  título com uma linha de explicação, a busca à esquerda, uma ação principal à direita e as abas com a contagem.
  "Arquivados" é sempre a caixa "Ver arquivados" (Documentos e Projetos perderam a aba). Custo da hora ganhou a busca.
- **Cinco cores de situação**, **quatro tamanhos de texto** e **uma ação principal por tela**, como no Eng CRM 2.45.
  O filtro de prazo das OS e o checklist marcam a escolha sem o azul cheio.
- **Ícones da mesma família do Eng CRM** (traço igual; um desenho para cada coisa). O índigo do ERP continua no acento e
  no logotipo; as situações usam o azul comum.
- **Correção:** fechar uma tela do Financeiro antes da resposta não trava mais o complemento ("O complemento respondeu
  fora de ordem" em todo comando até reabrir o ERP).
- Financeiro 1.5.0 (A receber e A pagar no molde de lista).

## 1.6.0 — 2026-11-20

**Banho de loja, fase 5: o ERP é o dono do catálogo e do preço** (ADR 0049, `docs/acabamento/fase-5.md`).

- A cada conversa com o Eng CRM 2.44, o ERP manda o **catálogo** (com o serviço do CRM de onde cada um veio) e os
  **contratos ativos** (contrato v2, `eng_protocolo::integracao_v2`); a ligação de cada serviço com a cópia no CRM volta
  e fica guardada. Com o CRM 2.43 ou mais velho, segue como antes.
- **Dados da empresa** vêm do Eng CRM a cada conversa e só são gravados (auditados) quando mudam; o botão "Trazer do
  Eng CRM" saiu.
- **"Abrir no Eng CRM"** no menu "…" do cliente; `/clientes/do-crm/:id` recebe o "Abrir no Eng ERP" de lá; o
  `EngERP.exe` aceita `--rota` (a janela aberta recebe a rota).
- O Financeiro continua 1.4.0.

## 1.5.0 — 2026-11-20

**Banho de loja, fase 3: cada ficha abre na situação da coisa** (ADR 0049, `docs/acabamento/fase-3.md`). Nenhum
dado muda; só entram dois comandos de leitura (`auditoria_de` e `parceiro_parecidos`).

- **Cabeçalho das fichas** (cliente, projeto, orçamento, contrato e OS): o caminho no alto (Clientes › cliente ›
  projeto › item), o código, o nome e a situação; uma ação principal com o próximo passo e o menu "…" com o resto.
  O caminho substitui a linha "Projeto: nenhum / ligar a um projeto"; "Ligar a um projeto" e "Mover para outro
  projeto" ficam no menu.
- **Barra de etapas** no orçamento (rascunho › enviado › aceito), no contrato (rascunho › ativo › encerrado), na OS
  (aberta › em execução › concluída) e no projeto (planejado › em andamento › concluído). Recusado e cancelado
  aparecem no fim, em vermelho.
- **Fora do rascunho, só leitura:** o orçamento enviado, o contrato ativo e a OS concluída ou cancelada mostram os
  campos como texto. A ação principal leva ao caminho certo: Enviar, Registrar a resposta (aceitou ou recusou), Fazer
  o contrato, Ativar, Fazer aditivo, Iniciar, Concluir.
- **Ficha do cliente com Resumo:** nome, CNPJ, cidade, telefone com o link do WhatsApp e e-mail no alto; três números
  (projetos abertos, vencido a receber com o Financeiro, documentos que vencem); "Precisa de você"; abas Resumo,
  Projetos, Orçamentos e contratos, OS, Documentos, Contatos e Dados (o formulário de antes).
- **Aviso de cadastro repetido:** o cliente novo avisa quando já há um com o mesmo CNPJ ou o mesmo nome, com "Abrir o
  que já existe". O aviso não impede salvar.
- **Resumo do projeto só de leitura:** andamento, fim, etapas atrasadas, resultado, as três próximas etapas e o que
  falta (documentos e parcelas vencidas). A ficha do projeto foi para a aba nova **Dados**.
- **OS:** o checklist, o que foi feito e as fotos vêm antes dos dados da OS.
- **Histórico** na direita das fichas: as últimas 10 mudanças, com quando, o quê e quem.
- Com o Financeiro 1.4: **Configurações → Financeiro** com as contas e o plano de contas.

## 1.4.0 — 2026-11-18

**Banho de loja, fase 2: o menu segue o trabalho e o Hoje abre no que precisa de você** (ADR 0049), pedido do Denys.
Nenhum dado muda.

- **Menu novo:** Hoje · Projetos · Clientes · Orçamentos e contratos · Ordens de serviço · Documentos · Financeiro.
  "Cadastros" e "Sistema" saíram: o que se ajusta uma vez foi para a **engrenagem** (Configurações, com uma lista à
  esquerda: dados da empresa, catálogo de serviços, custo da hora, tela inicial, integração com o Eng CRM, IA local e
  backup). Os endereços e as teclas de antes continuam (Alt+3 catálogo, Alt+8 empresa, Alt+9 Configurações).
- **Hoje** no lugar do Início: "Precisa de você" numa lista só, a mais urgente no alto, cada linha com o botão da tela
  que resolve (projetos e etapas atrasados, documentos vencendo, a receber e a pagar vencidos com o Financeiro, pedidos
  do Eng CRM, OS do dia, contratos a renovar, OS a faturar); os projetos **fixados** (estrela ☆ na ficha) e os
  **recentes**; três números do mês que abrem a lista deles. Os primeiros passos só aparecem enquanto falta algo.
- **Tela inicial escolhível** (Configurações → Tela inicial): Hoje, Projetos, o mapa dos projetos ou o último projeto
  aberto.
- **Sininho** na barra: quantas coisas urgentes há, em qualquer tela, com as primeiras numa lista.
- **Busca no Ctrl K** (ou no campo do alto): cliente, projeto, orçamento, contrato, OS e documento pelo nome ou código,
  e os comandos (Novo orçamento, Nova OS…).
- **Mapa dos projetos** (Projetos → aba Mapa): cada projeto aberto no ponto do cliente, na cor da situação. O mapa dos
  clientes virou a aba Mapa de Clientes.
- O rodapé mostra "Tudo certo" e os atalhos, sem o nome do banco e a porta; a ajuda ganhou o "?" no alto.

## 1.3.0 — 2026-11-16

- **Mapa dos clientes** (Cadastros, ADR 0048), pedido do Denys: cada cliente (ou fornecedor) num ponto do mapa pelo
  endereço do cadastro (OpenStreetMap, precisa de internet). Sem o endereço procurado, o ponto fica no centro da cidade;
  "Localizar os endereços" procura no OpenStreetMap, um por segundo, e guarda (o mesmo endereço não é procurado de
  novo). O mesmo mapa do Eng CRM 2.41.
- **Tipo do documento editável** (pedido do Denys: "nesse caso era um boleto"): o Tipo aceita escrever; o escrito vira
  um tipo da lista e do filtro dos Documentos. Escrever o nome de um tipo que já existe ("Licença") usa o mesmo tipo.

## 1.2.1 — 2026-11-16

- **"Escolher arquivo…" não abria a janela** no programa instalado (Novo documento, Nova revisão, Anexar pelo quadro
  Documentos). Faltava registrar no Eng ERP o comando que abre a janela de escolher arquivos do Windows (o Eng CRM já
  tinha). Agora abre; e, se a janela não puder abrir, a tela avisa em vez de não fazer nada. Relatado pelo Denys.
- **Dados da empresa → "Trazer do Eng CRM":** com o ERP ligado ao Eng CRM, preenche razão social, nome fantasia, CNPJ,
  CREA, responsável técnico, telefone, e-mail, endereço, cidade, UF e (no rodapé, se vazio) os dados bancários. Nada é
  gravado antes de clicar em Salvar. Com o Eng CRM 2.40; o 2.39 manda só o nome e o CNPJ. Pedido do Denys.
- **Menu:** "Vender" agora se chama **Orçamentos e contratos** (vender é no Eng CRM) e "Executar" virou **Ordens de
  serviço**. Pedido do Denys.

## 1.2.0 — 2026-11-16

**Projetos** (etapa E10, ADR 0047), pedido do Denys: "cliente → projeto / serviço, e lá dentro ter tudo".

- **Projetos** no menu e na ficha do cliente: cada projeto tem a ficha (cliente, título, responsável, local, começo,
  entrega combinada, valor previsto, calendário), a situação (planejado, em andamento, pausado com motivo, concluído com
  a data da entrega, cancelado com motivo) e as abas Resumo, Cronograma, Orçamentos/contratos/OS, Documentos e
  Financeiro.
- **Cronograma completo**, no jeito do MS Project: a tabela das etapas e o Gantt lado a lado; grupos (recuo), marcos,
  dependências termina→inicia, inicia→inicia e termina→termina com folga ("2;3II+1"), dias úteis ou corridos, datas
  calculadas enquanto edita, caminho crítico em vermelho, datas reais (começou, terminou, % feito), atrasos, a linha de
  base (o planejado guardado, em cinza no Gantt) e quantos dias o fim andou além dela.
- **Tudo dentro do projeto:** ligue um orçamento, contrato ou OS do cliente; o que vem dele entra sozinho (o contrato do
  orçamento, as OS do contrato). "Novo orçamento" e "Nova OS" a partir do projeto já nascem ligados; o contrato tem
  "Criar projeto deste contrato"; o orçamento, o contrato e a OS mostram o projeto deles.
- **Documentos do projeto:** os dele e os dos contratos, OS e orçamentos, com o que os serviços pedem e falta.
- **Financeiro do projeto:** contratado, já vencido, custo das OS, resultado e margem; com o Financeiro 1.3, o recebido,
  as contas do projeto e "Lançar despesa" / "Lançar receita".
- **Início:** os projetos atrasados e as etapas atrasadas ou que terminam nesta semana. **Prumo:** "quais projetos estão
  atrasados?", listar e ver projetos.

## 1.1.0 — 2026-11-15

**Documentos (GED)** (etapa E9, ADR 0046), pedido do Denys: a gestão documental da empresa dentro do ERP.

- **Documentos** (no menu, Alt+0): ART, laudos, projetos, memoriais, planos (PMOC, rigging), contratos e propostas
  assinados, certificados, licenças e certidões, notas e fotos. Cada um com a ficha — tipo, título, número, emissão,
  **vale até** e de quem é (a empresa, um cliente ou fornecedor, um contrato, uma OS ou um orçamento) — e o arquivo
  (PDF, DWG, foto, planilha, qualquer um que não seja programa).
- **Revisões:** "Nova revisão" anexa o arquivo corrigido; a nova passa a valer e a antiga fica guardada. Nada se apaga:
  o documento que não serve mais é arquivado e pode voltar.
- **Ver, abrir e mostrar na pasta:** o PDF e a foto abrem dentro do ERP; o resto abre no programa do computador (o DWG
  no CAD). Os arquivos ficam no computador, fora do banco, e entram no backup.
- **Validade:** "vence em breve" 30 dias antes e "vencido" depois, na lista e num quadro novo do Início.
- **O que falta:** o cliente, o contrato, a OS e o orçamento ganharam o quadro Documentos. No contrato, na OS e no
  orçamento ele mostra o que os serviços pedem (os documentos que o serviço gera ou exige no catálogo e a ART) — ✓ o que
  está anexado, ○ o que falta, com "Anexar" já com o nome e o tipo.
- **Busca** por título, número, código, nome do arquivo ou cliente (com ou sem acento) e filtros por tipo e validade.
- **Prumo:** "quais laudos vencem este mês?", "documentos vencidos" e "abrir os documentos".
- O Início não mostra mais o quadro "Nas próximas versões" (a próxima etapa espera a decisão do Denys).

## 1.0.0 — 2026-11-15

**A primeira versão completa do Eng ERP** (etapa E8, ADR 0045): orçamento, contrato, OS, financeiro (complemento),
integração com o Eng CRM, o Prumo e as sugestões da IA, revisados de ponta a ponta.

- **Resultado do contrato:** na tela do contrato, "Resultado até hoje" mostra o faturado, o recebido (com o
  Financeiro), o custo das OS (horas pelo custo da hora de cada OS e materiais) e a margem — se o contrato está dando
  lucro.
- **Manual completo** na Ajuda (F1): como instalar e atualizar, o passo a passo do pedido ao dinheiro (cliente →
  orçamento → proposta → aceite → contrato ou OS → execução → cobrança → resultado) e todas as telas. "Imprimir ou
  salvar em PDF" leva o manual inteiro para o papel ou para um PDF.
- **"Ver se há versão nova"** (na Ajuda) abre a página dos instaladores mais novos.
- O instalador e o LEIA-ME explicam o aviso "O Windows protegeu o computador" (o instalador ainda não tem assinatura
  digital) e a ordem de instalação (ERP, depois o Financeiro).
- O Início mostra o que vem depois: a 1.1, com os documentos (GED).
- **Importar do Eng Gestão virou uma janela que aparece uma vez** (pedido do Denys): ligado ao Eng CRM e com o Gestão
  ainda não importado, o ERP mostra quantos contratos ativos e contas em aberto há e pergunta; importou, a janela e o
  quadro somem para sempre ("Agora não" pergunta de novo só quando o programa abrir outra vez).
- **Venda do Eng CRM sem itens** (fechada só com o valor da oportunidade, sem proposta): "Abrir contrato" dava "Diga
  como o cliente paga: pelo menos uma parcela". Agora o rascunho abre com um item e uma parcela no valor da venda,
  em 30 dias, para ajustar.

## 0.9.0 — 2026-11-15

**Revisão** (etapa E7.5): a última volta antes da 1.0.

- **Ajuda dentro do ERP** (F1, ou Sistema → Ajuda): o manual inteiro, com as seções do lado, a busca por palavras e o
  botão "Perguntar ao Prumo".
- Todas as telas e os formulários em janela revistos em duas larguras (notebook e monitor grande): as buscas de
  Clientes, Catálogo e Ajuda e os seletores da IA local não cortam mais o texto; o contrato novo não pede a prévia
  das parcelas antes de escolher o cliente; a mensagem de registro que não existe ficou "Não achei este registro
  (…); ele pode ter sido arquivado" (sem o "(a)").
- Os pontos a pontas da 0.7 (Eng CRM e ERP conversando) e da 0.8 (Prumo e sugestões) rodados de novo, sem erro.

## 0.8.1 — 2026-11-15

- **O instalador ensina a ligar ao Eng CRM** (pedido do Denys): a última tela, na instalação e em toda atualização,
  mostra os dois passos — no Eng CRM, Configurações → Integração com o Eng ERP → abrir a porta; no ERP, Vender → Do
  Eng CRM → colar o endereço e a chave → Ligar. Os clientes do CRM só vêm para o ERP depois disso.
- O menu do topo não encavala mais os nomes longos (Clientes e fornecedores, Catálogo de serviços…).

## 0.8.0 — 2026-11-15

**A IA local no ERP: o Prumo e as sugestões** (etapa E7, ADR 0044). A IA só sugere; nada grava sem você, e tudo
funciona sem ela (com sugestões mais simples).

- **O Prumo no Eng ERP** (pedido do Denys): o botão na barra de cima ou Ctrl+J. Tira dúvidas pelo manual do ERP e faz
  por você: procura clientes, orçamentos, contratos e OS, mostra os resumos, o catálogo e os pedidos do Eng CRM,
  abre a tela certa; cadastra, edita e arquiva cliente, gera as OS do período e inicia uma OS — o que grava espera a
  sua confirmação.
- **Orçamento → Sugerir pelo pedido…**: cole o pedido do cliente e receba os serviços do catálogo com as
  quantidades; marque e adicione.
- **Orçamento → Sugerir a apresentação**, **OS → Sugerir o relato**, **Contrato → Resumir o contrato**: textos feitos
  com o que está salvo; "Usar este texto" ou "Copiar".
- **Ler a nota fiscal** (no Financeiro 1.2): o XML da NF-e ou da NFS-e é lido por inteiro; do PDF saem CNPJ, valor,
  datas e número, e a IA completa quem emitiu.
- O manual do ERP (o que o Prumo consulta) cobre todas as telas.

## 0.7.1 — 2026-11-15

- **As telas ocupam a janela inteira** (pedido do Denys): saíram da coluna estreita no meio, como no Eng CRM desde a
  2.34. Vale para todas as telas do ERP e as do Financeiro.
- A quantidade dos itens que vêm de uma venda do Eng CRM aparece sem zeros à direita (1, não 1.000).

## 0.7.0 — 2026-11-15

**O ERP conversando com o Eng CRM** (o antigo Eng Comercial; etapa E6, ADR 0043).

- **Vender → Do Eng CRM**: cole o endereço e a chave que o Eng CRM mostra e clique em Ligar (o ERP testa antes de
  gravar). Com a integração ligada, o ERP conversa a cada minuto, e "Conversar agora" faz na hora.
- **Clientes e serviços do CRM** entram no cadastro na primeira conversa (só quem é cliente ou fornecedor; os
  contatos de prospecção ficam no CRM). O cliente é achado pelo CNPJ; o que só o ERP tem não é apagado.
- **Caixa de entrada**: a venda fechada no CRM vira, num clique, contrato (rascunho, com o valor mensal dos itens
  recorrentes por 12 meses e a implantação em 30 dias) ou OS; o "Orçar no ERP" vira orçamento (rascunho) com o
  serviço do catálogo; a oportunidade perdida é só para saber. Nada vira documento sozinho.
- **Avisos de volta ao CRM**: proposta enviada, aceita ou recusada; contrato ativo, encerrado ou cancelado; OS
  concluída ou cancelada; fatura atrasada e, depois, paga (com o Financeiro). O que não foi entregue fica na fila;
  "Mandar de novo" no aviso com erro.
- **Importar do Eng Gestão**: os contratos ativos do sistema antigo viram contratos em rascunho a partir do mês que
  vem (confira e ative) e as contas em aberto vão para o Financeiro. Importar de novo não repete.
- O **Início** mostra quantos pedidos do Eng CRM esperam você; **Configurações** tem o atalho da integração.
- Por baixo: a parcela do contrato vai ao Financeiro com a competência dela (Financeiro 1.1.1).

## 0.6.0 — 2026-11-14

**O mecanismo do complemento Financeiro** (etapa E5, ADR 0041). O complemento em si é o **Eng ERP Financeiro 1.0**,
com instalador próprio (changelog em `erp/complementos/financeiro/CHANGELOG.md`).

- Menu **Financeiro** (Alt+7). Com o complemento instalado, as telas dele abrem aqui dentro. Sem ele, a tela mostra
  **o que está a faturar** (parcelas previstas dos contratos e OS concluídas com valor) e o convite para instalar.
- O ERP só liga complemento **assinado**: confere a assinatura do pacote e cada arquivo dele; pacote mexido não liga e
  a tela diz por quê ("Tentar de novo" depois de reinstalar).
- O complemento entra no banco com um **usuário próprio**, só com o schema dele: não lê nem grava contrato, OS ou
  cadastro. O ERP manda o que cobrar ao ligar e a cada 10 minutos.
- No **contrato**, a parcela que o Financeiro já recebeu aparece como **recebida** (ou recebida em parte).
- Por baixo: o kit de formulários aceita o tratamento de erro de quem o usa (as telas do complemento usam o do ERP).

## 0.5.0 — 2026-11-14

**Ordens de serviço** (etapa E4).

- **Executar → Ordens de serviço** (Alt+6): a agenda do que falta fazer (até hoje, nos próximos 7 dias ou todas),
  as concluídas e as canceladas, com as atrasadas em destaque.
- **O contrato recorrente gera as OS sozinho** (o cronograma de visitas do PMOC): uma por serviço recorrente a cada
  período do serviço (mensal, trimestral…), até 30 dias à frente, uma vez por dia com o programa aberto, ao ativar ou
  mudar o contrato e pelo botão "Gerar as do período". A mesma OS nunca sai duas vezes; a que você cancelar não
  volta; as abertas de um contrato encerrado ou cancelado são canceladas.
- **Gerar OS** no orçamento aceito (serviço avulso, sem contrato), já com o valor aceito **a faturar**; **Nova OS** no
  contrato (um chamado, a implantação) e OS avulsa em branco.
- **Na OS**: data, hora, local e quem vai; o **checklist do catálogo** item a item (OK, Não OK, N/A e a medição),
  com item à mão ou o checklist de outro serviço; **horas** (com o valor da hora congelado no dia) e **materiais**;
  **fotos** (reduzidas antes de mandar, guardadas no cofre de arquivos, com legenda); **o que foi feito** e as
  **não conformidades** com a gravidade e a recomendação. Ao lado, só para você, o custo realizado.
- **Iniciar, concluir** (precisa do checklist obrigatório marcado e do relato; registra quem recebeu pelo cliente),
  **reabrir** e **cancelar** com o motivo.
- **Relatório** para imprimir ou salvar em PDF: o pedido, o checklist com a situação de cada item, o que foi feito,
  as não conformidades, os materiais e as horas, as fotos e as assinaturas. Nunca mostra custo; antes de concluir
  sai como rascunho.
- **Início**: OS de hoje, atrasadas e concluídas a faturar. O contrato mostra as OS dele.

## 0.4.0 — 2026-11-14

**Contratos** (etapa E3).

- **Vender → Contratos** (Alt+5): a lista por status (ativos, rascunhos, encerrados, cancelados) com a vigência, o
  valor e os avisos (**renovar**, **reajuste**, vigência vencida); no topo, quanto os recorrentes ativos somam por mês.
- **Gerar contrato** no orçamento aceito: o escopo vem da opção aceita e o pagamento sai sugerido. Sem serviço
  recorrente, vira **avulso** (uma parcela do valor aceito, que você divide: "Dividir em N parcelas"); com serviço
  recorrente (PMOC, manutenção, RT mensal), vira **recorrente**: o valor do mês, a vigência e a implantação como
  cobrança única. Dá para fazer um contrato direto também ("Novo contrato").
- **Pagamento**: no recorrente, o valor de cada período (mensal, bimestral, trimestral, semestral ou anual), o dia do
  vencimento e se vence no mês seguinte ao serviço; nos dois tipos, as parcelas combinadas (com data ou "na
  entrega"). A **prévia das parcelas** acompanha a edição, com o total, o líquido depois das **retenções na nota**
  (ISS, INSS, IR, PIS/COFINS/CSLL) e o aviso quando o total não bate com o aceite do orçamento.
- **Ativar** grava as parcelas previstas. Daí em diante o contrato muda só por:
  - **Aditivo**: valor novo do período a partir de um mês, valor a mais numa parcela própria, fim novo (mais tarde
    gera as parcelas que faltam; mais cedo cancela as que sobram) ou escopo novo;
  - **Reajuste** pelo índice (IPCA, IGP-M, INCC ou INPC): você digita o acumulado (há o atalho para a Calculadora do
    Cidadão do Banco Central) e as parcelas desde a data-base mudam; a data-base anda um ano;
  - **Renovar** com um clique (mais 12 meses, ou o fim que escolher), com reajuste junto se quiser;
  - **Encerrar** (cumprido) ou **cancelar** (com o motivo): as parcelas que sobram deixam de valer.
- **Documento**: o contrato de prestação de serviços (partes, objeto, vigência, preço e pagamento, reajuste,
  obrigações, rescisão, foro) e o **termo** de cada aditivo, reajuste e renovação, para imprimir ou salvar em PDF.
  É um modelo de referência: confira as cláusulas com o seu advogado. Nunca mostra custo.
- **Início**: contratos ativos (e quantos a renovar ou reajustar), parcelas a cobrar e as dos próximos 30 dias.
- As parcelas são o que deve ser cobrado; quem fatura e dá baixa é o complemento Financeiro (0.6).

## 0.3.0 — 2026-11-14

**Orçamentos e propostas** (etapa E2).

- **Vender → Orçamentos** (Alt+4): a lista por status (rascunhos, enviados, aceitos, recusados) com o valor, a validade
  (vencido aparece) e o total esperando resposta.
- **Orçamento**: cliente e contato (aos cuidados de), título, validade, **impostos e margem**. Os itens vêm do catálogo
  com a composição de custo e o **valor da hora congelado** no dia (mudar o custo da hora depois não mexe no orçamento),
  ou são avulsos. Cada item mostra o custo, o **preço sugerido** (custo ÷ (1 − impostos − margem)), o preço que vale
  (o seu ou o sugerido) e avisa quando fica **abaixo do mínimo** (dá prejuízo). Ao lado, a conta só para você: preço,
  impostos, custo, lucro e a margem de verdade.
- **Opções lado a lado** (ex.: Básica e Completa), uma recomendada.
- **Proposta** para imprimir ou **salvar em PDF**: dados da empresa, cliente, itens e totais de cada opção, o que você
  entrega e o que precisa do cliente, a nota da ART, condições, validade e as assinaturas. **Nunca mostra custo nem
  margem.**
- **Enviar**: marca como enviado e abre a mensagem pronta para o **WhatsApp** ou o **e-mail** do contato (o PDF você
  anexa; o Eng não manda nada sozinho).
- **Aceitou / Recusou**: qual opção, quem, quando e por onde; ou o motivo da recusa. **Nova revisão** para mudar um
  orçamento já enviado (a anterior fica guardada como substituída).
- **Dados da empresa** ganharam "Impostos sobre o preço (%)", a sugestão de cada orçamento novo.

## 0.2.0 — 2026-11-14

**Cadastros e catálogo** (etapa E1): o que o orçamento da 0.3 vai usar.

- **Clientes e fornecedores** (Cadastros → Clientes e fornecedores, Alt+2): empresa (CNPJ) ou pessoa (CPF), conferidos
  pelos dígitos; cliente, fornecedor ou os dois; endereço, observações e as **pessoas de contato** (uma principal).
  **"Buscar na Receita"** preenche os dados públicos do CNPJ e avisa se ele já está cadastrado. Busca por nome, nome
  fantasia ou pedaço do CNPJ/CPF; abas Todos, Clientes e Fornecedores; arquivar sem apagar.
- **Custo da hora** (Cadastros → Custo da hora): o seu é calculado — quanto o mês custa ÷ as horas que você vende — e
  o de terceiro é o valor que ele cobra. Um deles é o padrão e entra sozinho nas horas dos serviços.
- **Catálogo de serviços** (Cadastros → Catálogo, Alt+3): cada serviço com código, categoria, forma de cobrança,
  preço base, ART, validade do documento, recorrência, **checklist da execução**, **documentos** que gera ou exige e a
  **composição padrão de custo** (horas pelo custo da hora, deslocamento, material, equipamento, terceiro, taxa da
  ART). O custo e a margem sobre o preço base são recalculados enquanto você edita, com avisos (ART sem taxa, preço
  abaixo do custo, custo da hora arquivado). Mudou o custo da hora, mudou o custo de todos os serviços que a usam.
- **Modelos prontos** para começar: PMOC mensal, inspeção de vaso de pressão (NR-13), linha de vida (NR-35), plano de
  rigging, laudo técnico e visita técnica — checklist geral e custos em zero para você ajustar.
- **Início** com os novos primeiros passos (custo da hora, catálogo, clientes).

## 0.1.0 — 2026-11-13

**A fundação** (etapa E0, ADR 0040): o programa instala, abre, liga o banco próprio e guarda os dados da empresa.

- **Programa próprio**: `EngERP.exe`, com instalador, pastas, banco (PostgreSQL embutido, baixado na instalação) e
  configuração separados do Eng Comercial — os dois convivem no mesmo computador sem um mexer no outro.
- **Mesmo estilo do Comercial**, com a paleta índigo e os ícones do ERP; tema grafite ou claro.
- **Início** com os primeiros passos (dados da empresa, IA local, backup) e o que vem nas próximas versões.
- **Cadastros → Dados da empresa**: razão social, CNPJ (conferido), CREA, responsável técnico, contato, endereço,
  regime tributário, anexo do Simples (III ou V), ISS do município (2 % a 5 %) e o rodapé dos documentos. Toda
  gravação fica na auditoria.
- **Configurações → IA local**: usa o modelo e o motor que o Eng Comercial já baixou, sem baixar de novo nem copiar
  ("Usar este"); ou instala um próprio. Opções de contexto e núcleos.
- **Configurações → Backup**: automático uma vez por dia com o programa aberto, e "Fazer backup agora".
