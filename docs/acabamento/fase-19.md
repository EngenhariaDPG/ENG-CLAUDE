# Fase 19 — a tela de blocos e os ícones com personalidade

**Situação da fase:** feita
**Início:** 012cd89
**Versões:** Eng CRM 2.49.0, Eng ERP 1.20.0 e Eng Campo 1.9.0

**Objetivo:** o CRM e o ERP abrem numa tela de blocos, como o Eng Campo, com ícones próprios e cores por área.

**Pedido do Denys (11/12):** levar a tela de ícones do celular para o computador, com blocos que mostram informação.
Ele quer ícones de verdade (uma máquina para equipamentos, uma obra para obras) e cores diferentes, para dar
personalidade aos programas. A tela inicial de hoje diz pouco.

**Aceite do Denys (11/12):** "Gostei de tudo e isso mesmo, pode dar prosseguimento", depois de ver a prova visual.

**Escola seguida:** a tela de blocos do SAP Fiori (blocos que abrem o app e blocos com número). Lição das Live Tiles do
Windows: o bloco só mostra o que pede ação.

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| bloco | O quadrado da tela inicial que abre uma área e pode mostrar um número. | tile, card |
| tela de blocos | A tela inicial com todos os blocos. | launchpad, dashboard |

### F19-R01 — A tela de blocos no ERP e no CRM

**Situação:** aceito

**Requisito:** a tela Hoje do ERP e do CRM abre com a tela de blocos, um bloco para cada área.

**Como fazer:**
1. Ponha um bloco para cada área do menu, com o ícone, o nome e uma linha de informação.
2. Abaixo dos blocos, deixe a lista "Precisa de você hoje".
3. Mantenha o menu do topo para ir de uma área a outra sem voltar aos blocos.

**Como conferir:** teste `[F19-R01]` do front e revisão das telas.

### F19-R02 — O número que pede ação no bloco

**Situação:** aceito

**Requisito:** o bloco mostra o número que pede ação; o que precisa de você fica em destaque.

**Como fazer:**
1. Mostre em cada bloco um número da área, por exemplo "3 vencem esta semana".
2. Destaque a borda do bloco quando o número pede ação.
3. Mostre o ponto vermelho quando há algo vencido.

**Como conferir:** teste `[F19-R02]` do front.

### F19-R03 — Os ícones próprios com a cor de cada área

**Situação:** aceito

**Requisito:** cada área tem um ícone desenhado para o Eng e uma cor própria, no claro e no escuro.

**Como fazer:**
1. Desenhe os ícones em duas camadas: a área cheia na cor suave e as linhas na cor forte.
2. Use a mesma cor da área no menu, nos blocos e no celular.
3. Use os mesmos ícones no Eng Campo.

**Como conferir:** teste `[F19-R03]` do front e revisão das telas no claro e no escuro.
