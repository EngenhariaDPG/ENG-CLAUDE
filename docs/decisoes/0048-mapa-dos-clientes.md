# ADR 0048 — Mapa dos clientes (Eng CRM 2.41 e Eng ERP 1.3)

**Situação:** aceita (2026-11-16). Pedido do Denys: "quero um mapa interativo onde mostre a localização de cada
cliente cadastrado (no CRM tem que ter como escolher entre aparecer também os clientes de uma campanha)", para os dois
programas.

## Decisão

1. **Um crate comum, `eng-geo`** (`crates/geo`), usado pelo CRM e pelo ERP: a tabela dos 5.570 municípios do IBGE com
   a posição da sede (`dados/municipios.csv`, de kelvins/municipios-brasileiros, licença MIT, embutida no programa),
   a chave do endereço normalizado, a busca no **Nominatim** (o buscador do OpenStreetMap) e a montagem do mapa
   (`montar`, `pendentes`). O desenho é um componente comum do front (`$lib/ui/Mapa.svelte` com **Leaflet** e os
   tiles do OpenStreetMap; `$lib/ui/MapaTela.svelte` com a legenda, "Localizar" e os sem endereço).
2. **Duas precisões.** Sem o endereço procurado, o ponto vai para o centro da cidade (sem internet, na hora); a busca
   por rua e cidade (ou, sem achar, pelo CEP) troca pelo ponto do endereço. O resultado — achado ou não — fica
   guardado pela chave (`cadastro.local` no ERP, migração 0009; `local_endereco` no CRM, migração 0027): o mesmo
   endereço não é procurado de novo; mudou o endereço, muda a chave. É um guardado de busca, não dado do usuário: não
   entra na auditoria.
3. **A regra do Nominatim:** no máximo um pedido por segundo e um nome de programa no pedido. A busca roda no servidor
   (com o nome "Eng ERP"/"Eng CRM"), em rodadas de 5 que a tela repete até acabar; 429 vira a mensagem "o
   OpenStreetMap pediu uma pausa" e o que já foi achado fica. O fundo do mapa vem de `tile.openstreetmap.org` (a CSP
   das duas janelas libera só esse endereço para imagens).
4. **CRM:** as empresas (só clientes ou todas) e, escolhendo uma campanha, os contatos dela que ainda não viraram
   empresa (cor própria). Os comandos ficam com os das campanhas (`eng-prospeccao`). **ERP:** clientes, fornecedores
   ou os dois (`eng-erp-cadastro`).

## Fora (por enquanto)

Fundo do mapa sem internet, rotas e distâncias entre clientes, agrupar pontos próximos, desenhar a área de atuação e
um servidor de mapas próprio (para muitos usuários, trocar o endereço dos tiles por um serviço pago).
