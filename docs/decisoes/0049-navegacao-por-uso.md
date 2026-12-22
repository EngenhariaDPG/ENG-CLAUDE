# ADR 0049 — Navegação por uso: o "banho de loja" (Eng CRM 2.42 em diante)

**Situação:** aceita (2026-11-16). Pedido do Denys: "tá faltando um pouco de UI e UX […] entender o que o usuário quer
fazer com o software, como ele vai usar, o que precisa no dia a dia […] se uma coisa deveria estar dentro da outra […]
um banho de loja para que o Eng CRM e o Eng ERP virem softwares profissionais de fácil utilização e intuitivos".

O diagnóstico das 45 telas dos dois programas e o plano completo estão no documento "Eng — banho de loja: diagnóstico
de UX e plano" (Claude Docs, dono: Denys). Decidido com ele em 16/11: **começar pelo CRM**; com os dois instalados, **o
ERP é o dono do catálogo e do preço** (fase 4, mexe na ligação); **os instaladores continuam três**, com a mesma cara.

## Princípios (valem para as próximas versões dos dois programas)

1. A tela abre na situação, não no formulário; editar é uma ação.
2. Cada coisa mora num lugar só; os outros lugares são atalhos para lá.
3. O cliente e o projeto são o centro (no ERP); toda lista leva de volta a eles.
4. O menu usa nomes de coisas e segue a frequência de uso: o diário na frente, o ocasional um nível abaixo, a
   configuração atrás da engrenagem. Nenhum grupo com um item só (o item vira link direto).
5. Número só aparece se levar a uma ação (o cartão abre a lista dele).
6. Os dois programas parecem um só: barra do topo, busca, Prumo, atalhos, cores de situação.
7. Ferramenta que só serve a outra mora dentro dela, como aba.
8. Nada técnico na frente do usuário (banco, porta) a não ser quando há problema, e então com o que fazer.

## Decisão para o Eng CRM 2.42 (fase 1)

1. **Menu:** Hoje · Vender (Entradas, Funil, Propostas, Carteira) · Clientes (Empresas, Parceiros) · Prospectar
   (Campanhas, Licitações, Raio-X, E-mail) · Resultados (o antigo Gestão → Vendas). O grupo "Cadastros" saiu.
2. **Abas de seção** (`aba` na tabela de rotas, `AbasDaSecao.svelte`): telas irmãs aparecem como abas no alto umas
   das outras, cada uma no seu caminho (os links antigos valem): Hoje · Agenda (Alt+2 continua), Lista · Mapa,
   Campanhas · Personas · Setores. A rota irmã acende o item do conjunto no menu (`secao`).
3. **Engrenagem → Configurações:** lista lateral em grupos e uma página por vez; `?secao=<id>` escolhe a página (os
   links de antes continuam: `backup`/`atualizacao` abrem a do Sistema). Catálogo de serviços e Obrigações por
   atividade são páginas dela (`/config/servicos`, `/config/obrigacoes`).
4. **Prumo sempre na barra** (antes flutuava no canto só no painel); **rodapé sem o banco e a porta** ("Tudo certo" ou
   o problema) e com os atalhos de verdade (Ctrl K, N, Alt 0–9, Ctrl J).
5. **Oportunidade abre na situação:** a qualificação vem fechada, com o resumo e "Falta saber"; "Preencher" abre as
   perguntas.
6. Os textos que apontavam para o menu antigo ("Cadastros → …", "Vendas → …") passaram a apontar para o novo.

## Decisão para o Eng ERP 1.4 (fase 2)

1. **Menu:** Hoje · Projetos · Clientes · Orçamentos e contratos · Ordens de serviço · Documentos · Financeiro; os
   grupos "Cadastros" e "Sistema" saíram. Projetos e Clientes com as abas Lista · Mapa (o mesmo `aba` do CRM).
2. **Engrenagem → Configurações** (`erp/telas/Configuracoes.svelte`): as páginas com caminho próprio continuam nele
   (`/empresa`, `/catalogo`, `/custo-hora`, `/crm`) e guardaram as teclas (`tecla` na rota fora do menu).
3. **Hoje** (`erp/telas/Hoje.svelte` + `erp/hoje.ts`): as pendências saem dos painéis que já existiam (projetos,
   documentos, OS, contratos, integração e `fin_painel` do complemento), ordenadas por gravidade. O **sininho**
   (`erp/ui/Sininho.svelte`) usa a mesma conta e confere a cada 5 minutos.
4. **Recentes, fixados e tela inicial** (`erp/recentes.ts`) ficam no armazenamento local da janela: são preferências
   deste computador, como o tema; sem ele tudo funciona, só não lembra.
5. **Busca no Ctrl K:** a `Paleta` passou a receber o `buscador` do programa; o do ERP (`erp/busca.ts`) usa a busca que
   cada lista já tinha (`*_listar` com `busca`), sem comando novo no servidor.
6. **Mapa dos projetos** (`projeto_mapa`, `eng_erp_projetos::mapa`): o projeto no ponto do cliente (o guardado de
   `cadastro.local`, exposto por `eng_erp_cadastro::mapa::guardados`); vários do mesmo cliente abrem em espiral (~30 m).

## As fases 3 a 7 têm especificação e conferência (20/11)

Pedido do Denys: "use ASD-STE100, defina tudo o que tem que ser feito e como […] garanta de alguma forma que sempre vai
seguir o que está estabelecido na etapa". Decisão:

1. Cada fase tem um arquivo em `docs/acabamento/` com requisitos numerados (`F3-R01`), cada um com o requisito, os
   passos de "Como fazer" e o "Como conferir", escritos pelas regras do ASD-STE100 adaptadas ao português (a norma é
   para o inglês; valem as regras que não dependem da língua) e com um glossário de termos.
2. `tools/rastreio.py --conferir` recusa: frase longa, palavra vaga ou termo fora do glossário nos requisitos; teste
   que cita requisito inexistente, proposto ou retirado; mais de uma fase em andamento; commit da fase que muda código
   sem citar requisito; fase feita com requisito sem teste. `--entrega <fase>` recusa o instalador com requisito sem
   teste. Roda na CI e no gancho `commit-msg`.
3. Coisa nova entra como requisito "proposto" e só vira "aceito" com a resposta do Denys.

## O que entrou no ERP 1.5 e no Financeiro 1.4 (fase 3, 20/11)

1. **Ficha em leitura com um molde só:** `CabecalhoFicha` (caminho, código, nome, situação, uma ação principal e o menu
   "…") e `BarraEtapas` em `$lib/ui/ficha/`, para os dois programas. Fora do rascunho os campos ficam desligados e com
   jeito de texto (`fieldset:disabled` e `.so-leitura` no `app.css`); a mudança segue pelo caminho que o servidor já
   tinha (nova revisão, aditivo, reabrir). Nenhuma regra de negócio mudou.
2. **Dois comandos só de leitura:** `auditoria_de` (o histórico vem da auditoria que já existia; a lista de entidades
   permitidas fica no núcleo) e `parceiro_parecidos` (mesmo documento pelos números ou mesmo nome por `eng_norm`).
3. **O Financeiro separa o dia a dia do ajuste:** seis abas no complemento; contas e plano de contas na engrenagem do
   ERP pela página `cadastros` do `montar` (o complemento continua dono das telas e dos dados).

## O que entrou no Eng CRM 2.43 (fase 4, 20/11)

1. **"Precisa de você" é um formato comum:** `$lib/pendencias.ts` (gravidade, ordem) e `$lib/ui/Sininho.svelte`
   servem aos dois programas; cada um junta as suas pendências (`erp/hoje.ts`, `modulos/painel/hoje.ts`) a partir dos
   painéis que já existiam. Nenhum comando novo; a única coluna nova é `proximo_passo` na leitura da oportunidade (a
   atividade aberta mais próxima, por subconsulta).
2. **As fichas do CRM usam o molde da fase 3** (`CabecalhoFicha`, `BarraEtapas`, `.so-leitura`). A barra ganhou
   `onescolher` para a oportunidade, que muda de estágio por ela, como antes.
3. **Número sem lista sai da tela:** cada indicador abre a lista dele, filtrada pelo endereço.

## O que entrou no ERP 1.6 e no CRM 2.44 (fase 5, 20/11)

1. **O ERP é o dono do catálogo e do preço** (decisão do Denys, 16/11). A ligação ganhou a v2 (`integracao_v2`): o ERP
   manda o catálogo e os contratos ativos a cada conversa; o CRM guarda uma cópia só para ler e devolve a ligação de
   cada serviço, que o ERP guarda como vínculo (as vendas e os pedidos que citam a cópia continuam entendidos). A cópia é
   auditada com a ação `do_erp`, que não volta como aviso. Um CRM velho responde 404 e a conversa segue como na v1.
2. **Nada é apagado na junção:** o serviço do CRM de mesmo nome fica arquivado com `substituido_por`, só depois da
   confirmação na conferência; a cópia herda os temas e os motivos dele.
3. **Sem o ERP, o CRM é o dono de tudo**, como antes: a regra é "integração ligada e catálogo já recebido".
4. **O atalho entre as fichas** abre o programa irmão pela pasta de instalação (`eng_protocolo::abrir_o_outro`) com
   `--rota`; o ERP ganhou a mesma instância única com rota que o CRM já tinha.

## O que entrou no CRM 2.45 e no ERP 1.7 + Financeiro 1.5 (fase 6, 20/11)

1. **Regras escritas uma vez e conferidas por ferramenta:** as cinco cores em `$lib/situacao.ts` (o azul com token
   próprio, `--azul`, porque o acento do ERP é índigo), os quatro tamanhos em `app.css` (`t-pagina`, `t-cartao`,
   `t-texto`, `t-legenda`), o molde de lista em `$lib/ui/lista/MoldeLista.svelte` e a família de ícones em
   `$lib/ui/icones.ts`. `tools/ponta_a_ponta/revisao.py erp|crm` aponta cor, tamanho, segunda ação principal, pouco
   contraste e tela de lista fora do molde, nos modos claro e escuro, a 1366 e 1920 px.
2. **As abas filtram na tela:** a lista carrega tudo (a busca vai ao servidor) para cada aba mostrar a contagem. Para
   os volumes de um escritório, é rápido; as visões calculadas no servidor (Carteira) continuam lá.
3. **Fila de trabalho não é lista de cadastro:** Entradas e Licitações usam o molde com `semFicha`, porque a linha tem
   os botões dela e não há ficha a abrir.
4. **Criar é uma janela do kit** (`erp/criar.svelte.ts`, `erp/ui/criar/`), montada uma vez no App; fecha quando a tela
   muda. Os endereços `/…/novo` ficaram como atalhos para ela. Substitui o ícone próprio do ERP da ADR 0040 (a
   identidade fica no logotipo e no acento).

## O que entrou no CRM 2.46 e no ERP 1.8 + Financeiro 1.6 (fase 7, 21/11)

1. **Um molde para o assistente** (`$lib/ui/assistente/MoldeAssistente.svelte`): cada programa põe os passos dele;
   cada passo grava no "Próximo". A marca de "feito" fica na configuração do programa (`primeira_abertura`), por
   comandos de `eng-sistema` que os dois registram; uma instalação já em uso só é marcada, sem o assistente.
2. **Os instaladores continuam três**, com a identidade de cada um (pasta, registro, chave de desinstalação, marca):
   muda o desenho das imagens (um gerador só, `erp/instalador/gerar_imagens.py`), os textos e as etapas numeradas.
   O Financeiro ganhou imagens próprias. A seta "→" saiu dos textos: a fonte da janela do NSIS não a tem.
   Decisão do Denys (21/11): cada instalador mostra a marca do próprio programa (o cubo no Eng CRM, as camadas no
   Eng ERP e as camadas verdes no Financeiro); o "cubo da marca" do F7-R01 é lido assim.
3. **A abertura** tem o nome, a marca, a cor e o texto da etapa em `$lib/abertura.ts`.

## O que entrou no ERP 1.9 e no Eng Campo 1.0 (fase 8, 26/11)

1. **Um módulo novo, `equipamento`** (`eng-erp-equipamentos`, migrações 0010 a 0012): tipo, equipamento, obra, estadia
   (o equipamento numa obra, com a liberação inicial e a periodicidade), inspeção, pendência e os ajustes. A próxima
   inspeção é a última feita (ou a liberação) mais o período; o calendário projeta os ciclos seguintes.
2. **O que roda no celular não tem banco** (`eng-erp-inspecao-base`): a periodicidade, as regras das pendências, o
   gerador de PDF (Rust puro, Helvetica WinAnsi, fotos JPEG/PNG) e o iCalendar. O ERP e o Eng Campo geram o mesmo PDF.
3. **O servidor de campo** (`eng-erp-campo`) é a primeira porta de rede do Eng ERP: desligado até o RT ligar, com a
   chave do código QR, CORS aberto (a segurança é a chave), e a inspeção entra uma vez só pelo `uuid` do celular.
4. **O Eng Campo** (`erp/apps/campo`, Tauri 2 Android) usa a mesma tela da inspeção do ERP (`FazerInspecao` com um
   `ServicoInspecao` trocável); os dados e a fila ficam no IndexedDB do aparelho; a chave do APK fica fora do
   repositório.
5. **O calendário do Mitra (F8-R10):** o Denys aceitou o código AGPL-3.0 no Eng ERP; o `.ics` (baixar e o link ao
   vivo) está feito; trazer as vistas do Mitra para dentro ou rodar o Mitra ao lado ficou para o Denys decidir.

## O que entrou no ERP 1.10 e no Eng Campo 1.1 (fase 8, F8-R11 a F8-R14, 27/11)

1. **O celular cria e muda, o ERP importa revisado.** A sincronia guarda o que veio do celular em
   `equipamento.mudanca_campo` (migração 0013) e nenhuma ficha muda até o RT aceitar em "Vindos do celular". A coisa
   nova do celular tem um id provisório negativo; as outras mudanças citam esse número e o ERP troca pelo id gravado.
2. **A importação usa as funções das telas** (`*_na_transacao`): as mesmas conferências e a mesma auditoria, com a
   mudança marcada como aceita na mesma transação. "É o mesmo que" liga a coisa nova a uma ficha que existe.
3. **Dependências:** uma mudança espera as coisas novas que ela cita e as mudanças anteriores do mesmo equipamento;
   recusar leva junto o que depende. A inspeção do equipamento novo, ou que mudou de obra, vai como mudança.
4. **Arquivos do equipamento** são documentos com o alvo `equipamento` (tipos novos: livro e manual); o celular baixa
   uma cópia de cada revisão e abre sem internet.

## O que entrou no Eng CRM 2.47, no ERP 1.11 e no Eng Campo 1.2 (fase 9, F9-R01 a F9-R04, 28/11)

1. **A fonte é o arquivo aberto da Receita.** O `cno.zip` (cerca de 300 MB, todo dia útil) fica na mesma pasta pública
   da base do CNPJ. Nada pago (Serpro) e nenhum login (e-CAC). O site tem um filtro de robôs: o crate `eng-cno` usa o
   cabeçalho de navegador, pergunta a versão (`HEAD`, `Last-Modified`) e baixa retomando de onde parou (`Range`).
2. **Uma cópia para os dois programas**, em `%LOCALAPPDATA%\Eng Receita\cno` com a versão em `cno.json`: o ERP e o
   Eng CRM só baixam de novo quando a Receita muda o arquivo.
3. **Ler sem abrir tudo:** o `cno.csv` é lido linha a linha (latin-1, colunas achadas pelo nome sem acento) e só
   ficam as linhas que interessam: no ERP, os números das obras; no Eng CRM, as cidades, as situações e o início
   escolhidos.
4. **ERP:** a situação vai para colunas da própria obra (migração 0014) e a auditoria só registra o que mudou. O Hoje
   avisa só das obras com equipamento. A conferência semanal roda junto das tarefas do ERP.
5. **Eng CRM:** as obras ficam em `crm.obra_cno` com a marcação nova, interesse ou descartada; a atualização nunca
   troca a marcação nem apaga (a obra que sai do arquivo fica marcada). O interesse vira oportunidade com a origem
   nova `obra_cno` ("Obra nova (CNO)").
6. **Pessoa física:** o CNO não traz o CPF do responsável, e o Eng não pede nem guarda o CPF. A obra aparece, mas não
   vira oportunidade sozinha.

## O que entrou no Eng CRM 2.48 e no ERP 1.12 (fase 10, F10-R01 a F10-R08, 29/11)

1. **No molde das bases públicas** (ADR 0027): CEIS/CNEP, RNTRC, Cadastur e os equipamentos do CNES são cópias locais
   refeitas a cada importação, cruzadas pela raiz do CNPJ no Raio-X e no filtro "Está na base" da campanha.
2. **Leitura que aguenta mudança:** o arquivo mais novo vem da API do portal CKAN (ANTT, Turismo); as colunas são
   achadas pelo nome; o arquivo que ainda não saiu (o do dia da CGU, o do mês do CNES) é pulado sem as esperas do
   download. O endereço de cada base troca por `ENG_BASE_<FONTE>` nos testes.
3. **A empresa punida** é risco, não venda: aviso na ficha, "atenção" no Raio-X e fora das campanhas por padrão.
4. **O SINAPI entra pelo arquivo** que o Denys baixa (o site da Caixa recusa programas); os preços das UFs ficam num
   JSON por item, por mês, e a linha da composição leva o mês de referência no texto.
5. **A base de obras é o CNO** (o Denys esclareceu): o F10-R06, das camadas da Prefeitura de Juiz de Fora, saiu.

## O que entrou no ERP 1.13 e no Eng Campo 1.3 (fase 11, F11-R01 a F11-R07, 29/11 a 03/12)

1. **A pergunta leva o formato** (`DefinicaoItem`, achatada no JSON): o checklist antigo (`{id, texto}`) continua
   valendo como conformidade, e a medição e o sim ou não calculam a conformidade pelo valor; a pendência continua
   nascendo só do "não conforme". A regra fica em `inspecao-base` e no espelho `formato.ts`.
2. **O relatório é uma lista de blocos** guardada no modelo; o mesmo desenhador em Rust faz o PDF do ERP, da prévia e
   do celular. O relatório de sempre é `Layout::padrao`.
3. **O tema** é a cor principal e a letra de três partes (títulos, subtítulos, texto), só com as fontes padrão do PDF
   (nada embutido). Os temas do Denys ficam numa tabela própria; o modelo guarda a cópia das cores e das letras.
4. **Com o modelo no tipo, a inspeção nova começa pelas perguntas atuais do modelo.** O checklist próprio do
   equipamento (F8-R04) vale para o tipo sem modelo.
5. **As assinaturas** são PNG no cofre, com o nome e o cargo; nenhum CPF. O ERP aceita a inspeção do celular mesmo se
   o modelo sumiu (o PDF sai no padrão); as obrigatórias são conferidas no celular ao concluir.

## O que entrou no ERP 1.14 (fase 12, F12-R01 a F12-R04, 03/12)

1. **O laudo é mais um relatório de blocos**, com o bloco "Conclusão" e as variáveis `{laudo}`, `{conclusao}` e
   `{norma}`; o modelo de checklist guarda o laudo ao lado do relatório (o modelo antigo ganha o laudo padrão).
2. **O bloco "Conclusão" é só do laudo**: o relatório da inspeção vai para o Eng Campo 1.3, que não conhece o bloco.
3. **O laudo nasce ao emitir**, com o número LAU; emitir de novo é a revisão nova do mesmo documento do cliente.
4. **Os dados do laudo vêm da inspeção gravada**, montados pelo mesmo código do relatório da inspeção
   (`relatorio_inspecao::montar`), com o cadastro de hoje.

## O que entrou no ERP 1.15 e no Eng Campo 1.4 (fase 13, F13-R01 a F13-R03, 07/12)

1. **Nada novo na sincronia**: o que o Denys faz antes de parear são as mudanças do celular da fase 8, com os ids
   provisórios. No ERP elas esperam em "Vindos do celular", como as da rua.
2. **O modelo pronto é o tipo do celular**: id negativo (-101 a -108) para o tipo e o modelo, e o equipamento leva a
   chave do pronto. Ao aceitar, o ERP usa o tipo cujo modelo veio desse pronto ou cria os dois, com a auditoria.
3. **Os prontos vão ao celular num JSON gerado do Rust** (`modelos_prontos.json`): o celular e o ERP usam as mesmas
   perguntas, e o teste avisa quando o arquivo fica para trás.
4. **O celular guarda a cópia como veio** (do ERP ou a local) e põe os prontos por cima ao ler: o equipamento ainda
   na fila acha o tipo dele mesmo depois de parear.

## O que entrou no ERP 1.16 e no Eng Campo 1.5 (fase 14, F14-R01 e F14-R02, 07/12)

1. **O resumo é um bloco do relatório**: o Denys muda de lugar ou tira no editor; a migração 0018 põe o bloco nos
   modelos gravados, antes das assinaturas, e não mexe no resto.
2. **A categoria vai no texto da pendência** ("Categoria: texto"): sai igual no ERP, nos PDFs e no laudo, sem coluna
   nova. O item da pendência fora do checklist é "fora-<inspeção>-<n>", que nunca bate com uma pergunta.

## O que entrou no ERP 1.17 e no Eng Campo 1.6 (fase 15, F15-R01 a F15-R05, 08/12)

1. **O celular navega por uma pilha de telas ligada ao histórico do WebView**: o voltar do Android volta uma tela e,
   na tela inicial, fecha o app. A tela inicial é de ícones, como os aplicativos do celular.
2. **Toda correção ainda passa por "Vindos do celular"**: mudanças novas `cliente_editado` e `inspecao_corrigida`.
   O cadastro novo que ainda não foi enviado é corrigido na própria fila, sem mudança nova.
3. **A correção da inspeção não apaga nada**: a versão anterior fica na auditoria e o PDF anterior como a revisão de
   antes. Só as pendências que a própria inspeção abriu mudam.
4. **O endereço do GPS vem do OpenStreetMap, no celular**: o ERP guarda só o ponto (latitude e longitude).

## O que entrou no ERP 1.18 e no Eng Campo 1.7 (fase 16, F16-R01 a F16-R04, 10/12)

1. **Tudo o que o celular cria ainda passa por "Vindos do celular"**: mudanças novas `laudo`, `modelo_novo`,
   `modelo_editado` e `tipo_novo`. O modelo e o tipo novos têm o id provisório, e o tipo espera o modelo, e o
   equipamento espera o tipo.
2. **O número do laudo é sempre do ERP**: o celular usa o número provisório até a importação.
3. **Os PDFs do histórico descem sob pedido** (`doc-<revisão>`), não na sincronia: seriam todos os PDFs de todos os
   equipamentos.
4. **O editor de modelos é o mesmo do ERP**; no celular ele usa os temas e as imagens da cópia. A prévia sai no
   próprio aparelho.
5. **A inspeção começa pelas pendências em aberto**, e cada uma precisa de resposta antes de concluir.

## O que entrou no ERP 1.19 e no Eng Campo 1.8 (fase 18, F18-R01 a F18-R04, 11/12)

1. **A pendência tem responsável:** o dono do equipamento (o cliente, a locadora) ou a obra. O padrão vem da pergunta
   do modelo; o RT troca na inspeção. A pendência antiga é do dono.
2. **Dois relatórios a partir da mesma inspeção:** o completo (o documento do dono, como sempre) e o da obra, gerado
   na hora, completo ou só com a parte dela, como diz o cadastro da obra. O relatório da obra não vira documento.

## O que entrou no ERP 1.20, no CRM 2.49 e no Eng Campo 1.9 (fase 19, F19-R01 a F19-R03, 12/12)

1. **A tela Hoje abre nos blocos das áreas** (a escola dos blocos do SAP Fiori). O número do bloco é só o que pede
   ação (a lição das Live Tiles do Windows); a lista "Precisa de você" fica embaixo, e o menu do topo continua.
2. **Ícones próprios com uma cor por área**, numa fonte só (`app/src/lib/ui/icones-app.json`): o desenho em duas
   camadas e as cores do claro e do escuro. Os mesmos no ERP, no CRM e no Eng Campo.

## O que entrou no ERP 1.21 e no Eng Campo 1.10 (fase 20, F20-R01 e F20-R02, 12/12)

1. **Os modelos prontos da locação completos:** mini grua, elevador de cremalheira e balancim, e o pronto novo da grua
   de torre, no fim da lista (o celular guarda o pronto pela posição). As perguntas da obra já vêm marcadas.

## O que entrou no CRM 2.50 e no ERP 1.22 (fase 21, F21-R01 a F21-R03, 12/12)

1. **Um caminho só para as áreas.** Com os blocos da fase 19, o menu do topo e a tela Hoje abriam as mesmas áreas de
   dois jeitos. O Denys escolheu: o topo troca os grupos por um botão **Áreas**, que abre os mesmos blocos em qualquer
   tela. Ao lado do botão fica o nome da tela aberta.
2. **A tela Hoje não muda:** o bloco dá o número; a lista "Precisa de você" dá o detalhe e o botão da ação.
3. A busca (Ctrl K), o sino, as teclas Alt+número e as configurações continuam no topo.

## O que entrou no ERP 1.23 (fase 22, F22-R01 a F22-R06, 12/12)

1. **O lugar da obra na ficha:** o ponto no mapa e no satélite, a data da foto no ponto, as fotos antigas do lugar
   (uma por data), os dados públicos (IBGE, altitude, endereço do ponto) e o Raio-X da obra.
2. **O fornecedor de satélite fica trocável** (Esri sem chave, Mapbox, Google), como a sincronia do celular.
   Nenhum tem mensalidade. A data da foto e as fotos antigas vêm do arquivo público do Esri.

## O que entrou no CRM 2.51 e no ERP 1.24 (fase 23, primeira entrega, 13/12)

1. **Fontes públicas comuns aos dois Raio-X** (crate `eng-fontes`): obras federais (Obrasgov.br), diários oficiais
   (Querido Diário) e a planta do prédio (OpenStreetMap). O Raio-X do lead e a ficha da obra usam o mesmo código.
2. **Campanha de condomínios:** "Só condomínios edilícios" dispensa o setor. O resto da lista ficou na fase 24.

## O que entrou no CRM 2.52 e no ERP 1.25 (fase 24, segunda entrega, 17/12)

1. **Mais fontes no Raio-X do lead:** Portal da Transparência (com a chave gratuita), CTF do IBAMA, Censo Escolar,
   vagas que citam equipamento (pela busca que já existe, sem raspar sites que proíbem) e o Common Crawl quando o
   site não responde. O Diário Oficial de Juiz de Fora entra no lead e na obra (`eng-fontes`, `diario_jf.rs`).
2. **Bases locais grandes ficam em lote:** o CTF, o Censo Escolar, a RAIS, o Novo Caged e as CAT são importados em
   Configurações › Bases públicas, só das UFs da Receita. A RAIS e o Caged vêm do FTP do Ministério do Trabalho em 7z
   e são lidos sem descompactar no disco; das CAT não se guarda nada da pessoa.
3. **Setores da cidade** é uma tela de Prospectar, no molde de lista: as abas trocam a ordem (empregados, acidentes,
   acidentes por mil empregados, contratando mais).

## O que entrou no CRM 2.53 (fase 25, 17/12)

1. **Faixas configuráveis num lugar só:** `eng_plataforma::faixas` confere as faixas (nome e limite, a última sem
   limite). O CRM usa para m² e capital social; o JF Obras, para m².
2. **A lista da base é a campanha sem o lead:** a tela Base da Receita usa os mesmos `Filtros` e o mesmo SQL do
   público da campanha. Assim, "Criar campanha com estes filtros" dá o mesmo público.
3. **As faixas de capital ficam na camada de comandos:** o módulo das campanhas não passa a depender dos parâmetros.

## O que entrou no CRM 2.54 (fase 26, 18/12)

1. **Relatório de funcionamento:** o programa confere a si mesmo e grava um arquivo de texto para o suporte.
2. **Só leitura e sem dado de cliente:** contagens, datas, cruzamentos e mensagens de erro, sem CNPJ, nome nem chave.
3. **Sondar sem baixar:** cada base pública responde o arquivo mais novo do portal. O endereço e o formato da
   listagem ficam conferidos sem o download de centenas de megabytes.

## O que entrou no CRM 2.55 (fase 27, 18/12)

1. **As bases locais em todo lead:** o cruzamento com as bases importadas é barato (consultas ao banco). Ele roda na
   fila, sem internet; o dossiê inteiro (com a internet) continua só no Raio-X da empresa.
2. **Falha anotada por base:** uma importação que falha não para as outras e deixa o erro para a tela e o relatório.

## O que entrou no CRM 2.56 (fase 28, 18/12)

1. **O TLS do Windows nos downloads do governo:** o Windows completa a cadeia do certificado como o navegador.
2. **O erro de rede diz a causa:** certificado, DNS, tempo ou conexão, em português e sem o endereço.

## O que entrou no CRM 2.57 (fase 30, 19/12)

1. **As obras do CNO como no JF Obras:** o padrão é qualquer início; a configuração com o padrão antigo mudou.
2. **A lista em páginas:** 200 obras por página, com o total, no lugar do limite de 1000.
3. **A empresa da obra:** o Raio-X do CNPJ pela base da Receita e pelas bases importadas, sem internet e sem gravar.

## O que entrou no ERP 1.26 (fase 31, 21/12)

1. **A aba Vistorias:** as inspeções do período numa lista só, agrupada por cliente, obra, equipamento ou mês.
2. **O relatório do período:** o resumo é desenhado no `eng-erp-inspecao-base` (sem banco); com os completos, os PDFs
   de cada vistoria entram depois dele, juntos pelo `lopdf` (a página leva o que herdava do nó `Pages`).

## Fases seguintes

Feitas: ERP 1.4 (fase 2), ERP 1.5 + Financeiro 1.4 (fase 3), Eng CRM 2.43 (fase 4), ERP 1.6 + CRM 2.44 (fase 5), CRM 2.45 + ERP 1.7 + Financeiro 1.5 (fase 6), CRM 2.46 + ERP 1.8 + Financeiro 1.6 (fase 7) ERP 1.9 e 1.10 + Eng Campo 1.0 e 1.1 (fase 8) CRM 2.47 + ERP 1.11 + Eng Campo 1.2 (fase 9) CRM 2.48 + ERP 1.12 (fase 10) ERP 1.13 + Eng Campo 1.3 (fase 11) ERP 1.14 (fase 12) ERP 1.15 + Eng Campo 1.4 (fase 13) ERP 1.16 + Eng Campo 1.5 (fase 14), ERP 1.17 + Eng Campo 1.6 (fase 15) , ERP 1.18 + Eng Campo 1.7 (fase 16) , ERP 1.19 + Eng Campo 1.8 (fase 18) ERP 1.20 + Eng Campo 1.9 + CRM 2.49 (fase 19), ERP 1.21 + Eng Campo 1.10 (fase 20) CRM 2.50 + ERP 1.22 (fase 21) ERP 1.23 (fase 22), CRM 2.51 + ERP 1.24 (fase 23) CRM 2.52 + ERP 1.25 (fase 24), CRM 2.53 (fase 25), CRM 2.54 (fase 26), CRM 2.55 (fase 27), CRM 2.56 (fase 28), CRM 2.56.1 (fase 29), CRM 2.57 (fase 30), ERP 1.26 (fase 31) e ERP 1.26.1 + Eng Campo 1.11 (fase 32). O que vier depois entra como fase nova em `docs/acabamento/`.
