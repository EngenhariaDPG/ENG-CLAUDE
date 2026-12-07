# Fase 13 — o Eng Campo antes de parear

**Situação da fase:** em andamento
**Início:** e6e103c
**Versões:** Eng Campo 1.4.0 e Eng ERP 1.15.0

**Objetivo:** o Denys inspeciona com o Eng Campo desde o primeiro uso, sem o computador.
Quando ele parear com o Eng ERP, o celular manda tudo sozinho.

**Pedido do Denys (07/12):** no primeiro uso, o celular libera a inspeção antes de parear com o computador.
O celular já vem com os modelos de elevador, balancim, grua e os outros. Ao parear, tudo vai para o ERP sozinho.

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| modo sem computador | O Eng Campo usado antes do primeiro pareamento, com os dados só no celular. | modo offline |
| modelo pronto | Um dos oito modelos de checklist que vêm com o Eng ERP e o Eng Campo (fase 11). | modelo padrão |

### F13-R01 — Começar sem o computador

**Situação:** aceito

**Requisito:** o Eng Campo novo deixa o Denys começar sem parear com o Eng ERP.

**Como fazer:**
1. Na tela de parear, dê a ação "Começar sem o computador".
2. Peça o nome da empresa, o responsável técnico e o CREA, todos opcionais.
3. Use esses dados no relatório em PDF do celular.
4. Mostre "Para enviar" com o aviso de que o envio começa ao parear.

**Como conferir:** teste `[F13-R01]` do front e ponta a ponta `fase13.py`.

### F13-R02 — Os modelos prontos no celular

**Situação:** aceito

**Requisito:** o Eng Campo traz os oito modelos prontos, sem precisar do Eng ERP.

**Como fazer:**
1. No equipamento novo, ofereça os modelos prontos como tipo de equipamento.
2. A inspeção segue as perguntas, as assinaturas e o relatório do modelo pronto.
3. Depois de parear, esconda o modelo pronto que um tipo do ERP já usa.

**Como conferir:** teste `[F13-R02]` do front e ponta a ponta `fase13.py`.

### F13-R03 — O envio ao parear

**Situação:** aceito

**Requisito:** ao parear, o celular manda sozinho tudo o que o Denys fez antes.

**Como fazer:**
1. Depois do pareamento, sincronize sem esperar o toque do Denys.
2. Mande os clientes, as obras, os equipamentos e as inspeções como mudanças do celular.
3. No ERP, o equipamento de modelo pronto usa o tipo que já tem esse modelo.
4. Sem esse tipo, o ERP cria o modelo e o tipo, com a auditoria.
5. A inspeção desse equipamento fica com o modelo do tipo.

**Como conferir:** teste `[F13-R03]` de banco e ponta a ponta `fase13.py`.
