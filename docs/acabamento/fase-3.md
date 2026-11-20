# Fase 3 — ERP 1.5 e Financeiro 1.4: fichas que abrem na situação

**Situação da fase:** feita
**Início:** 93c8805
**Entrega:** 20/11/2026, com o ponta a ponta `tools/ponta_a_ponta/fase3.py`
**Versões:** Eng ERP 1.5.0 e Eng ERP Financeiro 1.4.0

**Objetivo:** cada ficha do ERP abre na situação da coisa. A ficha mostra o que falta e o próximo passo. Os campos
ficam numa aba Dados ou atrás do botão Editar.

**Limites:** esta fase não muda regra de negócio, não muda o banco do ERP e não mexe na ligação com o Eng CRM.
Esta fase só acrescenta comandos de leitura.

## Molde de ficha

### F3-R01 — Cabeçalho da ficha

**Situação:** aceito

**Requisito:** o cabeçalho mostra o caminho, o código, o nome e a situação. O cabeçalho tem uma ação principal e um
menu de ações.

**Como fazer:**
1. Crie `app/src/lib/ui/ficha/CabecalhoFicha.svelte` para os dois programas usarem.
2. Receba o caminho como uma lista de pares (rótulo, endereço).
3. Mostre a situação com a etiqueta `Badge` e as cores da tela de cada coisa.
4. Mostre uma ação principal com a classe `btn-primario`.
5. Coloque as outras ações no menu de ações (`…`).
6. Use o cabeçalho nas fichas de cliente, projeto, orçamento, contrato e OS.

**Como conferir:** teste do front com o código `[F3-R01]` e o ponta a ponta `fase3.py`.

### F3-R02 — Barra de etapas

**Situação:** aceito

**Requisito:** a barra de etapas mostra as situações em ordem. A situação atual fica em destaque. Uma situação final
fora do caminho normal (recusado, cancelado) aparece no fim, em vermelho.

**Como fazer:**
1. Crie `app/src/lib/ui/ficha/BarraEtapas.svelte`.
2. Receba a lista das etapas e a etapa atual.
3. Escreva a ordem das etapas de cada coisa em `app/src/erp/etapas.ts`.
4. Use a barra no orçamento, no contrato, na OS e no projeto.

**Como conferir:** teste do front `[F3-R02]` para a ordem das etapas de cada coisa.

### F3-R03 — Histórico da ficha

**Situação:** aceito

**Requisito:** a ficha mostra as últimas 10 mudanças da coisa, com a data, a ação e quem fez. O histórico vem da
auditoria que o ERP já grava.

**Como fazer:**
1. Crie o comando `auditoria_de` com a entidade e o id.
2. Escreva o SQL só no repositório do módulo dono da tabela `auditoria`.
3. Traduza o nome de cada ação para uma frase curta (criar → "criado").
4. Crie `app/src/erp/ui/Historico.svelte` e mostre o histórico na coluna da direita da ficha.

**Como conferir:** teste do servidor `[F3-R03]` e o ponta a ponta `fase3.py`.

## Cliente

### F3-R04 — A ficha do cliente abre no Resumo

**Situação:** aceito

**Requisito:** a ficha do cliente abre na aba Resumo. O Resumo mostra os projetos abertos, o que há a receber e os
documentos que vencem. O cadastro novo continua a abrir direto no formulário.

**Como fazer:**
1. Mostre no cabeçalho o nome, o CNPJ, a cidade, o telefone e o e-mail.
2. Faça do telefone um link de WhatsApp (`https://wa.me/55…`).
3. Use "Novo projeto" como ação principal e "Novo orçamento" ao lado.
4. Mostre três números clicáveis: projetos abertos, a receber e documentos que vencem.
5. Crie as abas Resumo, Projetos, Orçamentos e contratos, OS, Documentos, Contatos e Dados.
6. Mova o formulário de hoje para a aba Dados, sem mudar os campos.

**Como conferir:** ponta a ponta `fase3.py` com o código `[F3-R04]`.

### F3-R05 — Aviso de cliente repetido

**Situação:** aceito

**Requisito:** o cadastro novo avisa quando já existe um cliente com o mesmo CNPJ ou o mesmo nome. O aviso tem o botão
"Abrir o que já existe". O aviso não impede o cadastro.

**Como fazer:**
1. Crie o comando `parceiro_parecidos` com o nome e o documento.
2. Compare o nome com `eng_norm` e o documento só com os números.
3. Chame o comando quando o usuário sai do campo do nome ou do CNPJ.
4. Mostre o aviso acima do botão Salvar.

**Como conferir:** teste do servidor `[F3-R05]` e ponta a ponta `fase3.py`.

## Projeto

### F3-R06 — O Resumo do projeto fica só de leitura

**Situação:** aceito

**Requisito:** o Resumo do projeto mostra o andamento, o prazo, as próximas etapas, o que falta e o resultado. Os
campos do projeto ficam na aba Dados.

**Como fazer:**
1. Mova `projetos/Ficha.svelte` para uma aba nova, Dados.
2. Mostre no Resumo o andamento do cronograma, a entrega prevista e o atraso.
3. Mostre as três próximas etapas do cronograma.
4. Mostre o que falta: documentos que os serviços pedem e parcelas vencidas.
5. Mostre o resultado do projeto (receita, despesa e margem).

**Como conferir:** ponta a ponta `fase3.py` com o código `[F3-R06]`.

## Orçamento, contrato e OS

### F3-R07 — O orçamento abre em leitura fora do rascunho

**Situação:** aceito

**Requisito:** o orçamento em rascunho abre para editar. O orçamento em outra situação abre só para ler. A ação para
mudar um orçamento enviado é "Nova revisão", que o servidor já tem.

**Como fazer:**
1. Desligue os campos quando a situação não é rascunho.
2. Mostre a barra de etapas com rascunho, enviado e aceito.
3. Use a ação principal da situação: Enviar, Registrar a resposta ou Fazer o contrato.
4. Coloque "Nova revisão" no menu de ações.

**Como conferir:** ponta a ponta `fase3.py` com o código `[F3-R07]`.

### F3-R08 — O contrato abre em leitura fora do rascunho

**Situação:** aceito

**Requisito:** o contrato em rascunho abre para editar. O contrato ativo abre só para ler. A mudança no contrato ativo
continua por aditivo.

**Como fazer:**
1. Desligue os campos quando a situação não é rascunho.
2. Mostre a barra de etapas com rascunho, ativo e encerrado.
3. Use "Ativar" como ação principal no rascunho.
4. Use "Fazer aditivo" como ação principal no contrato ativo.

**Como conferir:** ponta a ponta `fase3.py` com o código `[F3-R08]`.

### F3-R09 — A OS mostra primeiro o trabalho de campo

**Situação:** aceito

**Requisito:** a OS aberta mostra primeiro o checklist e as fotos. A OS concluída ou cancelada abre só para ler.

**Como fazer:**
1. Coloque o checklist e as fotos acima dos dados da OS.
2. Desligue os campos quando a OS está concluída ou cancelada.
3. Mostre a barra de etapas com aberta, em execução e concluída.

**Como conferir:** ponta a ponta `fase3.py` com o código `[F3-R09]`.

### F3-R10 — O caminho substitui a linha "ligar a um projeto"

**Situação:** aceito

**Requisito:** o caminho no alto mostra o cliente e o projeto do orçamento, do contrato e da OS. A ação "Mover para
outro projeto" fica no menu de ações.

**Como fazer:**
1. Tire a linha "Projeto: nenhum / ligar a um projeto" do alto das três fichas.
2. Monte o caminho com o cliente e o projeto, quando há projeto.
3. Abra a escolha do projeto pela ação "Mover para outro projeto".

**Como conferir:** ponta a ponta `fase3.py` com o código `[F3-R10]`.

## Financeiro 1.4

### F3-R11 — O Financeiro fica com seis abas

**Situação:** aceito

**Requisito:** o Financeiro tem as abas Resumo, A receber, A pagar, Conciliação, Cobrança e Relatórios. A aba
Relatórios junta Impostos, DRE e Contador.

**Como fazer:**
1. Crie a aba Relatórios com três abas internas: Impostos, DRE e Contador.
2. Mova as despesas fixas para dentro de A pagar, como uma aba interna.
3. Tire a aba Cadastros quando o ERP tem a página nova (F3-R12).

**Como conferir:** teste do front `[F3-R11]` para as abas e o ponta a ponta `fase3.py`.

### F3-R12 — Contas e plano de contas vão para a engrenagem

**Situação:** aceito

**Requisito:** as contas e caixa e o plano de contas ficam nas Configurações do ERP, no grupo Financeiro. O grupo só
aparece quando o complemento está ligado.

**Como fazer:**
1. Acrescente ao `montar` do complemento a escolha da página, com o valor `cadastros`.
2. Monte essa página nas Configurações do ERP, no grupo Financeiro.
3. Mostre o grupo Financeiro só quando o complemento está ligado.
4. Passe no contexto do ERP 1.5 o aviso `configuracoes: true`.
5. Mostre a aba Cadastros no complemento só quando o ERP não dá esse aviso.

**Como conferir:** ponta a ponta `fase3.py` com o código `[F3-R12]`.
