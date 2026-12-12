# Fase 22 — o lugar da obra: mapa, satélite com data, imagens antigas e Raio-X

**Situação da fase:** em andamento
**Início:** 8d18af8
**Versões:** Eng ERP 1.23.0

**Objetivo:** a ficha da obra no ERP mostra onde ela fica e tudo o que há de público sobre o lugar.

**Pedido do Denys (12/12):** "ao clicar em uma obra apareça imagens de satélite da obra, além de sua localização
no mapa e o máximo de informações disponíveis".

**Respostas do Denys (12/12):**
1. Satélite: "crie conexão pra mais de um, tente usar o esri, se tiver um gratuito como bing [...] também".
2. "É fundamental trazer qual a data da foto."
3. Informações: imagens antigas do local, dados públicos do lugar e "dados da obra igual o raio x com ia dos leads".
4. Onde: no ERP.

**Regra (vem da fase 17):** nada com mensalidade. O fornecedor de satélite fica trocável, como a sincronia do celular.
O Bing gratuito acabou em 2025, então não entra.

### F22-R01 — O mapa e o satélite na ficha da obra

**Situação:** aceito

**Requisito:** a ficha da obra mostra o ponto da obra no mapa e na imagem de satélite.

**Como fazer:**
1. Use o ponto do GPS da obra (fase 15). Sem ele, procure o endereço no OpenStreetMap e grave o ponto achado.
2. Deixe a pessoa acertar o ponto com um clique no mapa. Grave a mudança na auditoria.
3. Troque entre o mapa e o satélite com um botão.
4. Ponha botões que abrem o lugar no Google Maps, no Street View e no Google Earth.

**Como conferir:** teste `[F22-R01]` do núcleo e o roteiro `fase22.py`.

### F22-R02 — A data da foto de satélite

**Situação:** aceito

**Requisito:** a imagem de satélite mostra a data da foto no ponto da obra.

**Como fazer:**
1. No Esri, leia a data, a resolução e a origem da foto nos dados públicos das imagens.
2. No Google, mostre o ano do aviso de direitos da imagem.
3. Quando o fornecedor não dá a data, escreva "o fornecedor não informa a data da foto".

**Como conferir:** teste `[F22-R02]` do núcleo e o roteiro `fase22.py`.

### F22-R03 — Mais de um fornecedor de satélite

**Situação:** aceito

**Requisito:** as configurações do ERP escolhem o fornecedor de satélite e guardam a chave de cada um.

**Como fazer:**
1. O padrão é o Esri, que funciona sem chave. A chave da conta gratuita do Esri é opcional.
2. Aceite também o Mapbox (chave gratuita) e o Google (chave com cartão).
3. Ponha um botão "Testar" para cada fornecedor.
4. Na ficha da obra, deixe trocar o fornecedor da imagem na hora.
5. Um fornecedor com erro não trava a ficha: mostre o aviso e o mapa.

**Como conferir:** teste `[F22-R03]` do núcleo e o roteiro `fase22.py`.

### F22-R04 — As imagens antigas do lugar

**Situação:** aceito

**Requisito:** a ficha mostra as fotos de satélite antigas do ponto, cada uma com a data dela.

**Como fazer:**
1. Use o arquivo de imagens antigas do Esri (Wayback), que é gratuito.
2. Mostre uma foto por data diferente, da mais nova para a mais velha.
3. Busque só quando a pessoa pedir, e guarde o que achou para a próxima vez.

**Como conferir:** teste `[F22-R04]` do núcleo e o roteiro `fase22.py`.

### F22-R05 — Os dados públicos do lugar

**Situação:** aceito

**Requisito:** a ficha mostra os dados públicos do lugar da obra.

**Como fazer:**
1. Mostre o município do IBGE com o código, a região e a população do último censo.
2. Mostre a altitude do terreno no ponto.
3. Mostre o endereço que o OpenStreetMap dá para o ponto.
4. Mantenha a situação no CNO (fase 9).
5. Guarde a data de cada consulta e deixe atualizar.

**Como conferir:** teste `[F22-R05]` do núcleo e o roteiro `fase22.py`.

### F22-R06 — O Raio-X da obra

**Situação:** aceito

**Requisito:** a ficha da obra gera um Raio-X, como o Raio-X dos leads do CRM.

**Como fazer:**
1. Junte as evidências: o cadastro, o CNO, as fotos e as datas, os dados públicos, os equipamentos e as pendências.
2. Numere as evidências e mostre a fonte de cada uma.
3. Com a IA local, escreva o resumo, os pontos de atenção e as perguntas para a próxima visita.
4. Sem a IA, monte o Raio-X com regras e diga isso na tela.
5. Grave o Raio-X com a data e deixe copiar em texto.

**Como conferir:** teste `[F22-R06]` do núcleo e o roteiro `fase22.py`.
