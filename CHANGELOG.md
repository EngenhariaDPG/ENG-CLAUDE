# Changelog

## 2.57.0 — 2026-12-19

**Fase 30: as obras do CNO como no JF Obras e a empresa da obra** (`docs/acabamento/fase-30.md`, F30-R01 a F30-R03).

- **As mesmas obras do JF Obras:** o padrão passa a qualquer início (antes, só os últimos 24 meses). A configuração
  com o padrão antigo mudou sozinha; clique "Atualizar agora" uma vez. A tela abre na aba nova "Todas" (F30-R01).
- **Sem o limite de 1000:** a lista mostra 200 obras por página, com o total e "Anterior"/"Próxima" (F30-R02).
- **A empresa da obra:** "Ver a empresa (Raio-X)" mostra a empresa da base da Receita e o Raio-X dela com as bases
  importadas, sem internet. "Raio-X completo" cadastra a empresa e abre a ficha no Raio-X (F30-R03).

## 2.56.1 — 2026-12-18

**Fase 29: o IBAMA, o Querido Diário e o OpenStreetMap** (`docs/acabamento/fase-29.md`, F29-R01 a F29-R03).

- **CTF do IBAMA:** lê o zip novo do portal (um CSV por UF). Quando o portal está fora do ar (hoje o endereço não
  existe na internet), a mensagem diz isso (F29-R01).
- **Fontes do Raio-X:** no Windows, usam o TLS do Windows; o erro diz a causa (certificado, DNS, tempo) (F29-R02).
- **Planta do prédio (OpenStreetMap):** um servidor novo que responde; a página de erro de um servidor com defeito
  vira uma frase; o erro mostra cada servidor (F29-R03).

## 2.56.0 — 2026-12-18

**Fase 28: as importações que falharam** (`docs/acabamento/fase-28.md`, F28-R01 a F28-R03).

- **Windows:** os downloads das bases públicas usam o TLS do Windows, o mesmo do navegador. Os sites do governo que
  mandam o certificado pela metade (o CTF do IBAMA e o INEP, pela causa provável) passam a baixar (F28-R01).
- **Erros de rede em português:** a falha diz se foi o certificado, o DNS, o tempo ou a conexão (F28-R02).
- **RAIS e Novo Caged:** o 7z com o arquivo `.COMT` ou sem extensão passa a ser lido; o erro lista o que veio no
  arquivo (F28-R03).

## 2.55.0 — 2026-12-18

**Fase 27: as bases importadas nas campanhas** (`docs/acabamento/fase-27.md`, F27-R01 a F27-R06). Veio do
relatório de funcionamento: o Raio-X dos leads não consultava nenhuma base importada.

- **Fila das campanhas:** a análise, a nota e o Raio-X do lead cruzam o CNPJ com as bases importadas (PGFN, SIF,
  Semad, sanções, RNTRC, Cadastur, CNES, obras do CNO, IBAMA e escolas), sem internet. A dívida e as sanções viram
  pontos de atenção; o SIF, a licença e a obra viram evidência de necessidade (F27-R01).
- **Público da campanha e Base da Receita:** "Está na base" ganhou a PGFN, a Semad, o IBAMA e as escolas; "Não está
  na base" tira quem aparece (ex.: dívida ativa). Base não importada aparece desligada (F27-R06).
- **Bases públicas:** uma base que falha não para as outras, e o erro fica na tela e no relatório (F27-R05).
- **Windows:** o espaço livre do disco passa a ser medido (o aviso de disco cheio e a conferência antes de importar
  a Receita não funcionavam) (F27-R02).
- **Supervisor:** o último backup é o mais novo de verdade, automático ou manual (F27-R03).
- **Relatório de funcionamento:** cruzamento parcial esperado é informação, não atenção (F27-R04).

## 2.54.0 — 2026-12-18

**Fase 26: relatório de funcionamento** (`docs/acabamento/fase-26.md`, F26-R01 a F26-R06). Pedido do Denys: um
relatório do Eng CRM instalado que mostre se as bases, os cruzamentos e as integrações funcionam.

- **Tela Relatório de funcionamento** (atalho em Configurações › Sistema e na paleta): gera em segundo plano, mostra
  as falhas e as atenções primeiro e grava `relatorio-funcionamento-AAAAMMDD-HHMM.md` na pasta de diagnóstico.
- **O que confere:** o programa (banco, disco, supervisor, tarefas de fundo), as integrações configuradas (sem mostrar
  chave), as bases locais (Receita por UF, obras do CNO, as 11 bases públicas, tabelas de apoio, licitações e radar),
  os cruzamentos (municípios, CNAEs, obras, CRM e cada base pública × Receita, pela raiz do CNPJ) e o uso das fontes
  nos Raio-X dos últimos 90 dias.
- **Teste ao vivo** (opcional): roda as fontes do Raio-X e a busca para uma empresa de teste (CEMIG, ou o CNPJ
  digitado), pergunta a cada portal o arquivo mais novo sem baixar e testa licitações, radar, endereços, mapa e IA.
- O arquivo não leva dado de cliente, senha nem chave.

## 2.53.0 — 2026-12-17

**Fase 25: filtros e faixas na base da Receita e nas obras do CNO** (`docs/acabamento/fase-25.md`, F25-R01 a
F25-R03). Pedido do Denys: os filtros do JF Obras no CRM e a mesma lógica para a base de CNPJ.

- **Obras do CNO:** o tamanho pelas faixas de m² (configuráveis em *O que guardar*) ou pelos m² digitados, a pessoa
  responsável (jurídica ou física) e a ordem (mais novas, maior ou menor área, responsável, PJ ou PF primeiro) (F25-R01).
- **Campanha nova:** capital social mínimo e máximo, com as faixas de capital (Configurações › Campanhas e busca);
  número de estabelecimentos; natureza jurídica (limitada, S.A., individual, cooperativa, associação, condomínio,
  pública, sociedade simples); bairros; começo do CEP (F25-R02). As campanhas antigas abrem com o mesmo público.
- **Tela Base da Receita** (Prospectar): as empresas da base local com os mesmos filtros, 100 por página, com porte,
  capital e faixa, idade, estabelecimentos e contato; sete ordens; *Exportar CSV* (até 50.000 linhas, na pasta
  Exportações); *Criar campanha com estes filtros* abre a campanha nova já preenchida (F25-R03).

## 2.52.0 — 2026-12-17

**Fase 24: fontes novas no Raio-X, segunda entrega** (`docs/acabamento/fase-24.md`, F24-R01 a F24-R07, com o Eng ERP
1.25.0). O resto da lista de fontes gratuitas do Denys (12/12).

- **Contratos federais (Portal da Transparência):** os contratos da empresa com o governo federal, com o órgão, o
  valor e o link (F24-R01). Precisa da chave gratuita do portal, em Configurações › Validação de contatos.
- **Atividades poluidoras (CTF do IBAMA):** a categoria e a atividade da empresa no Cadastro Técnico Federal (F24-R02).
- **Escolas privadas (Censo Escolar do INEP):** a escola da empresa ou da mantenedora, com matrículas, salas com
  ar-condicionado, gerador, elevador e piscina (F24-R03).
- **Vagas que citam equipamento:** caldeira, ponte rolante, munck e outros, pela busca que o CRM já usa (F24-R04).
- **O site pela cópia do Common Crawl** quando o site da empresa não responde (F24-R05).
- **Tela Setores da cidade** (Prospectar): os setores com mais empregados (RAIS), o saldo de 12 meses (Novo Caged) e
  os acidentes de trabalho (CAT do INSS), com a taxa por mil empregados (F24-R06).
- **O Diário Oficial de Juiz de Fora:** os atos que citam o CNPJ ou a razão social (F24-R07).
- Quatro bases novas em Configurações › Bases públicas: CTF do IBAMA, Censo Escolar, Empregos por setor e Acidentes de
  trabalho. Guardam só as UFs da base da Receita; das CAT, nada da pessoa acidentada.
- **Correção:** a dica da busca de Entradas cortava no fim em telas de 1366 px; ficou mais curta.

## 2.51.0 — 2026-12-13

**Fase 23: fontes novas no Raio-X, primeira entrega** (`docs/acabamento/fase-23.md`, com o Eng ERP 1.24.0). Pedido do
Denys: a lista de fontes gratuitas de 12/12.

- **Obras federais (Obrasgov.br):** os contratos de obra federal em que a empresa é a fornecedora (F23-R01).
- **Diários oficiais (Querido Diário):** as menções do CNPJ ou da razão social nos últimos dois anos (F23-R02).
- **Planta do prédio (OpenStreetMap):** a área do contorno do prédio no endereço, o tipo e os andares (F23-R08).
- **Campanha de condomínios:** "Só condomínios edilícios" (natureza jurídica 308-5), sem precisar de setor (F23-R07).
- O "quem ganhou" do PNCP já existia; o resto da lista (Portal da Transparência, IBAMA, Censo Escolar, vagas,
  Common Crawl, RAIS/Caged/CAT e o diário de Juiz de Fora) foi para a fase 24.

## 2.50.0 — 2026-12-12

**Fase 21: o botão Áreas no lugar do menu do topo** (`docs/acabamento/fase-21.md`, F21-R01 a F21-R03, com o Eng ERP
1.22.0). Pedido do Denys: o menu do topo e os blocos da tela Hoje abriam as mesmas coisas.

- **O topo tem o botão Áreas:** abre as telas em blocos, de qualquer tela, com o ícone da área e a tecla Alt+número.
  Esc, um clique fora ou a escolha de uma tela fecha. Ao lado do botão fica o nome da tela aberta.
- Os grupos do menu (Clientes, Vender, Prospectar) saíram do topo e viraram as seções do painel.
- A tela Hoje não muda: os blocos com o número e a lista "Precisa de você" com a ação.

## 2.49.1 — 2026-12-12

- **Correção:** no Eng Campo 1.9.0 (no Galaxy A57) os ícones das áreas sumiram. A política de segurança dos apps
  recusava as cores postas numa tag de estilo criada na hora; agora cada ícone leva as cores no próprio elemento. O
  mesmo valia para o menu e os blocos do ERP e do CRM instalados. Novo `fase19.py` confere com essa política.

## 2.49.0 — 2026-12-12

**Fase 19: a tela de blocos e os ícones com personalidade** (`docs/acabamento/fase-19.md`, F19-R01 a F19-R03, com o
Eng ERP 1.20.0 e o Eng Campo 1.9.0). Pedido do Denys: levar a tela de ícones do celular para o computador.

- **Hoje abre nos blocos das áreas:** Empresas, Funil, Entradas, Propostas, Carteira, Parceiros, Campanhas,
  Licitações, Obras do CNO, Raio-X, E-mail e Resultados. O bloco mostra o número que pede ação (retornos vencidos,
  contatos sem resposta, propostas sem retorno, serviços a renovar, obras novas no CNO, respostas de e-mail); a borda
  em destaque é o que precisa de você, e o ponto vermelho, o que já venceu.
- **Ícones próprios com uma cor por área**, desenhados para o Eng, no claro e no escuro; o menu do topo usa os mesmos.
- O menu do topo, a lista "Precisa de você" e os números do mês continuam.

## 2.48.0 — 2026-11-29

**Fase 10: mais bases públicas** (ADR 0049, `docs/acabamento/fase-10.md`, F10-R01 a F10-R05 e F10-R08). Pedido do
Denys: as bases da pesquisa ("As cinco juntas") e o Cadastro Nacional de Obras também.

- **Configurações → Bases públicas** ganha quatro bases, importadas e cruzadas pelo CNPJ como as outras:
  - **Empresas punidas (CEIS e CNEP)**, da CGU: a ficha da empresa mostra um aviso em vermelho quando há sanção em
    vigor, e o Raio-X põe a sanção em "atenção";
  - **Transportadoras de carga (RNTRC)**, da ANTT: munck, guindaste e transporte pesado (rigging, NR-11 e NR-12);
  - **Hotéis e pousadas (Cadastur)**, do Ministério do Turismo: PMOC;
  - **Equipamentos de saúde (CNES)**: hospitais e clínicas com ar-condicionado central, gerador, usina de oxigênio,
    caldeira ou autoclave (PMOC, NR-13, gases), só das UFs da base da Receita.
- **O Raio-X** mostra o que cada base diz da empresa, e também as obras ativas do CNO em que ela é a responsável.
- **Campanhas:** o filtro "Está na base" (obra ativa no CNO, RNTRC, Cadastur, CNES ou SIF) e as empresas punidas
  fora do público por padrão (com a opção de manter).
- Por dentro: migração 0030 e a leitura comum das bases (o arquivo mais novo dos portais de dados abertos, as colunas
  pelo nome, CSV ou planilha xlsx).

## 2.47.0 — 2026-11-28

**Fase 9: o Cadastro Nacional de Obras (CNO)** (ADR 0049, `docs/acabamento/fase-9.md`, F9-R03 e F9-R04). Pedido do
Denys: "Cadastro nacional de obras, quero adicionar esses dados também" — para achar obras novas.

- **Obras do CNO (Prospectar):** as obras novas das cidades que você escolhe, tiradas do arquivo aberto do Cadastro
  Nacional de Obras da Receita (`cno.zip`, cerca de 300 MB, atualizado todo dia útil). *O que guardar*: as cidades
  (uma por linha, "Juiz de Fora/MG"), as situações (padrão: ativas) e o início mínimo (padrão: últimos 24 meses).
  *Atualizar agora* baixa em segundo plano, com o andamento e *Parar*; a cópia do computador serve enquanto a Receita
  não muda o arquivo (o Eng ERP usa a mesma cópia).
- Cada obra mostra a cidade, o endereço, o início, a área, a situação e o responsável (a construtora, o incorporador
  ou o dono), com o telefone e o e-mail quando a base da Receita (CNPJ) do Eng CRM tem a empresa.
- **Tenho interesse:** acha a empresa pelo CNPJ (ou cadastra agora, com o contato da base da Receita) e cria a
  oportunidade com a origem nova **Obra nova (CNO)**. *Descartar* guarda o motivo; *Reabrir* volta para as novas.
  Nada é apagado: a obra que sai do arquivo da Receita fica marcada.
- **O Hoje** conta as obras novas que chegaram desde a última vez que você abriu a lista.
- Por dentro: migração 0029 (`crm.obra_cno`), crate novo `eng-cno` (baixa retomando de onde parou e lê o arquivo sem
  abrir tudo na memória), comandos `obra_cno_*`.

## 2.46.0 — 2026-11-21

**Banho de loja, fase 7: instalador e primeira abertura** (ADR 0049, `docs/acabamento/fase-7.md`). Nenhum dado muda.

- **Assistente da primeira abertura:** o escritório, o catálogo, o e-mail e a IA local (os dois últimos opcionais),
  no mesmo molde do Eng ERP. Abre sozinho só na primeira abertura; quem já usa o Eng CRM não é interrompido. Dá para
  pular e abrir de novo em Configurações → Primeira abertura.
- **Instalador com a mesma cara do Eng ERP:** imagens no mesmo desenho, com o cubo e o azul do Eng CRM; boas-vindas
  em três linhas; cada etapa acima da barra ("Baixando o banco de dados e a IA, 4 de 5"); "Abrir o Eng CRM"
  marcado no fim; a desinstalação abre dizendo onde os dados ficam (nada é apagado). O nome é Eng CRM em todo texto.
- **Tela de abertura igual à do Eng ERP**, com a etapa no mesmo texto ("Ligando o Eng CRM…").

## 2.45.0 — 2026-11-20

**Banho de loja, fase 6: o mesmo visual nos dois programas** (ADR 0049, `docs/acabamento/fase-6.md`). Só muda a
aparência e o lugar das coisas; nenhum dado muda.

- **Listas no mesmo molde** (Empresas, Propostas, Carteira, Entradas, Parceiros, Campanhas, Personas, Licitações): o
  título com uma linha de explicação, a busca à esquerda, os filtros, uma ação principal à direita e as abas com a
  contagem. Os filtros de situação que eram uma lista de escolha viraram abas; "arquivadas" é sempre a caixa
  "Ver arquivadas"; Propostas ganhou "Ver substituídas".
- **Cinco cores de situação** iguais às do ERP: cinza (rascunho), azul (em andamento), amarelo (atenção), vermelho
  (atrasado) e verde (concluído). O roxo saiu. O azul das situações tem cor própria, a mesma nos dois programas.
- **Quatro tamanhos de texto**: título da página, título do cartão, texto e legenda.
- **Uma ação principal por tela**: a lista vazia, as escolhas (filtro, classificação) e o "Responder" da linha usam o
  botão comum.
- **Modo escuro revisado**: o texto sobre as cores cheias (botão principal, contador do sininho) ficou escuro, com
  contraste; listas de escolha que cortavam o texto ficaram mais largas.
- **Os mesmos ícones do ERP** (uma família só, `$lib/ui/icones.ts`); o logotipo de cada programa continua na barra.

## 2.44.0 — 2026-11-20

**Banho de loja, fase 5: um dono para cada coisa** (ADR 0049, `docs/acabamento/fase-5.md`). Com o Eng ERP 1.6 ligado,
o **ERP é o dono do catálogo e do preço** (decisão de 16/11). Sem o ERP, nada muda.

- **Catálogo só para ler** com o ERP ligado: a cópia vem a cada conversa (`PUT /integracao/v2/catalogo`), com
  "Editar no Eng ERP". Salvar ou arquivar um serviço aqui é recusado.
- **Juntar os dois catálogos:** a conferência mostra os serviços do CRM com o mesmo nome de um do ERP; "Juntar" arquiva
  o do CRM, ligado ao do ERP (nada é apagado).
- **Obrigações** podem apontar para o serviço do ERP pelo código; o Raio-X segue indicando.
- **Preço no ERP:** "Orçar no Eng ERP" é a ação principal da oportunidade; o Resumo mostra o orçamento de lá; a
  proposta perde a composição do preço.
- **Contratos do ERP na carteira** e na ficha da empresa, só para ler (`PUT /integracao/v2/contratos`), com "Abrir no
  Eng ERP".
- **Atalho entre as fichas:** "Abrir no Eng ERP" no menu "…" da empresa abre a ficha do mesmo cliente no ERP.
- Migração 0028 (`servico_catalogo.id_erp`, `codigo_erp`, `substituido_por`; `exigencia_cnae.servico_codigo_erp`;
  `crm.contrato_erp`).

## 2.43.0 — 2026-11-20

**Banho de loja, fase 4: o CRM fica igual ao ERP de usar** (ADR 0049, `docs/acabamento/fase-4.md`). Nenhuma regra
de negócio muda; a ligação com o Eng ERP fica como está.

- **Hoje com uma lista só** ("Precisa de você"), a mais urgente no alto, cada linha com o botão da tela que resolve:
  retornos vencidos, contatos sem resposta, serviços vencidos da carteira, propostas sem retorno há 7 dias,
  oportunidades sem próximo passo, respostas de e-mail e renovações. Três números do mês que abrem a lista deles, sem
  repetir a lista; a agenda de hoje à direita.
- **Sininho e tela inicial**, iguais aos do ERP: o sininho mostra o que precisa de você em qualquer tela;
  Configurações → Tela inicial escolhe Hoje, Funil, Empresas ou a última oportunidade aberta.
- **Oportunidade no molde de ficha:** caminho Empresas › empresa › oportunidade, ação principal, menu "…", barra de
  etapas com os estágios (clique para mover) e as abas Resumo, Qualificação e visita, Propostas e Atividades. Ganha ou
  perdida não mostra mais objeções nem perguntas abertas.
- **Proposta em leitura fora do rascunho**, com a barra Rascunho › Enviada › Aceita e a ação principal pela situação:
  Enviar, Registrar o aceite (com Registrar a recusa ao lado), Gerar revisão.
- **Empresa e campanha** com o mesmo cabeçalho; as abas e as ações continuam (Arquivar foi para o menu "…").
- **Funil cabe na tela** (1366 px com Ganha e Perdida à vista) e cada cartão mostra o próximo passo e a data.
- **Números que abrem a lista:** os de Entradas filtram a tabela (Vendas e Custo por venda ficam na tabela por canal);
  os de Resultados levam às propostas, à agenda e às campanhas. Entradas, Carteira e Propostas abrem filtradas pelo
  endereço (`?situacao=`, `?visao=`, `?status=`).

## 2.42.0 — 2026-11-17

**Banho de loja, fase 1: a navegação segue o dia de trabalho** (ADR 0049). Pedido do Denys. Nenhum dado muda.

- **Menu novo:** Hoje · Vender (Entradas, Funil, Propostas, Carteira) · Clientes (Empresas, Parceiros) · Prospectar
  (Campanhas, Licitações, Raio-X, E-mail) · Resultados (o antigo Gestão → Vendas). O grupo "Cadastros" saiu.
- **Telas irmãs viraram abas:** Hoje · Agenda (Alt+2 continua), Empresas → Lista · Mapa, Campanhas · Personas · Setores.
  Os endereços antigos continuam abrindo a mesma tela.
- **Engrenagem no alto → Configurações** com uma lista à esquerda em grupos (Escritório, Contato com clientes,
  Prospecção, IA e integração, Sistema) e uma página por vez; o catálogo de serviços e as obrigações por atividade
  moram ali. "Ajustar" em "O que está ligado" abre a página certa.
- **Prumo sempre na barra do topo** (Ctrl J); o rodapé mostra "Tudo certo" (ou o problema) e os atalhos, sem o nome do
  banco e a porta.
- **A oportunidade abre na situação:** a qualificação vem resumida com o que falta saber; "Preencher" abre as perguntas.
- As áreas Ganha e Perdida do funil ficam sempre com a cor delas. As mensagens que citavam o menu antigo foram
  corrigidas. O instalador assina "Eng CRM" (ainda dizia "Eng — Comercial").
- Por dentro: o mapa carrega o Leaflet só quando aparece (o teste da tabela de rotas tinha parado de rodar na 2.41).

## 2.41.0 — 2026-11-16

- **Mapa dos clientes** (menu Clientes, ADR 0048), pedido do Denys: cada cliente num ponto do mapa (OpenStreetMap,
  precisa de internet); "Todas as empresas" e, escolhendo uma campanha, os contatos dela em laranja (sem repetir os que
  já viraram empresa). Sem o endereço procurado, o ponto fica no centro da cidade (tabela dos 5.570 municípios, sem
  internet); "Localizar os endereços" procura cada um no OpenStreetMap, um por segundo, e guarda. O mesmo mapa do Eng
  ERP 1.3.

## 2.40.0 — 2026-11-16

- **Os dados da empresa vão para o Eng ERP:** a porta de integração ganhou `GET /integracao/v1/escritorio` (razão
  social, nome fantasia, CNPJ, CREA, responsável, telefone, e-mail, endereço, cidade, UF e dados bancários). No Eng
  ERP 1.2.1, Dados da empresa → "Trazer do Eng CRM" preenche o formulário com eles. Pedido do Denys.

## 2.39.0 — 2026-11-15

- Registro que não existe: a mensagem ficou "Não achei este registro (…); ele pode ter sido arquivado".
- O menu do topo não encavala mais os nomes longos (o mesmo componente do Eng ERP 0.8.1).
- Por dentro: o motor do Prumo passou a servir dois programas (perfil do Eng CRM e do Eng ERP, ADR 0044). Para o
  Eng CRM nada muda: mesmas ferramentas, manual e telas.

## 2.38.0 — 2026-11-15

**O Eng Comercial agora se chama Eng CRM** e conversa com o Eng ERP 0.7 (ADR 0043). É o mesmo programa: instalar
por cima da 2.37 mantém dados, configurações, IA e a pasta; só o nome (janela, atalho, instalador) muda.

- **"Orçar no ERP"** na oportunidade (aparece com a integração ligada): o pedido vai para a caixa de entrada do Eng
  ERP, com o cliente, o serviço, o valor estimado e as notas. O orçamento é feito lá.
- **A proposta feita no ERP move o funil**: enviada leva a oportunidade para Proposta com o valor; aceita, para
  Ganha; recusada, para Perdida com o motivo. Tudo vira nota na história.
- **O Eng Gestão antigo vai para o ERP**: os contratos e as contas que ficaram guardados no banco (só leitura desde a
  2.22) são entregues ao ERP quando ele pede; o ERP importa como rascunho e conta em aberto.
- **Desinstalar** com o Eng ERP instalado: a pergunta de apagar a IA avisa que o ERP pode estar usando o mesmo
  modelo (o padrão passa a ser Não).
- **IA local: usar o modelo que o Eng ERP já baixou** (ADR 0040). Em Configurações → IA local aparece "Já baixados
  por outro programa do Eng", com "Usar este": o Eng aponta para o mesmo arquivo, sem baixar de novo nem copiar.
  Antes de baixar, o Eng também procura o modelo e o motor na pasta do ERP (opção ligada por padrão).
- Por baixo, sem mudança para quem usa: pastas, portas e banco escolhidos pela identidade do produto, conexão com o
  esquema de cada produto e o painel da IA comum ao Comercial e ao ERP. A consulta de CNPJ foi para a base comum
  (`eng_sistema::cnpj`, o Eng ERP também usa) e a plataforma ganhou `validar_cpf`; abrir link e pasta foi para
  `eng_sistema::abrir`.

## 2.37.0 — 2026-11-13

**O Eng Comercial pronto para conversar com o Eng ERP** (ADR 0039; o ERP em si vem depois).

- **Configurações → Integração com o Eng ERP**: abre uma porta (8794) para o ERP conversar com o Comercial, só neste
  computador ou na rede, com uma chave de acesso (gerada ao ligar; "Gerar chave nova" troca). A tela mostra o
  endereço e a chave para copiar no ERP, o último contato, as mudanças esperando o ERP e os avisos que ele mandou.
- **O que vai para o ERP**: clientes (com contatos), o catálogo de serviços, as vendas fechadas (proposta aceita, itens,
  condições, quem aceitou) e as oportunidades perdidas. O ERP busca quando estiver aberto: nada se perde se ele
  ficar dias desligado.
- **O que volta do ERP**: OS concluída marca os itens da venda como entregues (a carteira passa a contar a validade e
  lembra a renovação), contrato ativo leva o vencimento ao fim do contrato, fatura atrasada vira cobrança na agenda (e
  a paga fecha a cobrança); tudo vira nota na história do cliente. Aviso de cliente que não está no Comercial fica
  marcado para "Refazer" depois de cadastrar.
- **O que está ligado** ganhou o item "Eng ERP".
- O contrato da conversa (versão 1) está em `docs/integracao/eng-erp-v1.md`, para o ERP ser escrito contra ele.

## 2.36.0 — 2026-11-13

**Persona, manual de vendas e a IA aprendendo com as suas correções** (ADR 0038).

- **Personas** (Prospectar → Personas): para quem as campanhas falam — cargo, empresa, dores, o que ganha resolvendo,
  objeções ("objeção: como responder") e como falar. Dois exemplos prontos para adaptar (gestor de manutenção da
  indústria e dono de construtora).
- **Persona na campanha**: escolha na tela da campanha. A IA escreve as mensagens para ela; o roteiro de ligação usa o
  cargo na abertura, as dores nos motivos e nas perguntas e as objeções da persona primeiro.
- **Manual de vendas** (Configurações → Treino da IA de vendas): o Eng vem com um manual (dor → ganho, SPIN, gatilhos
  mentais usados com honestidade, estrutura por canal, objeções, o que nunca fazer) que a IA segue ao escrever. Edite
  do seu jeito; "Voltar ao padrão" desfaz.
- **A IA aprende com as suas correções**: quando você corrige uma mensagem que a IA escreveu, o Eng guarda o antes e o
  depois, e as últimas correções do mesmo canal vão de exemplo nas mensagens seguintes. Em Configurações → Treino da
  IA de vendas você vê o que ela aprendeu e pode "Esquecer" qualquer correção. Na tela do lead, a mensagem diz quando
  foi escrita pela IA.

## 2.35.0 — 2026-11-07

**O que está ligado, pesquisa pelo Google e probabilidade pela qualificação** (ADR 0037, pedidos do Denys).

- **Configurações → O que está ligado** (no topo): cada função que depende de algo de fora — banco, backup,
  atualização, IA local, base da Receita, bases públicas, busca na web, Google Maps, fila de pesquisa, envio de
  e-mail, leitura das respostas e do formulário, WhatsApp e editais do PNCP — com a situação (ligado, atenção,
  desligado), o que se perde sem ela e o botão para ajustar.
- **Pesquisa pelo Google, sem API**: a busca dos leads passa a ser no Google (lido da página, no navegador). O Eng
  abre os primeiros resultados (3, ajustável de 0 a 5) além do site da empresa; uma página só dá contato se tiver o
  CNPJ da empresa. Ritmo de pessoa: ao menos 20 s entre buscas.
- **Google Maps lido da página**: telefone, endereço, site e se a empresa fechou, sem a chave da API. O lugar entra na
  validação de contatos como se viesse da chave (a chave continua valendo, se você tiver).
- **"Mostrar a janela do navegador"**: você vê a pesquisa acontecendo e, se o Google pedir "não sou um robô", resolve
  na janela e a pesquisa segue. Sem janela, o Eng busca no DuckDuckGo por 20 minutos e volta ao Google.
- **Botões "Google" e "Maps"** no lead: abrem a busca da empresa no seu navegador, para conferir à mão.
- **Probabilidade pela nota da qualificação**: cada estágio tem uma faixa e a nota da ficha põe a oportunidade dentro
  dela (uma ficha 75/100 ainda em prospecção fica perto de 24%, não mais 10%). A previsão de vendas usa essa probabilidade. As fichas já
  preenchidas foram recalculadas.
- **Retomar a fila na campanha**: "Retomar" e "Pausar" na faixa da fila, sem ir às Configurações; a faixa mostra o
  buscador em uso.
- **Tarefas**: a revisão comercial e o questionário da semana não acumulam mais (a da semana nova fecha a antiga);
  títulos mais curtos ("2º follow-up PR-0012 — Alfa Engenharia", "Renovar Laudo NR-13 — Beta").
- **Navegador preso**: quando o Eng era fechado à força, o Edge sem janela que ele abriu continuava rodando e prendia
  o perfil; na vez seguinte a pesquisa ficava sem navegador (e, portanto, sem Google). Agora o Windows fecha o
  navegador junto com o Eng e, se o perfil ainda estiver preso, o Eng usa um perfil reserva.
- Saiu o link "Eng Campo" das Configurações (não levava a lugar nenhum).

## 2.34.0 — 2026-11-07

**Menu no topo e telas na largura da janela** (pedido do Denys).

- O menu lateral saiu: as telas ficam na barra do topo em seis grupos — Hoje, Vender, Clientes, Prospectar, Gestão e
  Cadastros —, cada um abrindo a lista das telas dele (grupo de uma tela só, como Gestão, é link direto). O grupo da
  tela aberta fica aceso; Esc fecha, as setas andam entre os itens e entre os grupos. Alt+0 a 9, Ctrl K e "/" seguem
  iguais; Catálogo, Obrigações, Setores e Configurações também entram no "Ir para" da busca.
- As telas deixaram de ficar numa coluna estreita no meio: ocupam a largura inteira da janela.
- A tela de abertura não fala mais em "Comercial · Técnico · Gestão" (o Eng é só o comercial desde a 2.22): agora
  diz "Clientes · Propostas · Prospecção". A janela e a barra se chamam só "Eng".

## 2.33.0 — 2026-11-06

**Números por canal, receita da carteira e satisfação** (ADR 0036).

- **Números por canal** (Vendas → Revisão da semana): prospecção ativa, quem procura, indicação e parceiros,
  licitações e carteira, com contatos, oportunidades, propostas, vendas, valor, ticket, conversão, dias até fechar e o
  custo por venda dos anúncios; 30, 90, 180 ou 365 dias. Com meta, a parte da meta que falta para cada canal.
- **Venda nova × carteira**: a previsão mostra, ao lado do funil, as renovações que vencem em 30, 60 e 90 dias e a
  receita recorrente por mês; a meta mostra quanto do vendido veio da carteira.
- **Sugestões da semana**: anúncio que gastou sem vender e o canal que mais vendeu.
- **Satisfação e depoimentos** (Carteira): NPS, quantos recomendam e quantos ficaram insatisfeitos; na avaliação,
  "o cliente autorizou usar como depoimento", e a lista de depoimentos com "Copiar". A mensagem de pós-entrega
  pergunta se pode usar o comentário.

## 2.32.0 — 2026-11-06

**Cadência de vários toques e roteiro de ligação** (ADR 0035).

- **Cadência por campanha**: depois do primeiro contato, os toques seguintes com dia e canal (padrão: WhatsApp no dia
  3, ligação no dia 7, último e-mail no dia 14). Edite na faixa "Cadência" da campanha. Enquanto o lead não responde, a
  agenda traz o toque do dia; o anterior fecha sozinho, e tudo fecha quando o lead responde. Campanha pausada não puxa
  toques.
- **Roteiro de ligação**: abertura pronta, por que ligar (gancho e necessidades do Raio-X), perguntas, objeções comuns
  com a resposta e o histórico do lead. "Ligar (roteiro)" no lead ou "Roteiro" na tarefa.
- **Resultado em um clique**: não atendeu, pediu retorno (com a data), interessado, sem interesse ou não ligar mais,
  com a nota da conversa; a tarefa da agenda fecha junto.
- A mensagem do toque por WhatsApp já sugere o WhatsApp; mensagens sem serviço na campanha não ficam mais com "sobre ?".

## 2.31.0 — 2026-11-06

**Opções na proposta e checklist de início** (ADR 0034).

- **Opções lado a lado**: a proposta pode oferecer duas ou três opções (Básica, Completa…), com o que muda em cada uma
  e qual você recomenda. Cada item fica em todas as opções ou numa só; o documento mostra o que vale para todas e
  cada opção com o seu total. O total da proposta (o que vai para o funil) é o da recomendada.
- **Opções pelos pacotes**: com um clique, cada pacote do serviço no catálogo vira uma opção.
- **Aceite com a opção escolhida**: o valor fechado é o da opção, e a carteira recebe só os itens dela.
- **Para começar**: a proposta aceita ganha o checklist do início — sinal, dados da nota fiscal, ART, data de início
  e, se precisar, o aceite por escrito. A agenda lembra ("Preparar o início") com a mensagem que pede ao cliente só o
  que depende dele, e a tarefa fecha sozinha quando tudo estiver feito.
- **Correção**: as tarefas "Responder contato que chegou" e "Agradecer a indicação" não mostravam o botão "Mensagem"
  na agenda.

## 2.30.1 — 2026-11-06

**Correção: site e e-mail do contador no lugar dos da empresa.**

- O e-mail do cadastro na Receita muitas vezes é o do escritório de contabilidade que abriu a empresa. A pesquisa
  seguia o domínio desse e-mail até o site do contador e usava as páginas, as redes sociais e os "sinais" dele como se
  fossem da empresa. Agora:
  - e-mail de escritório de contabilidade (contab, contador…) não vira site da empresa, salvo se a própria empresa for
    um escritório de contabilidade;
  - quando o domínio do e-mail não lembra o nome da empresa, o site só fica se o texto dele falar dela (CNPJ ou o nome);
    página de serviço contábil nunca conta. Fora isso, vale o site que a busca achar;
  - o Raio-X tira o que já tinha vindo do contador (site, páginas, redes, resultados da busca e o e-mail) e avisa em
    "Atenção". Basta gerar o Raio-X de novo, mesmo sem pesquisar de novo;
  - na validação de contatos, e-mail de escritório de contabilidade fica como "Provável contador", mesmo que apareça
    num site, e as páginas do contador não confirmam mais nenhum contato.

## 2.30.0 — 2026-11-06

**Parceiros e licitações** (ADR 0033, fase 4 do Eng como apoiador de vendas).

- **Parceiros** (menu): quem indica clientes — instaladores, locadoras, contadores, técnicos de segurança, clientes —
  com a comissão combinada. Na oportunidade com origem "Indicação" ou "Parceiro", escolha quem indicou; a tela mostra
  as indicações, as vendas, o valor vendido e a comissão de cada um, e o WhatsApp para lembrar a parceria.
- **Agradecer a indicação**: quando a indicação vira venda, a agenda lembra de agradecer, com a mensagem pronta para o
  parceiro.
- **Licitações** (menu, Alt+8): editais com proposta aberta no PNCP cujo objeto fala dos seus serviços (laudo, NR-13,
  linha de vida, PMOC, SPDA, caldeira, guindaste…). Você escolhe as UFs, as modalidades, as palavras e o prazo; a busca
  roda em segundo plano. "Interesse" cadastra o órgão e cria a oportunidade (origem nova "Licitação"), com o próximo
  passo 3 dias antes de encerrar as propostas.

## 2.29.0 — 2026-11-06

**Qualificação e proposta** (ADR 0032, fase 3 do Eng como apoiador de vendas).

- **Ficha de qualificação na oportunidade**: por que precisa agora (obrigação, fiscalização, acidente, cliente que
  exige, seguradora, licitação), até quando, quem decide e se você já falou com ele, verba, concorrentes e tamanho. A
  nota (0 a 100) mostra o que ainda falta saber antes de fazer a proposta.
- **Roteiro da visita técnica**: o checklist do serviço no catálogo vira o roteiro da visita, com o que foi feito e as
  medidas e quantidades de cada item.
- **Objeções**: registre o que o cliente disse (preço, prazo, já tem fornecedor, sem verba…) e veja como responder.
  Cada objeção fica na história da empresa.
- **Margem mínima** (Configurações → Comercial, padrão 15%): a composição do preço avisa quando a proposta fica abaixo.

## 2.28.0 — 2026-11-06

**Entradas: quem procurou o escritório** (ADR 0031, fase 2 do Eng como apoiador de vendas).

- **Formulário do site entra sozinho.** Em Configurações → E-mail → Formulário do site, informe quem manda o e-mail do
  formulário (ex.: wordpress@seusite.com.br). Cada e-mail vira um contato em **Entradas** (menu, Alt+7) com nome,
  e-mail, telefone, empresa, cidade, mensagem e a campanha do anúncio.
- **Registrar contato** para quem ligou, mandou WhatsApp, Instagram ou foi indicado (o WhatsApp continua sem
  automação).
- **Responder em até 2 horas**: todo contato novo vira tarefa urgente com a mensagem pronta (WhatsApp ou e-mail);
  concluir a tarefa marca o contato como respondido e o Eng mede o tempo.
- **Virar oportunidade** em um clique: acha ou cadastra a empresa, guarda a pessoa como contato principal e cria a
  oportunidade com a origem "cliente procurou", o canal e o anúncio.
- **Números por canal**: quantos chegaram, quantos foram respondidos em até 2 horas, tempo médio, oportunidades,
  vendas, valor vendido e — com o gasto em "Custos de anúncio" — o custo por venda de cada canal.
- Lote: marcar respondidos e descartar (com motivo) vários de uma vez.

## 2.27.0 — 2026-11-06

**Carteira de clientes** (ADR 0030, fase 1 do Eng como apoiador de vendas): o que cada cliente comprou, quando foi
entregue, quando vence e o pós-venda.

- **Venda ganha entra sozinha** na Carteira (menu, Alt+6), item por item da proposta aceita, com a validade e a
  recorrência do catálogo. As vendas ganhas antes desta versão já estão lá, "a entregar".
- **Marque a entrega** (um ou vários de uma vez, com a data): o vencimento sai da validade do serviço (laudo anual = 12
  meses) e pode ser trocado à mão.
- **Renovação**: 60 e 30 dias antes do vencimento a agenda lembra, com a mensagem pronta. "Abrir renovação" cria a
  oportunidade no funil (origem renovação, mesmo serviço e valor); ganha, o item fica renovado. "Não renova" guarda o
  motivo.
- **Pós-entrega**: 7 dias depois da entrega a agenda lembra de pedir a nota (0 a 10) e uma indicação; a avaliação entra
  na história da empresa.
- **Serviços relacionados**: o que o catálogo liga ao serviço comprado e o cliente ainda não tem aparece em "Para
  oferecer", com "Criar oportunidade", e vira tarefa 30 dias depois da entrega.
- **Números**: clientes, a entregar, vencem em 90 dias, vencidos sem tratar, receita recorrente por mês, renovável em
  12 meses, quantos renovaram dos que venceram e a nota média. A ficha da empresa ganhou a aba Carteira.

## 2.26.0 — 2026-11-06

**Trabalho em lote na campanha** (ADR 0029, primeira parte do Eng como apoiador de vendas).

- **Filtros novos** na lista de leads (botão *Filtros*): UF, cidade, CNAE, porte, faixa de nota, contato que o lead tem
  (WhatsApp, e-mail, telefone ou nenhum), com ou sem site, Raio-X (com, sem, alguma fonte falhou), necessidade e
  serviço indicados no Raio-X, se respondeu, resultado do último contato, pesquisados há mais de N dias e os que estão na
  frente da fila. Ordenar por cidade também.
- **Seleção e ações em lote.** Marque os leads (ou nenhum, para valer todos os do filtro) e escolha: pesquisar de novo,
  gerar mensagens, aprovar, validar contatos, passar na frente da fila, registrar contato, descartar (com motivo e
  lista de não contatar) ou exportar. Toda ação pede confirmação com o número de leads e diz no fim quantos foram
  feitos e quantos ficaram de fora, e por quê.
- **Erros agrupados pelo motivo.** Em *Com erro*, os leads que falharam aparecem juntos por motivo ("Tempo esgotado ao
  abrir (site)", "Não consegui falar com a IA local"…). Clique no grupo e "Pesquisar de novo" manda todos de volta para
  a fila, na frente. *Com erro* agora inclui também quem parou ao escrever as mensagens.
- **Exportar em CSV** (abre no Excel): os leads do filtro ou da seleção com contato escolhido, site, nota, validação e
  resumo, na pasta *Exportações* dos arquivos do Eng.

## 2.25.0 — 2026-11-06

**Tabela de obrigações** (ADR 0028): o Raio-X diz o que a atividade da empresa a obriga a ter.

- **Grau de risco da NR-4** de toda empresa com CNAE (as 673 atividades do Anexo I oficial), com a faixa de empregados
  a partir da qual o SESMT precisa de técnico e de engenheiro de segurança.
- **Tabela de obrigações** (Cadastros → Tabela de obrigações): regras "atividade → exigência → necessidade", como
  "posto de combustível → prontuário e análise de riscos (NR-20)" ou "laticínio → caldeira com inspeção (NR-13)". Vem com
  42 regras prontas; você cria, edita e arquiva as suas. Cada regra mostra quais serviços do catálogo atendem, e a tela
  avisa as necessidades que nenhum serviço atende.
- O Raio-X aplica as regras ao CNAE principal e aos secundários e indica os serviços pelo catálogo, como as outras
  evidências.

## 2.24.0 — 2026-11-06

**Mais fontes no Raio-X e qualquer modelo de IA do Hugging Face** (ADR 0027).

- **Licitações ganhas (PNCP).** Quantos itens a empresa ganhou nos últimos 3 anos, em quantas licitações, de quanto,
  para quais órgãos e estados, e o objeto das 5 mais recentes. Necessidade nova: *vende para o governo* (a habilitação
  pede atestado, ART e laudo).
- **Financiamentos do BNDES.** Quantos, de quanto, e o que foi financiado (caminhão, máquina, ampliação de fábrica).
- **Processos no Diário de Justiça.** Quantos processos com publicação nos últimos 2 anos, em que tribunal, se a empresa
  é ré e se o texto fala em acidente de trabalho, insalubridade, periculosidade, trabalho em altura, máquinas ou
  eletricidade. Só responde de dentro do Brasil. O Eng não guarda o texto nem nomes de pessoas.
- **Bases públicas** (Configurações → Bases públicas): dívida ativa da União (PGFN), inspeção federal de alimentos
  (SIF) e licenças ambientais de MG (Semad), importadas uma vez e consultadas na hora em cada Raio-X. Necessidade
  nova: *indústria de alimentos* (NR-36, NR-13).
- **Risco à parte.** Dívida ativa, recuperação judicial e execução fiscal aparecem em vermelho e em "Atenção" e nunca
  indicam serviço.
- **Instagram e Facebook com a conta do escritório** (opcional, Configurações → Campanhas): seguidores, posts, data do
  último post, bio e legendas que falam de obra, equipamento, inauguração… Só leitura, uma empresa por vez.
- **Links novos para você abrir:** tanque próprio de combustível na ANP e licitações das prefeituras no TCE-MG (com
  captcha ou fora do ar para o Eng).
- **IA: 12 modelos na lista** (Llama, Qwen, Gemma, Phi, Mistral) com o aviso de se cabem na sua placa de vídeo, e
  **busca no Hugging Face** para adicionar qualquer modelo GGUF.

## 2.23.0 — 2026-11-05

**Raio-X vira o dossiê da empresa** (ADR 0026): mais fontes, evidências com prova e serviços personalizados.

- **Evidências numeradas.** Cada coisa que o Eng acha sobre a empresa vira uma evidência (E1, E2…) com a fonte, o
  link e a data: Receita, site, busca, **Google Maps** (categorias, nota e número de avaliações, telefone, site,
  horário), **CNES** para empresas de saúde (centro cirúrgico, obstétrico, neonatal, internação) e o que as pessoas
  **pesquisam no Google** junto com o nome.
- **Do que a empresa precisa.** O Raio-X mostra as necessidades (trabalho em altura, vasos de pressão, climatização,
  saúde, inflamáveis, instalações elétricas, incêndio e SPDA…), cada uma com a norma e as evidências que a mostram.
- **Serviços personalizados.** No Catálogo de serviços você marca quais necessidades cada serviço atende; o Raio-X
  indica o serviço quando acha evidência dela. Serviço sem marcação continua indicado pelos nomes de antes.
- **A IA lê evidências, não páginas.** Ela recebe a lista numerada (as fortes primeiro, até 30) e cita os números; o Eng
  descarta necessidade sem evidência, tema fora da lista e citação que não existe. A IA não escolhe serviço.
- **Consultas para você abrir:** certidão de débitos trabalhistas (TST), ações no TRT da 3ª Região, regularidade nos
  Bombeiros de MG, Jusbrasil, Instagram/Facebook, LinkedIn e vagas pelo Google. Elas pedem captcha ou login; o Eng não
  burla. O Raio-X mostra também como terminou cada fonte (ok, nada, falhou, bloqueado).
- O Google Maps é lido pelo navegador (Configurações → Campanhas → usar navegador); sem ele o Google recusa.
- Raio-X antigos continuam abrindo (com os sinais de antes).

## 2.22.0 — 2026-11-05

**O Eng ficou só com o Comercial** (ADR 0025). O Eng instala por cima da versão anterior e os dados ficam.

- **Um programa só.** O atalho "Eng" abre direto o Eng Comercial, com o painel do dia na primeira tela. O lançador, o
  Eng Técnico, o Eng Gestão, o Eng Project, o Eng BI, o Eng Fluxos e o app Eng Campo saíram: o instalador apaga os
  programas e os atalhos deles.
- **Os dados ficam.** Projetos, OS, horas, contas, contratos, obrigações, documentos, equipamentos, fotos do campo e
  fluxos continuam no banco, intactos, mas sem telas. Nada foi apagado.
- **Aceite da proposta:** agora só fecha a venda. "Ganha ✓" registra como o cliente aceitou, quando, quem, o nº do
  pedido, o valor fechado e o comprovante (no cofre); a proposta fica aceita e a oportunidade, ganha. Não cria mais
  projeto nem contrato.
- **Painel:** funil aberto, retornos vencidos, oportunidades sem próximo passo, e-mails de clientes para conferir, o
  Raio-X de oportunidades e as tarefas de hoje.
- **Ficha da empresa:** resumo (vendas fechadas e valor vendido), Raio-X, contatos, oportunidades e propostas.
- **Agenda:** deixa de criar tarefas de ART, nota fiscal, cobrança, renovação de contrato, próximo serviço e pedido de
  indicação. Tarefas desses tipos que já estavam pendentes continuam na agenda até você concluir ou descartar.
- **Vendas:** a previsão de entrada 30/60/90 passa a ser só o funil ponderado (sem contas a receber e contratos).
- **Raio-X de oportunidades:** principais clientes, serviços relacionados e clientes parados passam a contar pelas
  vendas fechadas (oportunidades ganhas).
- **Cadastros:** fica só Setores (tipos de equipamento e categorias de contas saíram com os módulos).
- **Linha de comando:** saíram `eng receber`, `pagar`, `caixa`, `contratos`, `obrigacoes` e `futuro`.
- Para quem mantém o código: os crates e telas dos módulos que saíram foram removidos (estão no Git até a 2.21); a
  tabela de arquivos do cofre passou para a área `plataforma` (migração 0013). Etapa 7 da 3.0 (parte 3): todos os
  crates no padrão de tamanho (arquivo até 800 linhas, função até 80).

## 2.21.0 — 2026-10-31

**Refatoração para a 3.0, etapa 7 (parte 2): Eng Project e Eng BI no padrão** (ADR 0022) e uma regra que faltava.
O Eng instala por cima da versão anterior e os dados ficam.

- **Projeto e contrato só nascem de venda fechada** (ADR 0024). O contrato mensal (PMOC, RT mensal…) começa
  escolhendo a proposta aceita que ainda não virou contrato: cliente, serviço, objeto e valor vêm dela. O projeto nasce
  do aceite da proposta ou do contrato feito dela; o botão "Novo projeto" saiu da tela Projetos. Projetos e contratos
  que já existem não mudam.
- Para quem mantém o código: o Eng Project e o Eng BI foram reorganizados em partes menores (nenhum arquivo acima de
  800 linhas nem função acima de 80). Nada muda no uso: o cálculo do cronograma, o XML do MS Project, as fórmulas do
  BI e as telas foram conferidos contra a versão anterior e saem iguais.

## 2.20.0 — 2026-10-31

**Refatoração para a 3.0, etapa 7 (parte 1): documentação completa** (ADR 0022). O Eng instala por cima da versão
anterior e os dados ficam. Nada muda no uso.

- Para quem mantém o código: todo tipo, campo, função e arquivo do Eng, do Eng Project e do Eng BI tem descrição em
  português, e o compilador passa a recusar item novo sem ela. O guia do desenvolvedor (`docs/DESENVOLVIMENTO.md`)
  ficou completo: regras de documentação, as métricas da catraca, como gerar e entregar uma versão.

## 2.19.0 — 2026-10-31

**Refatoração para a 3.0, etapa 6: telas por módulo, roteador por tabela e kit de formulários** (ADR 0022). O Eng
instala por cima da versão anterior e os dados ficam.

- **Correção — gravação em dobro:** na maioria das janelas de cadastro e edição, o botão de salvar não travava
  enquanto gravava, e dois cliques rápidos podiam gravar o mesmo registro duas vezes (um contato, um título, uma
  tarefa…). Agora todas as janelas de salvar travam o botão ("Salvando…") até o servidor responder.
- Nas janelas que antes não enviavam com Enter, o Enter agora salva, como nas outras (Ctrl+Enter continua valendo).
- A busca (Ctrl+K) passou a listar todas as telas do menu: Agenda, Próximos meses, Raio-X de negócios, Contratos,
  Obrigações, Campanhas, Vendas, E-mail, Fluxos e Cadastros, que faltavam.
- No cadastro de setor, o Enter no campo de busca de CNAE não salva o setor no meio da busca.
- Para quem mantém o código: as telas de cada módulo ficam juntas, as rotas são uma tabela por módulo e os
  formulários usam um kit comum.

## 2.18.0 — 2026-10-31

**Refatoração para a 3.0, etapa 5 (partes 2 e 3): cada módulo com o seu SQL e os seus comandos** (ADR 0022). O
Eng instala por cima da versão anterior e os dados ficam.

- **Correção — IA local:** quando o contexto configurado não cabia na memória do computador (ou da placa de vídeo), o
  motor fechava ao iniciar com "failed to allocate buffer for kv cache". Agora o Eng tenta de novo com metade do
  contexto (até 2048 tokens) e, se ligar com menos, avisa em Configurações → IA. Se nem assim couber, a mensagem
  explica em português o que fazer (fechar programas ou escolher um modelo menor).
- Todo o acesso ao banco de cada módulo ficou num lugar só do código. Com isso, várias gravações passaram a ser
  **auditadas** onde antes não eram (catálogo de serviços, modelos de tarefa, fluxos, conclusão de tarefas pela
  agenda).
- **Nada é apagado, também aqui:** ao trocar a regra de uma obrigação, os vencimentos futuros antigos são
  arquivados em vez de apagados.
- A OS de um contrato cancelado passa pela mesma regra de mudança de estado das outras OS.
- A pesquisa de um lead grava as fontes, o site e os contatos achados de uma vez só (se algo falhar no meio, nada
  fica pela metade).
- Arquivar uma fonte do Raio-X de oportunidades que já estava arquivada agora avisa, em vez de passar calado.
- Os comandos de cada módulo foram para junto do módulo; as telas chamam tudo pelos mesmos nomes.

## 2.17.0 — 2026-10-30

**Refatoração para a 3.0, etapa 5 (primeira parte): um crate por módulo** (ADR 0022). Para o usuário nada muda; o
Eng instala por cima e os dados ficam.

- Cada módulo do Eng virou uma peça própria do código (Base, CRM, Prospecção, Projetos, Financeiro, Contratos e
  prazos, Documentos, Equipamentos, Eng Campo, Eng Fluxos, Prumo e a infraestrutura do servidor). Um módulo só pode
  usar os de baixo: o próprio compilador recusa uma dependência em círculo.
- O cadastro que misturava três módulos (empresas e contatos, ativos do cliente, funil) foi separado.
- A varredura da agenda (as tarefas que o Eng cria sozinho a partir de propostas, OS, títulos, contratos, campanhas e
  equipamentos) virou uma regra por função, agrupadas por área; a maior função do código (675 linhas) acabou.
- **Correção da 2.16.0:** a verificação de módulos em círculo só via pares e deixou passar um círculo de quatro
  (agenda, proposta, CRM, escritório). Ele foi desfeito, e a verificação agora pega círculos de qualquer tamanho.
- A resposta do questionário semanal fecha a tarefa da semana pelo próprio comando (antes era por dentro da
  manutenção).

## 2.16.0 — 2026-10-30

**Refatoração para a 3.0, etapa 4: eventos de domínio e fim dos ciclos entre módulos** (ADR 0022). Para o usuário
nada muda; o Eng instala por cima e os dados ficam.

- Quando algo num módulo precisa mudar outro, o módulo avisa um **evento** e o outro reage na mesma gravação: se a
  reação recusa, nada é gravado. Três casos usam isso: lead convertido em empresa (o Raio-X do lead vai para a
  empresa), título de projeto editado ou cancelado (o projeto confere o valor contratado e passa de concluído para
  faturado ou volta) e projeto faturado (a parcela combinada fica ligada ao título).
- As telas que juntam vários módulos (ficha da empresa, tela do projeto, tela do lead com a validação dos contatos)
  foram para uma camada própria; os módulos só oferecem as suas listas.
- O que era de todos e morava num módulo qualquer ganhou lugar próprio: valores em reais, feriados e calendário,
  base pública da Receita, telefones e e-mails, espaço em disco.
- Os módulos do núcleo deixaram de depender uns dos outros em círculo (eram 16 pares; agora nenhum), e a verificação
  automática não deixa voltar. Ela também reprova evento sem ninguém para reagir.
- Testes novos: edição de título além do contratado é recusada e desfeita; faturar de novo uma parcela já faturada é
  recusado e o título não é criado.

## 2.15.0 — 2026-10-30

**Refatoração para a 3.0, etapa 3: tarefas de fundo** (ADR 0022). O Eng instala por cima e os dados ficam.

- O que roda sozinho enquanto o Eng Servidor está no ar (vigia do banco, fila de campanhas, correio, fluxos, Raio-X
  de oportunidades, revisão da agenda, backup do dia, procura de atualização) virou oito tarefas com o mesmo formato,
  ligadas por um agendador. Cada uma diz só o intervalo e o que faz; esperar, acordar antes da hora, parar ao fechar e
  anotar o último erro ficam num lugar só.
- Configurações → Sistema → diagnóstico agora traz, para cada tarefa, quantas vezes rodou, quando foi a última e o
  último erro.
- Cada tarefa espera o banco terminar de ligar antes de rodar (e para de rodar se ele cair, até o vigia religar).
- Os trabalhos que um botão começa (importar a base da Receita, instalar a IA, gerar Raio-X, validar contatos, mapa de
  mercado, baixar atualização) usam o mesmo começo e fim: um de cada vez, com o andamento na tela.
- **Erro corrigido:** Configurações → Sistema dizia "Banco não responde" mesmo com o banco funcionando (o teste do
  banco lia a resposta com o tipo errado desde a troca para o PostgreSQL). Teste novo cobre.
- O `api.rs` foi de 1.235 para 480 linhas: a execução dos fluxos, o Prumo e o backup foram para os lugares deles.

## 2.14.0 — 2026-10-29

**Refatoração para a 3.0, etapa 2: comandos tipados** (ADR 0022). Para o usuário quase nada muda; o Eng instala por
cima e os dados ficam.

- Cada um dos 314 comandos do Eng virou um tipo com entrada, saída e descrição, registrado pelo módulo dono
  (`crates/core/src/comandos/`). O despacho antigo de 1.300 linhas (`chamar_comando`) acabou; o `api.rs` foi de 3.126
  para 1.235 linhas.
- As telas usam os tipos gerados do Rust: um campo com nome errado, um valor fora da lista ou um comando que não existe
  passam a ser erro de compilação, e não mais um erro na hora de usar.
- Erros corrigidos que os tipos acharam:
  - no contrato do projeto, salvar ou arquivar uma parcela trocava o painel do contratado por uma lista de parcelas e
    a tela quebrava até ser aberta de novo;
  - em Vendas, salvar a meta do mês com o valor em branco mostrava um erro técnico ("falta valor"); agora pede o valor.
- Comandos sem uso removidos: `agenda_tipos`, `obrigacao_opcoes` e o apelido `receita_cnaes` (a CLI usa
  `cnae_buscar`).
- A conferência das Configurações (limites, horários, chave do Google, senha do e-mail) ficou junto de cada parte da
  configuração, com as mesmas regras; nada muda no que é aceito.

## 2.13.1 — 2026-10-29

**Legado do MySQL removido** (ADR 0023). Para o usuário nada muda.

- Saiu o importador da versão 1.6 (MySQL): nenhuma instalação em uso veio dela. Foram 740 linhas do núcleo, o MySQL
  embutido, as migrações antigas, o driver MySQL (o Eng compila mais rápido e fica menor), ferramentas de conversão, o
  comando `eng db importar-mysql` e o aviso de "dados da versão anterior" em Configurações.
- O instalador apaga a pasta `mysql` que uma 1.6 tenha deixado na pasta do Eng; seus dados não são tocados.

## 2.13.0 — 2026-10-29

**Refatoração para a 3.0, etapa 1: a base comum `eng-plataforma`** (ADR 0022). Nenhuma mudança de função para o
usuário; o Eng instala por cima e os dados ficam.

- Nova crate `eng-plataforma` com o que todos os módulos usam, escrito uma vez e documentado por inteiro (o compilador
  recusa função pública sem descrição): erro padrão, auditoria, códigos legíveis, máquina de estados (`trait Estado`),
  textos, datas e validação de campos.
- Utilitários repetidos removidos do núcleo: três versões diferentes de "tirar acento" viraram uma, igual à do banco
  (teste novo confere as duas); quatro escapes de HTML e três formatos de data viraram um.
- Proposta, projeto, OS, aditivo, título, oportunidade e lead de campanha usam a mesma máquina de estados.
- `tools/metricas.py`: a CI mede o tamanho dos arquivos e das funções, as funções sem descrição, o SQL fora de
  repositório e os ciclos entre módulos, e **reprova qualquer piora** em relação à base gravada.
- Teste de contratos corrigido: falhava do dia 26 ao fim do mês (procurava a fatura do mês corrente quando a primeira
  já era a do mês seguinte). O programa estava certo; o erro era do teste.
- Documentação: ADR 0022 (arquitetura da 3.0 e plano em sete etapas) e o guia do desenvolvedor
  (`docs/DESENVOLVIMENTO.md`).

## 2.12.0 — 2026-10-22

**Raio-X de oportunidades** (ADR 0021): o Eng lê notícias e cruza com o seu catálogo de serviços, seus clientes e leads
(e o Raio-X de cada um) para sugerir onde há trabalho.

- **No Painel**, o cartão "Raio-X de oportunidades" com as melhores sugestões novas: de onde veio (notícia ou dados do
  Eng), para quem, o serviço que se encaixa, a aderência e o primeiro passo. Um clique cria a **oportunidade** no funil
  ou uma **tarefa**; descartar pede o motivo e o Eng aprende o que não interessa.
- **Notícias**: buscas automáticas no Google Notícias com seus principais clientes e as palavras dos seus serviços na sua
  cidade e no seu estado, mais os feeds RSS e as buscas que você cadastrar (Comercial → Raio-X de oportunidades →
  Fontes e palavras).
- **IA local** (se instalada) lê as notícias mais promissoras com o catálogo e o Raio-X dos clientes e leads citados;
  sem IA, as regras fazem o cruzamento.
- **Também dos dados do Eng**: serviço relacionado ao que o cliente já contratou, lead quente sem contato, cliente parado
  há mais de um ano.
- Roda sozinho a cada 6 horas pelo Eng Servidor; "Atualizar" roda na hora.

## 2.11.0 — 2026-10-22

**Eng Fluxos (automações no estilo do Power Automate) e "proposta ganha → projeto"** (ADR 0020).

- **Proposta ganha → projeto**: "Ganha ✓" na proposta, na oportunidade ou ao soltar o card em "Ganha" no funil abre um
  assistente em etapas:
  1. **Aceite**: canal, data, quem, nº do pedido, valor fechado e comprovante.
  2. **Projeto**: título, início e entrega (o prazo da proposta já vira a data de entrega) e os serviços.
  3. **Fases e horas**.
  4. **Faturamento**: as parcelas da proposta já no valor fechado, editáveis, e precisam fechar a conta.
  5. **Primeiros passos**: a primeira OS agendada e o cronograma do Eng Project.
  6. **Conferir**.

  No fim, "Abrir no Eng Técnico". Ou cria tudo, ou não cria nada. Oportunidade sem proposta enviada: o assistente
  oferece enviar o rascunho, criar a proposta ou marcar ganha sem projeto.
- **Eng Fluxos**, novo programa da suíte: **Quando…** algo acontece no Eng (proposta aceita, OS concluída, conta
  paga, empresa cadastrada, oportunidade mudou de estágio… ou qualquer registro, no modo avançado), num horário (todo
  dia, toda semana, todo mês) ou quando você mandar; **para cada** item de uma lista do Eng (contas vencidas, propostas
  sem resposta, OS de amanhã, obrigações, contratos e inspeções que vencem…); **Se…** as condições que você quiser;
  **Então…** criar tarefa, registrar no histórico, mandar e-mail, criar oportunidade ou qualquer comando do Eng. Textos
  com `{{empresa}}`, `{{valor|moeda}}`, `{{vencimento|data}}`…
- **Testar** mostra o que o fluxo faria sem gravar nada. Histórico de cada execução com os passos. Modelos prontos para
  começar. Fluxo novo nasce desligado. O que um fluxo grava não dispara outros fluxos.
- Quem roda os fluxos é o Eng Servidor (liga com o Windows), a cada 20 segundos.

## 2.10.1 — 2026-10-22

- **Prumo na barra superior**: nos programas (Comercial, Técnico, Gestão) o botão do Prumo fica ao lado da busca, e a
  conversa abre logo abaixo dele, sem cobrir botões da tela. O botão flutuante no canto continua só no painel. Ctrl+J
  abre e fecha em qualquer tela, como antes.

## 2.10.0 — 2026-10-22

**Eng BI: você monta os seus indicadores, no estilo do Power BI, usando os dados do Eng** (ADR 0019).

- **Eng BI** é o novo programa da suíte (no lançador e no menu Iniciar): relatórios com cartões, colunas, barras,
  linhas, pizza, tabela e segmentação; clicar num gráfico filtra os outros; medidas em DAX; colunas calculadas;
  exibição de dados e diagrama do modelo; importar CSV; várias páginas; salvar e abrir relatórios `.rbix`.
- **Os dados do Eng como fonte**: em **Dados do Eng**, marque o que quer usar — empresas, oportunidades, propostas,
  projetos, contas a receber e a pagar, horas e OS. As tabelas chegam já ligadas entre si e a um calendário (dá para
  filtrar por ano, mês, cliente, setor…). Se quiser, venham também medidas prontas (pipeline, valor fechado, taxa de
  conversão, receitas, resultado, contratado, aditivos, margem, valor da hora).
- **O relatório é seu**: começa em branco, fica guardado e abre do jeito que você deixou. **Atualizar** traz os
  números de agora sem mexer no que você montou. **Páginas de exemplo** (Comercial, Financeiro, Projetos) é opcional,
  para quem quer um ponto de partida.
- Botão **Eng BI** nas telas Vendas, Financeiro e Projetos.
- Código-fonte: as partes da 2.9 passaram pelo formatador (sem mudança de comportamento).

## 2.9.0 — 2026-10-19

**Proposta técnica e comercial do jeito que o engenheiro trabalha, contrato com aditivos, e o Eng Project na suíte**
(ADR 0017 e 0018).

- **Proposta totalmente editável.** Registra de onde veio a demanda (WhatsApp, visita, reunião, ligação, e-mail,
  indicação), quando e o que o cliente pediu. O texto é feito de **seções** que você adiciona, renomeia, reordena e
  tira (objeto, escopo, fora do escopo, premissas, entregáveis, prazo, responsabilidades…). **Modelos de proposta**:
  "Salvar como modelo" e "Aplicar modelo".
- **Cobrança do jeito que foi combinada**: parcelas por marco, data, mensal… em % ou em R$; desconto; opção de
  **valor global** (sem o preço de cada item no documento).
- **Composição do preço** (só para você): horas por etapa × custo da hora, despesas, impostos e margem → preço
  sugerido e margem real do preço pedido.
- **Negociação registrada**: cada revisão pede o motivo (desconto, escopo, prazo, pagamento, correção) e uma nota.
- **Aceite registrado**: como o cliente aceitou (WhatsApp, e-mail, de boca, assinatura, pedido de compra, contrato),
  quando, quem, nº do pedido, **valor fechado** e o comprovante. O projeto nasce com o valor fechado e as parcelas.
- **Projeto → Contrato e aditivos**: valor fechado, aditivos e contratado de hoje; **"Faturar" em cada parcela
  combinada**; **aditivos** de acréscimo, supressão, prazo e reajuste, com **termo aditivo** para imprimir; o
  contratado só muda quando o aditivo é aprovado.
- **Eng Project** (novo programa da suíte, no estilo do MS Project): tarefas, dependências, recursos, custos, linha de
  base, Gantt, rede e relatórios. No projeto, **"Abrir cronograma"** cria o cronograma a partir das fases, das OS e da
  entrega prevista (arquivo `<código>.engp` na pasta do projeto) e abre no Eng Project; a aba **Cronograma** mostra o
  resumo (término, avanço, caminho crítico, atrasadas, diferença para a linha de base).

## 2.8.0 — 2026-10-18

**Prumo, o assistente dentro do Eng** (ADR 0016).

- Botão **Prumo** no canto de todos os programas (ou **Ctrl+J**). Conversa em português, roda na IA deste
  computador (Configurações → IA local), sem nuvem.
- **Tira dúvidas** sobre o Eng com base no manual.
- **Opera o Eng**: busca qualquer registro; lista empresas, setores, serviços, campanhas, oportunidades, projetos,
  OS e contas; mostra a agenda de hoje; **cadastra, edita e arquiva empresas**; cadastra contatos; **cadastra, edita
  e arquiva setores (ramos de atuação)**; **cria, pausa, retoma e arquiva campanhas**; cria oportunidades e tarefas;
  abre a tela certa.
- Antes de gravar ou arquivar, mostra um **cartão com o que vai fazer** e espera você confirmar. "Apagar" é
  arquivar (dá para desfazer).
- Sem a IA instalada, explica como instalar e mostra o trecho do manual que combina com a pergunta.

## 2.7.1 — 2026-10-17

- **Eng Campo: o app fechava logo depois de ler o QR code.** A conversa com o Eng no pareamento rodava na linha
  da tela, e o Android derruba o app quando isso acontece. Agora vai por fora; e qualquer erro inesperado na
  sincronização vira aviso na tela, em vez de fechar o app.
- **Excluir OS** (botão na tela da OS): a OS sai das listas, do celular e da agenda e fica guardada no histórico.
  OS concluída não pode ser excluída (é histórico do projeto e conta como inspeção feita): reabra e cancele antes.

## 2.7.0 — 2026-10-17

**Eng Campo: o aplicativo Android das vistorias** (ADR 0015).

- **App Android** (vai junto no instalador; o celular baixa pela rede do escritório): lista das OS abertas e
  agendadas (atrasadas, hoje, próximos dias), dados do cliente com toque para ligar e para abrir o mapa, botão
  "Cheguei ao cliente", checklist, **fotos** (de um item do checklist ou soltas, com legenda), **anotações** e
  **assinatura do cliente** na tela, e "Concluir OS". Funciona **sem internet**: tudo fica guardado no celular e vai
  para o Eng quando ele volta ao Wi-Fi do escritório. O que o Eng recusar (ex.: concluir com checklist incompleto)
  aparece no app.
- **Pareamento pelo QR code** em Configurações → Eng Campo: o mesmo QR abre a página de download na câmera do celular
  e pareia dentro do app. Código de uso único, vale 10 minutos; cada celular tem a sua chave e pode ser desligado.
- **Na OS**, quadro "Do campo" com as fotos (F1, F2…), anotações e a assinatura; foto pode ser retirada.
- **Relatório de vistoria** para imprimir ou salvar em PDF: cliente, local, equipamento, ART, itens verificados com
  as fotos de cada um, observações de campo, registro fotográfico e as assinaturas.
- O Eng Servidor só abre a porta da rede (47322) depois do primeiro pareamento; nela só existem as rotas do celular.
  Na primeira vez o Windows pode perguntar pelo firewall: permita em redes privadas.
- Correção: OS sem equipamento mostrava " · " no campo Equipamento.

## 2.6.0 — 2026-10-17

**Horas por projeto e fase: saber se o projeto deu lucro** (ADR 0015).

- **Lançar horas** no projeto (aba *Horas e resultado*): data, tempo ("1:30", "2h", "45min", "1,5"), fase e o que foi
  feito. Lançamentos errados são retirados.
- **Cronômetro**: "Iniciar cronômetro" na faixa do projeto; o tempo correndo aparece na barra de cima de todos os
  programas, com o botão Parar. Fica gravado mesmo se o Eng for fechado. Um por vez.
- **Custo da sua hora** em Configurações → Escritório.
- **Resultado do projeto**: horas gastas, custo das horas, despesas lançadas no projeto, **margem** (em R$ e % do
  contratado) e **quanto sua hora rendeu** nesse projeto.
- **Previsto × gasto** por fase e no projeto todo; passa de 100% em vermelho.
- **Painel**: cartão "Horas da semana", dia a dia.
- Correção: o questionário semanal respondido no fim de semana agora fecha a tarefa (ela tinha sido empurrada para a
  segunda-feira seguinte).

## 2.5.1 — 2026-10-17

- **Ícones novos também nos atalhos**: na atualização para a 2.5.0 o Windows continuava mostrando os ícones antigos
  na área de trabalho e no menu Iniciar (cache de ícones). Agora o instalador refaz os atalhos apontando o ícone e
  renova o cache de ícones do Windows no fim.

## 2.5.0 — 2026-10-17

**Visual novo, no estilo dos programas de CAD** ("mesa de desenho"), aprovado pelo Denys.

- **Ícones novos, feitos do zero**: Eng = cubo isométrico com uma face de cada programa; Comercial = mira de captura
  do CAD; Técnico = corte de perfil I hachurado com cota; Gestão = cronograma com a linha de hoje; Servidor = cubo em
  arame. Placa de grafite com a margem da prancha; versão simplificada em 16–32 px (barra de tarefas).
- **Tema grafite** como padrão (o claro "papel" continua no botão de tema), fontes IBM Plex Sans e Plex Mono
  embutidas (funcionam sem internet), códigos e valores em fonte mono, cantos retos, linhas finas, sem sombras.
- **Casca dos programas**: barra de cima com o programa, a tela atual e a busca; **navegador** à esquerda;
  **barra de estado** embaixo (servidor, banco, atalhos, versão).
- **Faixa de ferramentas** no projeto (Projeto · Campo · Faturamento) e na lista de documentos (Pasta · Documento ·
  Remessa), com botões grandes e rótulo de grupo.
- **Tela de abertura** nova enquanto o servidor liga o banco (cubo desenhado em isométrico), e a janela já abre em
  grafite, sem clarão branco.
- **Lançador** com os três programas em destaque e o painel embaixo.
- **Instalador** com as imagens novas (lateral das boas-vindas e cabeçalho) e o ícone do cubo.

## 2.4.0 — 2026-10-16

**O projeto como pasta de trabalho** (ADR 0014): todo documento pertence a um projeto, e o projeto já nasce com os
modelos do serviço.

### Modelos por serviço
- Documentos → **Modelos por serviço**: para cada serviço do catálogo, os modelos (o DWG do plano de rigging, a planilha
  de patolamento, a ART…), com categoria e fase. Modelo sem arquivo entra na lista para ser feito (ex.: a ART).
- Categorias ganham **sigla** (DE, MC, ART…), que vai no código do documento. Novas categorias: Desenho, Memorial
  descritivo, Lista de materiais, Especificação técnica.

### Pasta e lista de documentos do projeto
- Projeto novo (aceite da proposta, contrato, OS com serviço ou **Novo projeto** à mão, escolhendo os serviços) já
  vem com a **lista de documentos**: um item por modelo, com código `PJ-2026-0003-DE-001`.
- O Eng cria a **pasta do projeto** em `Documentos\Eng\Projetos\<código> - <título>` e copia os modelos com o código no
  nome (`PJ-2026-0003-DE-001 - Plano de rigging.dwg`). Nunca apaga nem sobrescreve nada lá.
- **Abrir pasta do projeto**, **Abrir arquivo de trabalho** (no AutoCAD, Excel…), **Trazer modelos** (para projetos
  antigos ou modelos novos) e **Novo item**.
- **Emitir revisão**: o Eng guarda como R00, R01… os arquivos da pasta que começam com o código do documento (DWG e
  PDF juntos; travas do AutoCAD e temporários do Office ficam de fora), com a **finalidade** (para comentário, para
  aprovação, para construção, as built, informativo).
- **Situação** de cada documento: em elaboração, emitido, aprovado, aprovado com comentários, reprovado, cancelado.

### GRD e fases
- **Guia de remessa (GRD)**: escolha os documentos emitidos, o destinatário e o meio; imprima ou salve em PDF; registre
  a resposta do cliente a cada documento (vira a situação dele).
- **Fases** do projeto (estudo preliminar, anteprojeto, básico, executivo, as built), com documentos aprovados por
  fase, previsão e valor da parcela: **concluir a fase fatura a parcela** (uma vez só). As fases dos modelos entram
  sozinhas.

### Regras
- Todo documento novo pertence a um projeto. Os antigos ganharam o projeto pelo vínculo (projeto ou OS); os que não
  tinham aparecem como "sem projeto" (filtro em Documentos) até você escolher.
- A ART da lista ainda sem número continua como pendência do projeto.

## 2.3.0 — 2026-10-16

**Equipamentos no Eng Técnico** (ADR 0013, etapa 3) e **fim do Eng Legacy**.

### Equipamentos
- Menu **Equipamentos** no Eng Técnico: os equipamentos de todos os clientes (munck, guindaste, ponte rolante, vaso de
  pressão, ar-condicionado…) com a **próxima inspeção** e a situação: em dia, vence em breve (60 dias), vencida ou
  sem inspeção. Busca por descrição, placa, série, fabricante ou cliente; filtro por tipo e situação.
- **Tela do equipamento**: quando vence cada inspeção, as OS, os documentos (laudos, ARTs, fotos) e os contratos que o
  cobrem.
- O vencimento vem do **catálogo**: serviço com validade (ex.: Laudo de munck, 12 meses) + a última OS concluída
  daquele serviço no equipamento.
- **Inspeção feita antes do Eng ou por outra empresa**: registre a data no equipamento e ela passa a contar.
- **Pôr no funil**: um clique cria a oportunidade de renovação no Eng Comercial (com o preço do catálogo). Se o
  cliente já tem oportunidade aberta daquele serviço, abre a que existe — não duplica.
- **Painel**: quadro "Inspeções de equipamentos vencendo". **Agenda**: tarefa de renovação também para as inspeções
  registradas à mão (some sozinha quando a oportunidade entra no funil). **Próximos meses**: os vencimentos aparecem.
- Documento pode ser ligado a equipamento; a busca (Ctrl+K) abre o equipamento; na ficha da empresa, o nome do
  equipamento leva à tela dele.

### Eng Legacy removido
- O Eng Legacy deixou de existir: a atualização apaga o `EngLegacy.exe` e o atalho. Tudo o que ele fazia está nos
  três programas (Comercial, Técnico, Gestão) e no painel do lançador. Dados, pasta e instalação continuam os mesmos.

## 2.2.0 — 2026-10-15

**Documentos no Eng Técnico** (ADR 0013, etapa 2).

### Documentos
- Menu **Documentos** no Eng Técnico: todos os documentos, com busca (título, número, código), filtro por categoria,
  "só vencidos" e arquivados.
- **Categorias abertas**: você cria (já vêm ART, Memorial de cálculo, Laudo, Relatório fotográfico, Referência
  técnica). Cada uma pode **pedir número** (ex.: nº da ART), **pedir validade** e ser **exigida em projeto**.
  Categoria nunca usada pode ser apagada; usada, só arquivada (os documentos dela ficam).
- **Documento**: categoria, título, número, data, validade, observação e os arquivos (PDF, imagem, planilha,
  desenho…; programas como .exe não são aceitos). Escolha os arquivos ou arraste para a janela.
- **Revisões** R00, R01…: cada revisão com os seus arquivos; as anteriores ficam como histórico. Arquivo anexado por
  engano pode ser retirado (fica riscado no histórico).
- Clique no arquivo para abrir no programa do Windows (abre com o nome original).
- Ligado a **empresa, projeto ou OS**. Aba/quadro **Documentos** no projeto, na OS e na ficha da empresa (a empresa
  mostra também os documentos dos projetos e OS dela).
- **"Este projeto ainda não tem ART"**: aviso no projeto (com botão para anexar) e a aba "Projetos com documento
  faltando", para toda categoria marcada como exigida em projeto.
- Documentos aparecem na busca (Ctrl+K), inclusive pelo número.

### Arquivos e backup
- Os arquivos ficam numa pasta própria do Eng (`%LOCALAPPDATA%\Eng\arquivos`), uma cópia por conteúdo: o mesmo PDF
  anexado duas vezes ocupa espaço uma vez só. Os originais continuam onde estavam.
- O **backup** agora copia também os arquivos dos documentos (só os novos a cada vez) para `backups\arquivos`.

## 2.1.0 — 2026-10-15

Os seis programas da 2.0 viraram **três**, divididos pelo jeito de trabalhar (ADR 0013). Continua sendo uma
atualização: mesmos dados, mesma pasta.

### Programas
- **Eng Comercial**: empresas, contatos, agenda, cadastros, funil, oportunidades, propostas, catálogo, vendas,
  campanhas, leads e e-mail.
- **Eng Técnico**: projetos e ordens de serviço (documentos e equipamentos chegam nas próximas versões).
- **Eng Gestão**: financeiro, contratos, próximos meses e obrigações do escritório.
- O **painel do dia** agora é a tela do lançador (**Eng**), com os programas em cima. Clicar numa tarefa, OS ou
  oportunidade do painel abre o programa certo já nela. Todo programa tem "Painel" no menu, que traz o lançador.
- O **Eng Legacy** continua, com tudo numa janela só.
- O instalador apaga os programas antigos (Eng Base, CRM, Projetos, Financeiro, Prazos, Painel) e os atalhos deles.

### Correções
- Acentos no registro do instalador ("versÃ£o" → "versão").

## 2.0.0 — 2026-10-15

O Eng vira uma **suíte**: vários programas sobre um banco só. Continua sendo uma **atualização** da instalação que
já existe (mesma pasta, mesmos dados, mesma configuração).

### Programas
- **Eng Base** (empresas, contatos, equipamentos, agenda, cadastros), **Eng CRM** (funil, oportunidades, propostas,
  vendas e prospecção: campanhas, leads, e-mail), **Eng Projetos** (projetos e OS), **Eng Financeiro** (títulos,
  contratos, futuro), **Eng Prazos** (obrigações) e **Eng Painel** — cada um com ícone, atalho e janela próprios.
- **Eng Legacy** continua com todas as telas, como reserva.
- Tela de outro programa abre o programa dono dela (ex.: a empresa de uma proposta abre no Eng Base).
- O lançador (**Eng**) mostra os 7 programas e a situação do banco.

### Eng Servidor
- `EngServidor.exe` roda em segundo plano (liga com o Windows; se não estiver no ar, qualquer programa o liga).
  Tem o banco e as tarefas de fundo (backup, agenda automática, fila de campanhas, e-mail): abrir vários programas não
  duplica nada, fechar uma janela não desliga o banco.
- API só no próprio computador (127.0.0.1) e com senha (token em `%APPDATA%\eng\servidor.toml`).
- `EngServidor --parar` desliga tudo (o instalador usa isso antes de atualizar).

### Banco de dados
- Cada módulo tem a sua área no banco (`base`, `crm`, `projetos`, `financeiro`, `prazos`, `plataforma`); as tabelas
  existentes são movidas sozinhas na atualização (migração 0003), sem perder nada.

### Correções
- **"Execução do servidor PostgreSQL por um usuário com permissões administrativas não é permitida"**: o Eng agora liga
  o banco sem os poderes de administrador (token restrito, como o `pg_ctl` faz), então funciona também com o UAC
  desligado, na conta Administrador ou com "Executar como administrador". Relatado pelo Denys na 1.7.
- **Motor de IA não instalava** ("A release v0.7.0 do llama.cpp não tem pacote para este sistema"): o llama.cpp passou
  a publicar versões `v0.x` sem os pacotes de Windows, e a "mais recente" do GitHub é uma delas. O Eng agora procura a
  release mais nova que tenha o pacote do Windows (hoje as builds `bNNNNN`). Relatado pelo Denys na instalação da 2.0.
- **Banco morria na partida no Windows (código -1073741502 / 0xC0000142)** depois da correção acima: faltava pôr o
  usuário na DACL padrão do token restrito (o `AddUserToTokenDacl` do PostgreSQL). Corrigido; e, se o banco ainda
  morrer na partida, o Eng liga pelo `pg_ctl`. O log do banco marca cada partida e o diagnóstico só lê a última
  (as linhas "permissões administrativas" eram antigas, da 1.7). Relatado pelo Denys.
- **Motor de IA não instalava** ("A release v0.7.0 do llama.cpp não tem pacote para este sistema"): o llama.cpp passou
  a publicar versões `v0.x` sem os pacotes de Windows, e a "mais recente" do GitHub é uma delas. O Eng agora procura a
  release mais nova que tenha o pacote do Windows (hoje as builds `bNNNNN`). Relatado pelo Denys.
- Abrir o banco pela segunda vez não tenta mais refazer o esquema (achado no teste de ponta a ponta antes de sair).
- Parar o Eng no meio da inicialização (ex.: atualização logo depois de ligar o computador) não deixa mais o banco
  ligado sem dono: o Eng Servidor cancela o que falta e desliga o PostgreSQL e o MySQL antigo.

## 1.7.0 — 2026-10-14

Troca do banco de dados: **MySQL → PostgreSQL**. É a base da suíte Eng (vários programas sobre um banco só). Para
quem usa, nada muda nas telas; a atualização traz os dados sozinha.

### Suíte: lançador e Eng Legacy
- O atalho **Eng** agora abre o **lançador da suíte**. Por enquanto ele tem um aplicativo: o **Eng Legacy**, que é o
  Eng de sempre (CRM + ERP). Os próximos programas da suíte entram como novos ícones no lançador.
- O instalador continua sendo uma **atualização**: mesma pasta, mesmos dados, mesma configuração e mesmos atalhos.

### Instalador
- Baixa na instalação as **versões mais novas** do PostgreSQL, do motor de IA (llama.cpp: CPU, Vulkan e, com placa
  NVIDIA, CUDA), do Visual C++ Redistributable e do WebView2. Precisa de internet. Sem internet, o Eng baixa o banco
  ao abrir e o motor de IA em Configurações → IA local.
- **Não instala mais o modelo de IA**: ele é escolhido em Configurações → IA local (1B, 3B ou 8B).
- Linha de comando: `eng componentes instalar` e `eng componentes status`.

### Banco de dados
- O Eng passa a usar um **PostgreSQL embutido** (pasta `pgsql`, baixado pelo instalador; porta 5433, só em
  127.0.0.1, senha gerada).
  Dados em `%LOCALAPPDATA%\Eng\pg-dados`.
- Licença do banco embutido: PostgreSQL (permissiva). Resolve a pendência de licença GPL do MySQL (ADR 0004).
- Esquema consolidado em `migrations/0001_esquema.sql` + `0002_dados_iniciais.sql` (equivale às migrações
  MySQL 0001–0011, guardadas em `migrations-mysql/`).
- Buscas continuam sem diferenciar maiúsculas e acentos ("joao" acha "João"), agora pela função `eng_norm`.
- Ordenação em português (ICU pt-BR) quando o servidor tem ICU.
- Backup com `pg_dump` (SQL puro, mesmo rodízio de 14 diários + 1 mensal; a base da Receita entra só com a estrutura).

### Atualização da 1.6
- Na primeira abertura, a configuração antiga vira `legado_mysql` e o Eng **copia todos os dados do MySQL** para o
  PostgreSQL: liga o MySQL antigo só para leitura, copia numa transação e confere a contagem de cada tabela.
  O banco antigo não é alterado nem apagado. A base da Receita não é copiada (baixe de novo).
- Se falhar, o Eng abre mesmo assim e mostra o erro em Configurações → Banco de dados ("Tentar de novo").
- Linha de comando: `eng db importar-mysql` (usa o MySQL antigo da configuração) ou com `--host --porta --usuario
  --senha --banco` para outro servidor.

### Correções encontradas na troca
- Lista de obrigações ordenada pelo próximo vencimento (a consulta dependia de um comportamento do MySQL).

## 1.6.0 — 2026-10-14

O Eng passa a cuidar do resto do escritório (contratos, obrigações, o que vem pela frente) e, na parte comercial,
entrega o **Raio-X do cliente** para o vendedor. Contato automático fica para depois. Todos os dados passam a ser
conferidos contra os cadastros: nada de texto solto onde existe uma lista.

### Comercial: Raio-X do cliente
- Relatório de cada lead e de cada empresa do CRM, montado com:
  - os dados da Receita: porte, idade, capital, atividades, filiais e sócios;
  - o que aparece na internet;
  - os contatos validados;
  - os sinais de necessidade (trabalho em altura, içamento, vasos de pressão, climatização, máquinas, obras, frota,
    crescimento, certificações), com o trecho e a página onde apareceram.
- O relatório traz:
  - serviços indicados, sempre do catálogo: o da campanha, os das hipóteses do setor e os ligados aos sinais;
  - pontos de atenção (contador, empresa fechada, sem site, empresa nova);
  - perguntas para a primeira conversa;
  - como abordar.
- **Sem IA ele funciona** (dados e regras). Com IA, ganha resumo em texto, observações, aderência e perguntas sob
  medida; tudo o que a IA devolve é conferido (temas do vocabulário fixo, serviços do catálogo).
- Na fila das campanhas, a análise da IA passou a ser a do Raio-X (uma chamada só por lead).
  Novas campanhas não escrevem mensagens de contato por padrão (opcional).
- Ficha da empresa: aba **Raio-X**. "Gerar" pesquisa a empresa na internet em segundo plano.
- Ao converter o lead, o Raio-X vai junto para a empresa.
- "Copiar" leva o Raio-X em texto.

### Operação do escritório
- **Contratos** (PMOC, RT mensal, manutenção):
  - Cada contrato tem cliente, serviço recorrente do catálogo, objeto, valor mensal, vencimento, vigência, visitas,
    reajuste anual e equipamentos cobertos.
  - O Eng gera um mês antes a **fatura** (conta a receber) e a **OS da visita**, com o checklist do serviço.
  - A agenda lembra da renovação, do contrato vencido e do reajuste no aniversário do contrato.
  - Ações: reajustar (atualiza as faturas em aberto), renovar, suspender e encerrar (cancela o que viria depois).
  - Renovação automática opcional.
  - Também dá para criar o contrato a partir da proposta aceita ou da ficha da empresa.
- **Obrigações do escritório**: DAS, DEFIS, anuidade do CREA, contador, certificado digital, seguro, alvará e contas
  fixas.
  - Vencimento mensal, trimestral, semestral, anual ou único, com aviso X dias antes na agenda.
  - Se for paga, o Eng lança a conta a pagar; dar baixa cumpre a obrigação e fecha o lembrete.
  - Sugestões prontas para cadastrar com um clique.
- **Próximos meses**:
  - Contas, faturas e visitas que os contratos vão gerar, obrigações (inclusive as ainda não lançadas), OS, laudos
    que vencem e propostas que expiram.
  - Caixa previsto mês a mês (confirmado × previsto, saldo e acumulado) e os atrasados.

### Cadastros e validação de dados
- **Setores** (Setores e listas):
  - Cada setor é um nome + CNAEs da **tabela oficial do IBGE (CNAE 2.3)**, que vem com o Eng, + palavras no nome.
  - Campanhas e segmentos usam setores cadastrados. Os antigos viraram setores sozinhos.
  - O CNAE é validado (código inexistente é recusado; a classe mostra as subclasses).
- **Municípios oficiais do IBGE**: a cidade da empresa e do escritório é conferida.
- Listas cadastráveis, sem duplicados: tipos de equipamento e categorias de contas. "Plano de Rigging" e
  "plano de rigging" são o mesmo nome.
- **Fornecedores** são empresas marcadas como fornecedor (contas a pagar apontam para elas).
- Serviço do catálogo obrigatório em proposta, oportunidade, campanha, OS e contrato.
- Telefones e e-mails conferidos no cadastro.
- **CNPJ alfanumérico** (emitido desde julho de 2026) aceito em todo o Eng, inclusive na importação da Receita.

### Robustez
- **Instalador em modo atualização**:
  - detecta o Eng instalado e atualiza numa tela só, mantendo dados, IA e atalhos;
  - fecha o Eng aberto e desliga o banco antes de trocar os arquivos;
  - mesma versão = reinstalar; versão mais antiga pede confirmação;
  - a atualização de dentro do Eng mostra só o progresso e reabre o programa.
- **Vigia do banco**: se o MySQL cair, o Eng religa e reconecta sozinho e mostra o motivo
  (ex.: disco cheio) em vez do erro técnico.
- **Espaço em disco**: aviso abaixo de 5 GB livres; abaixo de 1,5 GB, importação e downloads pesados param antes de
  encher o disco.
- **Um Eng só**: abrir de novo traz para a frente a janela que já está aberta (dois disputavam o mesmo banco).
- **Download da base da Receita**:
  - progresso correto, sem passar de 100%, com velocidade e tempo restante;
  - 3 arquivos ao mesmo tempo;
  - muito mais tentativas, respeitando o "tente mais tarde" do servidor;
  - arquivo já baixado é aproveitado e zip corrompido é baixado de novo;
  - downloads guardados se a importação falhar;
  - espaço calculado direito e meses antigos apagados;
  - só aceita mês completo;
  - sócios que saíram são removidos ao reimportar.
- Catálogo de serviços explica o "quem compra este, costuma precisar também de".
- CLI: `eng contratos [--gerar]`, `eng obrigacoes`, `eng futuro --dias 90`, `eng raiox <lead> [--gerar]`.
- Migrations 0010 (cadastros, CNAE e municípios oficiais) e 0011 (contratos, obrigações, Raio-X).

## 1.5.0 — 2026-10-14

Validação dos contatos: antes de abordar, o Eng confere se o telefone e o e-mail da Receita ainda são da empresa.

- **Fontes que confirmam um contato** (nenhuma depende da IA):
  - O site da empresa e outros sites achados na busca. Sites de consulta de CNPJ não contam, porque só copiam a Receita.
  - O **Google Maps** (opcional): chave da sua conta Google; limite de consultas por mês, 900 por padrão, dentro da cota grátis do Google.
  - A **base da Receita**: o mesmo telefone ou e-mail em 5 ou mais empresas indica **provável contador**.
  - O **DNS do domínio do e-mail**: o domínio existe e recebe e-mail.
  - E-mail no mesmo domínio do site conta como da empresa.
- **Situação de cada contato**: confirmado, achado fora da Receita, só na Receita, provável contador, inválido (DDD que
  não existe, número fora do padrão, domínio sem e-mail).
- **Situação do lead**: contato confirmado, contato novo achado, sem confirmação, sem contato bom ou **empresa fechada**
  (o Maps diz que fechou).
- **O Eng escolhe o melhor telefone, WhatsApp e e-mail** para a abordagem.
  - Os botões do lead, as mensagens das tarefas e o envio pelo Gmail usam a escolha.
  - E-mail de contador ou inválido não sai.
  - O envio em lote valida antes os aprovados ainda não validados e conta quem ficou de fora.
- **Você manda**:
  - "Está certo" / "Está errado" em cada contato vale mais que qualquer fonte e sobrevive a novas validações.
  - "+ Contato que você achou" registra o número que descobriu ligando ou visitando.
- **Quando roda**:
  - Sozinha, depois da pesquisa de cada lead. O Maps só é consultado para quem passa da nota mínima.
  - Na tela do lead, com "Validar de novo".
  - Na campanha, com "Validar os pendentes" ou "Validar todos de novo"; com filtro por situação e selo na lista.
- Configurações → Validação dos contatos: chave do Google (com teste), limite do mês, Maps automático, a partir de
  quantas empresas é contador, verificação do domínio.
- Os dados do Google Maps são apagados depois de 30 dias (exigência do Google); fica só a referência do lugar.
- CLI: `eng validar status|lead|campanha|marcar`.
- Migration 0009: tabela `lead_contato`; validação no lead; índices de telefone e e-mail na base da Receita.
  A primeira abertura depois da atualização pode levar alguns minutos com estados grandes importados.

## 1.4.0 — 2026-10-14

Primeiro passo da automação de vendas: o Eng passa a enviar e ler e-mail pelo seu Gmail, as tarefas já vêm com a
mensagem escrita e a IA propõe o mapa de mercado. Tudo continua funcionando à mão.

- **E-mail pelo Gmail** (senha de app; fica só no seu computador):
  - "Enviar e-mails dos aprovados" na campanha e "Enviar pelo Gmail" no lead e nas tarefas.
  - **Ritmo seguro**: primeiros contatos começam em 20 por dia e sobem 5 por semana até 40; só em dia útil,
    das 8h às 18h, com intervalo mínimo entre envios; teto de 400 envios por dia. Primeiro contato com
    "responda SAIR". Quem pediu para sair nunca mais recebe.
  - **Leitura das respostas** a cada 5 minutos, olhando só respostas a e-mails que o Eng mandou.
    - Classificação: interessado, pediu retorno, sem interesse, SAIR ou resposta automática, por regras ou pela IA.
    - SAIR e respostas automáticas são aplicadas na hora; as demais ficam para você conferir com um clique.
    - Quem respondeu sai da fila de envio, o placar do piloto é atualizado e nasce a tarefa "Responder e-mail".
  - Tela **E-mail**: situação, limite do dia, respostas a conferir, fila, enviados, erros e cancelados.
    "Testar envio e leitura" em Configurações → E-mail.
- **Mensagens prontas nas tarefas**:
  - Tipos atendidos: follow-up de proposta, proposta vencida, cobrança, renovação, próximo serviço, pedido de
    indicação, follow-up de lead, retorno, lead interessado, cliente que procurou, responder e-mail e próxima atividade.
  - Cada uma abre com o texto escrito a partir de um modelo editável (Configurações → Mensagens das tarefas) e dos
    dados do cliente: nome, proposta, valor, vencimento, serviço.
  - Ações: enviar pelo Gmail (na mesma conversa, quando é resposta ou follow-up), abrir no WhatsApp ou copiar.
  - "Melhorar com a IA" reescreve com o histórico do cliente; você revisa antes de enviar.
- **Follow-up de lead sem resposta**: a agenda lembra 4 dias depois do primeiro contato (configurável), com a mensagem
  pronta em resposta ao primeiro e-mail; some sozinho se a pessoa responder.
- **Mapa de mercado com a IA** (Vendas → Mercado → Sugerir com a IA):
  - Para cada serviço, a IA propõe motivos de compra com a norma de referência e os tipos de empresa que mais compram.
  - O Eng traduz em CNAEs pela base da Receita, cria segmentos e hipóteses, mede e ranqueia.
  - As sugestões chegam marcadas "IA" para aceitar ou arquivar. Rodar de novo não duplica.
- Hipótese de serviço "sob orçamento" usa o ticket médio (histórico ou estimado) em vez de zero, com o aviso.
- CLI: `eng email status|testar|campanha|ler|respostas`.
- Migration 0008 (e-mails enviados e recebidos, modelos de mensagem, parâmetros).

## 1.3.0 — 2026-10-13

Primeira versão do Eng como "o resto da operação" do escritório: além de vender e executar, ele lembra de tudo o que
não faz sozinho e organiza a venda com método. Premissa: nada depende só da IA — tudo funciona à mão nos mesmos campos.

**Base sólida (marco 0)**
- **Campanhas sem IA**: modelos de mensagem do engenheiro por canal (campos `{primeiro_nome}`, `{empresa}`, `{cidade}`,
  `{servico}`, `{gancho}`, `{remetente}`, `{escritorio}`, `{telefone}`), IA opcional por campanha (pesquisa e mensagens),
  pesquisa feita à mão no lead (site, resumo, notas, nota, decisor, contatos), mensagem escrita à mão em qualquer canal,
  contato e conversão direto de um lead novo. A fila não para mais por falta de IA: usa a nota da Receita e os modelos.
- **Backup automático diário** sem a base da Receita (re-baixável), rodízio de 14 diários + 1 mensal, backup antes de
  atualizar. Lista e pasta dos backups em Configurações → Sistema.
- **Atualização automática**: manifesto `versao.json` (versão, url, sha256), download com retomada, conferência SHA-256
  e abertura do instalador. Endereço configurável; procura uma vez por dia.
- **Pacote de diagnóstico** (.zip): versão, situação de cada peça, configuração sem senhas e logs. Sem dados de clientes.
- **Supervisor**: a cada 30 min revisa a agenda, faz o backup do dia, religa a fila de campanhas se ela parou e procura
  atualização. Tela "Sistema" mostra banco, fila, IA, navegador, backup, agenda e importação.
- **Questionário semanal** (1 minuto): horas fora da engenharia — a métrica principal do produto.

**Agenda e disciplina comercial (marco 1)**
- **Agenda**: tarefas com data, prioridade e origem; dias úteis (feriados nacionais calculados + feriados locais),
  limite de tarefas automáticas por dia, adiar/concluir/descartar, resultado vai para o histórico da empresa.
- **Varredura** (idempotente) que cria e fecha sozinha: follow-up de proposta (D+3, D+7, D+15), proposta vencida,
  emitir ART (OS concluída sem número), emitir nota fiscal (título sem número — o Eng não emite NFS-e), cobrança
  (10 e 30 dias de atraso), renovação (60 e 30 dias antes de vencer, pela validade do serviço), próximo serviço
  (relacionados), pedido de indicação, primeiro contato de leads aprovados, cliente que procurou (responder em 2 h),
  próxima atividade da oportunidade, retorno combinado com lead, lead interessado, decidir piloto, revisão comercial
  semanal e questionário.
- **Origem comercial obrigatória** na oportunidade (campanha, indicação, parceiro, cliente procurou, cliente antigo,
  renovação, recorrente, outro) + detalhe; novo estágio **Visita técnica** no funil.
- **Catálogo**: validade em meses, pacotes prontos (escopo, prazo, preço — viram item de proposta com um clique),
  serviços relacionados e motivos de compra. Número da ART na OS e da nota fiscal no título.

**Sistema de vendas manual (marco 2)**
- **Motivos de compra** com força pelo tipo (obrigação fiscalizada 5, exigência de terceiro 4, evento 4, ganho 3,
  obrigação sem fiscalização 2, "seria bom" 1; sem referência, obrigação vale no máximo 2) e base inicial de 16 motivos.
- **Segmentos** (filtros salvos da base da Receita) e **hipóteses** serviço × segmento com tamanho, taxa esperada pela
  força (3%, 2%, 1%, 0,5%, 0,2% — configurável), potencial, confiança (20 + evidências) e prioridade. Tela **Mercado**.
- **Pilotos**: campanha com amostra aleatória (25), meta de resposta (15%) e de propostas (1), prazo (3 semanas),
  placar e sugestão (escalar, ajustar, abandonar). Escalar cria a campanha completa e grava a taxa real na hipótese.
- **Meta do mês**, **meta reversa** (abordagens → conversas → propostas → negócios), **previsão 30/60/90**
  (garantido + provável + funil), **ritmo semanal** e tela **Revisão comercial** com as ações da semana.
- CLI: `eng agenda hoje|varrer|listar|nova|concluir|adiar|descartar`, `eng vendas mercado|revisao|meta|previsao|motivos|
  piloto|decidir`, `eng sistema supervisor|diagnostico|atualizacao|backups|uso`, `eng op novo --origem`.
- Migrations 0005–0007 (aplicadas sozinhas ao abrir; bancos da 1.0 são atualizados sem perder dados).

## 1.0.0 — 2026-10-13

- **Campanhas de prospecção**: escolha estados (vários), cidades, atividades (CNAE), porte, idade, capital e exigência de
  contato; o Eng conta ao vivo e cria os leads a partir da base local da Receita, em ordem de chance (contato, domínio de
  e-mail próprio, celular, porte, capital, idade, matriz; MEI vale menos).
- **Base da Receita local**: baixa os dados abertos do CNPJ (pasta WebDAV da Receita, mês mais recente completo), filtra
  os estados escolhidos e guarda só estabelecimentos ativos, empresas e sócios. Prévia do tamanho antes de baixar,
  limite de espaço em Configurações → Base da Receita, download com retomada, cancelamento, atualizar e remover estado.
- **IA local**: detecta RAM, núcleos, AVX2 e placa de vídeo (NVIDIA/AMD/Intel) e escolhe Llama 3.2 1B, 3.2 3B ou 3.1 8B
  (Q4_K_M) em CPU, CUDA ou Vulkan. O instalador baixa llama.cpp b11580 + modelo (`eng ia instalar --auto`). O
  `llama-server` liga sob demanda, cai para CPU se a placa falhar e desliga após 5 min parado. Respostas sempre em JSON
  por gramática (GBNF). Opção de usar um servidor compatível com OpenAI (Ollama, LM Studio).
- **Pesquisa web**: Edge/Chrome sem janela (protocolo DevTools) ou download simples; site pelo domínio do e-mail ou
  pela busca (DuckDuckGo), ignorando sites de cadastro de CNPJ; lê início + sobre/serviços/contato; extrai telefones,
  WhatsApp, e-mails e redes. Respeita robots.txt, intervalo por site, cache de 30 dias e pausa se o buscador pedir
  verificação.
- **Resumo e nota por lead** (salvos com as fontes) e **mensagens personalizadas** para WhatsApp, e-mail, roteiro de
  ligação e roteiro de visita, geradas a partir da nota mínima (50, ajustável em Configurações e por campanha).
- Revisão, edição, aprovação, abrir no WhatsApp/e-mail, registro de contato, descarte com lista de não contatar e
  conversão em empresa + oportunidade (sócios viram contatos, resumo vai para a linha do tempo).
- Fila em segundo plano persistente (sobrevive a fechar o Eng), com prioridade para pedidos manuais.
- CLI: `eng receita status|previa|importar|remover|cnae`, `eng ia status|instalar|testar`,
  `eng campanha listar|ver|leads|contar|nova|pausar|retomar|processar`, `eng lead ver`.
- Instalador com componente "IA local" e pergunta na desinstalação se apaga a IA baixada.

## 0.3.0 — 2026-10-13

- **Cadastro pelo CNPJ**: digite o CNPJ e o Eng busca nos dados abertos da Receita Federal (BrasilAPI → Minha Receita →
  CNPJá → CNPJ.ws, nessa ordem) e preenche razão social, fantasia, endereço, CEP, cidade/UF, telefone, e-mail, CNAE,
  porte, abertura e situação cadastral. Sócios podem virar contatos. Avisa se o CNPJ já está cadastrado ou não está ativo.
- Botão "Atualizar pela Receita" na edição da empresa e "Buscar na Receita" nos dados do escritório.
- CLI: `eng cnpj <cnpj>` e `eng empresa novo --cnpj <cnpj>` (sem --razao, completa pela Receita).
- Novos campos da empresa: endereço, bairro, CEP, CNAE, porte, data de abertura, situação na Receita.
- `ENG_CNPJ_URL` permite apontar uma instância própria do Minha Receita.

## 0.2.0 — 2026-10-13

- **MySQL embutido**: o instalador traz o MySQL Community 26.7; o Eng prepara o banco na primeira abertura, gera
  a senha automaticamente e liga/desliga o servidor junto com o app. Tela de "preparando o banco".
- Instalador confere e instala o Visual C++ Redistributable; desinstalar desliga o banco e preserva os dados.
- CLI: `eng db parar`; `eng serve` desliga o banco com Ctrl+C.
- Sessão MySQL no fuso local; testes de integração validados também no MySQL 26.7 para Windows.

## 0.1.0 — 2026-10-13

Primeira versão utilizável.

- Núcleo Rust com MySQL 8: empresas, contatos, equipamentos do cliente, atividades, oportunidades e funil,
  catálogo de serviços, propostas com revisões e impressão, projetos, OS com checklist, títulos a receber e a pagar,
  caixa do mês, painel do dia, busca global, importação de empresas por CSV, auditoria e backup (mysqldump).
- App desktop Windows (Tauri 2 + Svelte 5) com tema claro/escuro, paleta `Ctrl+K` e atalhos de teclado.
- CLI `eng` com tabelas no terminal, `--json` e modo `eng serve` (app no navegador).
- 16 testes Rust (6 de integração em MySQL real) e 4 testes de frontend.
