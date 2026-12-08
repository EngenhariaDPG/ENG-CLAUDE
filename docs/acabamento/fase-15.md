# Fase 15 — o Eng Campo mais independente: a navegação, os cadastros e as correções

**Situação da fase:** em andamento
**Início:** 24b5e9b
**Versões:** Eng ERP 1.17.0 e Eng Campo 1.6.0

**Objetivo:** o Denys faz no celular o trabalho de campo inteiro, sem precisar do computador para corrigir nada.

**Pedido do Denys (08/12):** o celular tem de ser mais independente.
Ele pediu o endereço da obra pelo GPS e a edição dos clientes, das inspeções e dos equipamentos.
Ele também pediu uma tela mais intuitiva, com navegação por ícones, como os apps do celular.

**Aceita pelo Denys em 08/12.** **Respostas dele:** a tela inicial é de ícones.
A inspeção pode ser corrigida sempre: depois de enviada, o PDF ganha uma revisão nova.
O GPS guarda o ponto e busca o endereço pela internet; o Denys confere.

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| tela inicial | A tela de ícones que abre o Eng Campo. | menu, dashboard |
| ícone | O botão grande da tela inicial que abre uma parte do Eng Campo. | atalho |
| correção | A mudança feita no celular num registro que já existe. | edição, alteração |
| ponto do GPS | A latitude e a longitude que o celular leu. | coordenada |

### F15-R01 — A tela inicial de ícones

**Situação:** aceito

**Requisito:** o Eng Campo abre numa tela de ícones grandes, um para cada parte.

**Como fazer:**
1. Mostre os ícones Equipamentos, Clientes, Obras, Inspeções, Para enviar e Ajustes.
2. Em Para enviar, mostre o número de itens que esperam o envio.
3. Cada parte tem o botão de voltar à tela inicial no alto.
4. O botão voltar do Android volta uma tela; na tela inicial, ele fecha o app.
5. Em Ajustes, ponha o pareamento, os dados da empresa e a versão do app.

**Como conferir:** teste `[F15-R01]` do front e ponta a ponta `fase15.py`.

### F15-R02 — Os clientes no celular

**Situação:** aceito

**Requisito:** o Denys vê, cadastra e corrige os clientes no celular.

**Como fazer:**
1. Em Clientes, mostre a lista com a busca pelo nome.
2. A ficha do cliente mostra os dados, as obras e os equipamentos dele.
3. Dê o cadastro do cliente novo com o nome, o CNPJ, o telefone, o e-mail e a cidade.
4. Dê a correção dos mesmos dados na ficha.
5. A correção vai ao ERP como mudança do celular, para conferir em "Vindos do celular".

**Como conferir:** teste `[F15-R02]` de banco e do front, e ponta a ponta `fase15.py`.

### F15-R03 — As obras e o endereço pelo GPS

**Situação:** aceito

**Requisito:** o Denys cadastra e corrige as obras no celular, com o endereço tirado do GPS.

**Como fazer:**
1. Em Obras, mostre a lista com a busca e a ficha da obra, com os equipamentos que estão nela.
2. No cadastro e na correção da obra, dê o botão "Usar a minha localização".
3. Guarde o ponto do GPS na obra, também no ERP.
4. Com internet, busque a rua, o número, a cidade e a UF do ponto, e preencha os campos.
5. Sem internet, guarde só o ponto e diga que o endereço fica para depois.
6. Na ficha da obra, dê o botão "Abrir no mapa".

**Como conferir:** teste `[F15-R03]` de banco e do front, e ponta a ponta `fase15.py`.

### F15-R04 — A correção do equipamento

**Situação:** aceito

**Requisito:** o Denys corrige no celular o equipamento já cadastrado, também o que ainda não foi enviado.

**Como fazer:**
1. Em Equipamentos, mostre a lista com a busca, o cliente e a obra de cada um.
2. Na ficha, dê o botão "Corrigir" no alto, sempre à vista.
3. Corrija a identificação, o fabricante, o modelo, o número de série, a capacidade e o cliente.
4. No equipamento ainda não enviado, mude o cadastro que está na fila.

**Como conferir:** teste `[F15-R04]` do front e ponta a ponta `fase15.py`.

### F15-R05 — As inspeções e a correção

**Situação:** aceito

**Requisito:** o Denys vê as inspeções no celular e corrige a inspeção depois de registrada.

**Como fazer:**
1. Em Inspeções, mostre as inspeções do celular e as últimas do ERP, da mais nova para a mais antiga.
2. Abra a inspeção para ver as respostas e o relatório em PDF.
3. A inspeção ainda não enviada abre de novo na tela da inspeção, para mudar à vontade.
4. A inspeção já enviada é corrigida na mesma tela e vai ao ERP como mudança do celular.
5. Ao aceitar, o ERP guarda a versão anterior e grava o PDF novo como revisão do mesmo documento.
6. A pergunta que deixa de ser não conforme fecha a pendência dela; a que passa a ser abre uma.

**Como conferir:** teste `[F15-R05]` de banco e do front, e ponta a ponta `fase15.py`.
