# Fase 21 — o botão Áreas no lugar do menu do topo

**Situação da fase:** feita
**Início:** c5f1146
**Versões:** Eng CRM 2.50.0 e Eng ERP 1.22.0

**Objetivo:** cada tela tem um caminho só para as áreas: os blocos.

**Pedido do Denys (12/12):** com a tela de blocos, o ERP ficou com dois botões para as mesmas coisas.
O menu do topo e os blocos da tela Hoje abrem as mesmas áreas.

**Aceite do Denys (12/12):** ele escolheu "Menu vira botão de áreas": o topo fica com o logotipo, a busca
e um botão Áreas, que abre os mesmos blocos em qualquer tela. Ele também escolheu "Manter a lista":
o bloco mostra o número, e a lista "Precisa de você" mostra o detalhe e o botão da ação.

### F21-R01 — O botão Áreas no topo

**Situação:** aceito

**Requisito:** no CRM e no ERP, o topo troca os grupos do menu por um botão Áreas.

**Como fazer:**
1. Ponha o botão Áreas logo depois do logotipo.
2. Mostre ao lado do botão o nome da área da tela aberta.
3. Mantenha a busca, o sino, o Prumo, a ajuda, as configurações e o tema.
4. Mantenha as teclas Alt+número de cada tela.

**Como conferir:** teste `[F21-R01]` do front e o roteiro `fase21.py`.

### F21-R02 — O painel de áreas em blocos

**Situação:** aceito

**Requisito:** o botão Áreas abre um painel com todas as telas do menu em blocos, agrupadas como no menu.

**Como fazer:**
1. Ponha também as abas com ícone próprio, para o painel ter os mesmos blocos da tela Hoje.
   No ERP, são Obras, Vindos do celular e Modelos de checklist, logo depois de Equipamentos.
2. Use o ícone próprio da área quando ele existir, e o ícone comum nas outras telas.
3. Mostre a tecla Alt+número no bloco que tem uma.
4. Destaque o bloco da tela aberta.
5. Feche o painel com Esc, com um clique fora ou ao escolher uma tela.
6. Ao fechar com Esc, devolva o foco ao botão Áreas.

**Como conferir:** teste `[F21-R02]` do front, o roteiro `fase21.py` e a revisão das telas.

### F21-R03 — A tela Hoje sem mudança

**Situação:** aceito

**Requisito:** a tela Hoje mantém os blocos com o número e a lista "Precisa de você" com a ação.

**Como conferir:** o roteiro `fase21.py` e o roteiro `fase19.py`.
