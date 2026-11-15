# ADR 0033 — Parceiros que indicam e editais abertos do PNCP (2.30)

**Estado:** aceita (06/11/2026). Fase 4 do Eng como apoiador de vendas (ADR 0029).

**Contexto.** Os canais de mais prazo do documento de estratégia: indicação e parceria (comunidade de instaladores de
ar-condicionado, locadoras, contadores, técnicos de segurança) e licitações. Até a 2.29 a indicação era só a origem
"indicação" com um texto livre, sem saber quem indica mais nem quanto vendeu; os editais abertos ficavam no Radar de
Licitações, um programa à parte. O Denys ainda não decidiu juntar o Radar ao Eng; aqui entra só a busca de editais
abertos, sem o resto do Radar (análise de edital, documentos, lances).

**Decisão.**

1. **Parceiros** (`crm.parceiro`, migração 0020): nome, tipo (instalador, locadora, contador, técnico de segurança,
   arquiteto/engenheiro, construtora, cliente, Sebrae/associação, outro), contato, telefone, e-mail, cidade, comissão
   combinada (0 a 50% do vendido) e observações; arquivar, nunca apagar; auditado.
2. **A oportunidade guarda o parceiro** (`oportunidade.parceiro_id`), escolhido quando a origem é "indicação" ou
   "parceiro". A tela Parceiros soma por parceiro: indicações, abertas, vendas, valor vendido, comissão pelo % e a
   última indicação.
3. **Agradecer**: a varredura cria a tarefa `agradecer_parceiro` para cada venda indicada ganha nos últimos 30 dias,
   com a mensagem pronta para o parceiro (WhatsApp ou e-mail dele, não da empresa da venda).
4. **Editais abertos** (`crm.edital`): a consulta pública de contratações com proposta aberta do PNCP
   (`/api/consulta/v1/contratacoes/proposta`, sem chave), por UF e modalidade, com propostas até N dias. Os editais cujo
   objeto contém alguma das palavras (sem acento) ficam guardados; a busca roda em segundo plano, quatro páginas por
   vez (o PNCP leva vários segundos por página: 2.821 editais de MG em pregão, dispensa e concorrência eletrônica em
   cerca de 2 minutos). A configuração (UFs, modalidades, palavras, dias) fica nos parâmetros do banco. Buscar de novo
   atualiza objeto, valor e prazo, mas não mexe na decisão.
5. **Interesse** cadastra o órgão (pelo CNPJ, ou novo) e cria a oportunidade com a origem nova `licitacao` ("Licitação"),
   o valor estimado do edital (ou o seu) e o próximo passo 3 dias antes de encerrar as propostas. **Descartar** guarda
   o motivo e pode ser desfeito.

**Consequências.** As quatro fases do documento estão no Eng; a gestão por canal tem os números de cada fase (renovação
na Carteira, tempo de resposta e custo em Entradas, nota e objeções na qualificação, indicações em Parceiros, editais
com interesse em Licitações). O Radar de Licitações separado continua como está até o Denys decidir.
