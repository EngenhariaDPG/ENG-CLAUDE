# ADR 0031 — Entradas: o contato que chegou, tempo de resposta e números por canal (2.28)

**Estado:** aceita (06/11/2026). Fase 2 do Eng como apoiador de vendas (ADR 0029).

**Contexto.** A campanha de Google Ads para PMOC que o Denys planejou só se paga se quem chega for respondido em horas e
medido até a venda. Até a 2.27 o Eng tinha a origem "cliente procurou" na oportunidade e a tarefa de responder em 2
horas, mas o contato só existia depois que alguém criava a empresa e a oportunidade à mão; o formulário do site ficava
no e-mail, o WhatsApp no celular, e não havia tempo de resposta nem custo por canal.

**Decisão.**

1. **Tabela `crm.entrada`** (migração 0018): quando chegou, canal (site, WhatsApp, telefone, e-mail,
   Instagram/Facebook, Google, indicação, outro), anúncio/campanha, nome, empresa, CNPJ, telefone, e-mail, cidade, o que
   pediu e o serviço; situação (nova → respondida → oportunidade; descartada, que pode voltar), hora da primeira
   resposta, empresa e oportunidade ligadas. **`crm.custo_canal`**: quanto se gastou por canal (e anúncio) em cada mês.
2. **Formulário do site pelo e-mail.** Em Configurações → E-mail, o remetente do formulário (e, se quiser, um trecho
   do assunto). A leitura do IMAP que já existia (respostas) passa a baixar também esses e-mails e lê os rótulos comuns
   ("Nome:", "E-mail:", "Telefone/WhatsApp:", "Empresa:", "Cidade:", "Mensagem:", `utm_campaign`); o mesmo e-mail entra
   uma vez só (Message-ID). Sem rótulos conhecidos, guarda o texto inteiro. WhatsApp e telefone continuam sem automação
   (a regra do WhatsApp só com link continua): o contato é registrado à mão em "Registrar contato".
3. **Responder em 2 horas.** Todo contato novo ganha a tarefa `responder_entrada` (prioridade urgente) com a mensagem
   pronta (modelo `responder_entrada`; WhatsApp quando o telefone é celular). Concluir a tarefa marca o contato como
   respondido (reação a `TarefaConcluida`); a tarefa some sozinha quando o contato sai de "nova".
4. **Virar oportunidade.** Acha a empresa pelo CNPJ ou cadastra (origem do cadastro pelo canal; sem a cidade quando ela
   não é um município conhecido), guarda a pessoa como contato principal e cria a oportunidade com origem "cliente
   procurou" e o canal e o anúncio no detalhe. Se o contato já foi respondido, a resposta entra como atividade e a
   tarefa de "responder em 2 horas" da oportunidade se resolve sozinha.
5. **Números por canal** (tela Entradas, Alt+7): sem resposta (e há mais de 2 horas), quantos chegaram, % respondidos em
   até 2 horas, tempo médio, oportunidades, vendas, valor vendido, custo e custo por venda.

**Consequências.** O número da fase é o tempo até responder; o custo por venda mostra se o anúncio se paga. A
qualificação (fase 3) parte destes contatos.
