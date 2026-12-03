# Fase 11 — modelos de checklist e de relatório

**Situação da fase:** em andamento
**Início:** 8f9d23c
**Versões:** Eng ERP 1.13.0 e Eng Campo 1.3.0

**Objetivo:** o Denys cria os próprios modelos de checklist e monta o relatório da inspeção com os blocos que quiser.
O Eng Campo usa os modelos na obra e o PDF sai igual no celular e no ERP.

**Pedido do Denys (29/11):** os modelos de checklist feitos por ele, com o relatório do jeito dele e com o logo.
Antes: "Checklists por norma", com betoneira, mini grua e guincho de coluna.

**Escolhas do Denys (29/11):**
1. Os tipos de pergunta: a medição com faixa, o texto, o sim ou não, a lista, a foto obrigatória e as assinaturas.
2. O relatório se monta com blocos, com as cores, a fonte e a prévia na hora.
3. O relatório leva várias imagens: o logo do Denys, o logo do cliente, o selo do CREA e o carimbo.
4. O Denys cria e muda os modelos no ERP. O celular recebe os modelos na sincronia.

**Pedido do Denys (02/12):** temas no relatório, com as cores, as fontes e os tamanhos de cada parte (F11-R07).
Ele escolheu os temas guardados por ele, para usar um tema diferente em cada modelo.

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| modelo de checklist | As seções e as perguntas de uma inspeção, com o relatório dela. | formulário |
| pergunta | Um item do checklist, com o formato da resposta. | campo |
| bloco | Uma parte do relatório: imagem, título, dados, checklist, fotos, texto, assinaturas. | componente |
| medição | Uma pergunta com número, unidade e faixa aceitável. | leitura |

### F11-R01 — As perguntas do checklist

**Situação:** aceito

**Requisito:** a pergunta do checklist tem o formato da resposta, a seção e a referência da norma.

**Como fazer:**
1. Dê os formatos: conformidade, medição, sim ou não, lista e texto.
2. Na medição, guarde a unidade e a faixa aceitável. Fora da faixa, marque "não conforme" sozinho.
3. No sim ou não, guarde a resposta certa. A outra resposta marca "não conforme".
4. Na lista, guarde as opções. Na lista e no texto, a resposta é "informado".
5. Guarde a seção, a referência da norma, a ajuda e a foto obrigatória.
6. Aceite os checklists que já existem, sem mudança.

**Como conferir:** teste `[F11-R01]` das regras da resposta.

### F11-R02 — Os modelos de checklist no ERP

**Situação:** aceito

**Requisito:** o ERP guarda os modelos de checklist e cada tipo de equipamento usa um modelo.

**Como fazer:**
1. Dê a tela "Modelos de checklist" em Equipamentos.
2. Dê o nome, a norma, as seções, as perguntas e as assinaturas pedidas.
3. Dê as ações de mudar a ordem, copiar, tirar e acrescentar a pergunta.
4. No tipo de equipamento, escolha o modelo.
5. A inspeção nova começa com as perguntas do modelo do tipo.
6. Dê as ações de copiar o modelo e de arquivar o modelo. Nada é apagado.

**Como conferir:** teste `[F11-R02]` com o banco e ponta a ponta `fase11.py`.

### F11-R03 — O relatório montado com blocos

**Situação:** aceito

**Requisito:** o modelo de checklist tem o relatório montado com blocos, com a prévia em PDF.

**Como fazer:**
1. Dê os blocos: imagens, título, dados, checklist, pendências, fotos, texto, assinaturas, linha e página nova.
2. Dê a ação de mudar a ordem dos blocos e de tirar o bloco.
3. No bloco de dados, escolha os dados e o número de colunas.
4. No bloco de checklist, escolha as colunas e o agrupamento pelas seções.
5. No título e no texto, aceite os dados da inspeção, como `{equipamento}` e `{data}`.
6. Dê a cor principal, a fonte, o tamanho da letra e o rodapé.
7. Mostre a prévia em PDF com dados de exemplo a cada mudança.

**Como conferir:** teste `[F11-R03]` do desenho do PDF e ponta a ponta `fase11.py`.

### F11-R04 — As imagens do relatório

**Situação:** aceito

**Requisito:** o bloco de imagens põe várias imagens, cada uma no lugar e no tamanho escolhidos.

**Como fazer:**
1. Dê a biblioteca de imagens do relatório: o logo, o selo do CREA, o carimbo.
2. Aceite imagem PNG e JPEG.
3. Dê o logo do cliente na ficha do cliente. O bloco de imagens usa o logo do cliente do equipamento.
4. No bloco, escolha até três imagens lado a lado, com a altura e o alinhamento.

**Como conferir:** teste `[F11-R04]` do desenho do PDF.

### F11-R05 — O checklist no Eng Campo

**Situação:** aceito

**Requisito:** o Eng Campo faz a inspeção pelo modelo, com todos os formatos de pergunta e as assinaturas.

**Como fazer:**
1. Receba os modelos e as imagens na sincronia.
2. Mostre as perguntas pelas seções, com a referência da norma e a ajuda.
3. Dê o teclado de números na medição e mostre a faixa aceitável.
4. Não conclua a inspeção sem a foto obrigatória e sem as assinaturas pedidas.
5. Dê a assinatura com o dedo na tela, com o nome e o cargo de quem assina.
6. Faça o PDF no celular com o relatório do modelo.

**Como conferir:** testes do front `[F11-R05]` e ponta a ponta `fase11.py`.

### F11-R06 — Modelos prontos por norma

**Situação:** aceito

**Requisito:** o ERP dá modelos prontos para o Denys copiar e ajustar.

**Como fazer:**
1. Dê os modelos prontos: betoneira, mini grua, guincho de coluna e elevador de cremalheira.
2. Dê também os modelos: balancim e andaime suspenso, linha de vida, vaso de pressão e PMOC.
3. Ponha em cada pergunta a norma de referência.
4. Avise que o Denys confere o modelo antes do primeiro uso.

**Como conferir:** teste `[F11-R06]`: cada modelo pronto passa na conferência do modelo.

### F11-R07 — O tema do relatório

**Situação:** aceito (pedido do Denys em 02/12/2026, durante a fase)

**Requisito:** o modelo de checklist escolhe um tema para o relatório e ajusta cada parte.

**Como fazer:**
1. Dê os temas prontos, cada um com as cores, as fontes e os tamanhos da letra.
2. Dê a fonte, o tamanho, a cor e o negrito de cada parte.
3. As partes são os títulos, os subtítulos e o texto comum.
4. Mostre o tema escolhido. A mudança numa parte vira um tema personalizado.
5. Dê "Meus temas": o Denys guarda o tema com um nome, muda e arquiva.
6. Cada modelo escolhe um tema pronto ou um dos temas do Denys.
7. A prévia em PDF mostra o tema a cada mudança.

**Como conferir:** teste `[F11-R07]` do desenho do PDF e ponta a ponta `fase11.py`.
