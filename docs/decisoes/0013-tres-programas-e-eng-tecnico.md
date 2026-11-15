# ADR 0013 — Três programas (Comercial, Técnico, Gestão) e o Eng Técnico com documentos (2.1)

**Estado:** aceita (15/10/2026). Etapa 1 (três programas) na 2.1.0; documentos na 2.2.0 (refeitos na 2.4, ADR 0014); equipamentos e
inspeções na 2.3.0.

**Contexto.** Na 2.0 a suíte ficou com 6 programas + Legacy, divididos pelos módulos do banco. Para um usuário só
isso fragmenta o uso (proposta no CRM → empresa no Base → janela nova). E o Eng cobre bem vender, controlar o vendido,
o dinheiro e os prazos, mas não a entrega técnica: não tem anexos, a ART só existe como categoria de despesa e não há
documentos técnicos por projeto. Conversa de 15/10/2026 com o Denys.

**Decisões do Denys.**

1. **Três programas**, divididos pelo fluxo de trabalho (a divisão por módulo continua no banco e no servidor):
   - **Eng Comercial** = Base (empresas, contatos, agenda, cadastros) + CRM + Prospecção.
   - **Eng Técnico** = Projetos + OS + Documentos (CDE) + Equipamentos.
   - **Eng Gestão** = Financeiro + Contratos + Prazos. **Sem emissão de nota fiscal** (fica externa).
   - O Painel vira a tela inicial do lançador. O Eng Legacy continua de reserva.
2. **Documentos com categorias abertas** (Eng Técnico):
   - O usuário cria as categorias (ex.: ART, Memorial de cálculo, Referência técnica). Um documento sempre pertence a
     uma categoria; o nome do arquivo não define nada.
   - Documento = categoria + título + número (ex.: nº da ART) + data + arquivo(s) PDF/imagem + revisões; ligado a
     projeto, OS, equipamento ou empresa.
   - Uma categoria pode ser **apagada só se nunca foi usada** (nenhum documento, nunca). Usada: só **arquivada**
     (some das listas de escolha, o histórico fica). Coerente com a regra "nada é apagado". (Aprovado.)
   - O Eng já vem com categorias de exemplo (ART, Memorial de cálculo, Laudo, Relatório fotográfico, Referência
     técnica), que o usuário edita ou arquiva. (Aprovado.)
3. **Fora por enquanto (externos):** NFS-e, app de campo. **WhatsApp:** continua só gerando o link com a mensagem.
4. **Ordem:** três programas → documentos → equipamentos e inspeções, com um instalador para testar ao fim de cada
   etapa. (Aprovado.)

**Propostas técnicas (a confirmar no plano).**
- Arquivos guardados em `%LOCALAPPDATA%\Eng\arquivos`, pelo conteúdo (hash) — o mesmo PDF não ocupa espaço duas vezes;
  o backup passa a incluir essa pasta (hoje é só o `pg_dump`).
- Novas áreas no banco: `documentos` (categoria, documento, revisão, arquivo, vínculo) e `equipamentos` (o `ativo` e o
  `tipo_equipamento` saem da `base`; entram as inspeções periódicas).
- Categoria pode pedir número e validade e pode ser marcada "exigida em projeto" (ex.: ART): o Eng avisa
  "projeto sem ART".
- Equipamento com periodicidade de inspeção por norma (PMOC mensal, NR-13, NR-35 anual…) e aviso "vence em N dias",
  que pode virar proposta de renovação no Eng Comercial.
- Instalador 2.1 = atualização: tira `EngBase/EngCRM/EngProjetos/EngFinanceiro/EngPrazos/EngPainel.exe` e os atalhos
  deles e põe `EngComercial/EngTecnico/EngGestao.exe`.

**Como ficou a etapa 1 (2.1.0).** `eng-protocolo::PROGRAMAS` = comercial, tecnico, gestao, legacy + `LANCADOR`;
`app/src/lib/programas.ts` diz as telas de cada um; o lançador (`Eng.exe`) passou a usar o mesmo frontend
(`eng-shell`, programa "lancador") com a grade de programas em cima do painel; todo programa tem "Painel" no menu,
que abre o lançador. `modulos.rs` diz em que programa ficam as telas de cada módulo. O instalador apaga os seis
`.exe` da 2.0 e os atalhos deles.

**Como ficou a etapa 3 (2.3.0).** Área `equipamentos` (migração 0005): `ativo` e `tipo_equipamento` mudaram de área
sem perder dados; `inspecao_anterior` guarda inspeção feita fora do Eng; a view `vencimento_inspecao` dá, por
equipamento e serviço com validade, a última inspeção (OS concluída ou registrada) e a próxima. A periodicidade é a
`validade_meses` do serviço no catálogo (não um cadastro novo de normas). A renovação vira oportunidade no funil com
origem "renovação", sem duplicar.

**Eng Legacy removido (2.3.0, pedido do Denys).** Não é mais reserva: `app/src-tauri` saiu do repositório, o instalador
apaga `EngLegacy.exe` e o atalho (`PROGRAMAS_ANTIGOS`). No navegador (`eng serve`) a interface usa o perfil "tudo"
(todas as telas numa janela), que não é um programa instalado.
