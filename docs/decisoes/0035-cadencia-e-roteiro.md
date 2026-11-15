# ADR 0035 — Cadência de vários toques e roteiro de ligação (2.32)

**Estado:** aceita (06/11/2026). Pilar A do documento "Eng como apoiador de vendas" (ADR 0029).

**Contexto.** Até a 2.31, depois do primeiro contato o Eng lembrava um follow-up só (4 dias, igual para todas as
campanhas), sempre como mensagem. A ligação não tinha roteiro nem registro rápido do resultado.

**Decisão.**

1. **Cadência por campanha** (`campanha.cadencia` JSONB, migração 0022): até seis toques, cada um com o dia depois do
   primeiro contato (1 a 90, crescentes) e o canal (e-mail, WhatsApp ou ligação; visita não). Padrão, também para as
   campanhas existentes: WhatsApp no dia 3, ligação no dia 7, e-mail no dia 14. Gravar é auditado.
2. **Agenda**: para o lead contatado que não respondeu, de campanha ativa, nos últimos 100 dias, a varredura cria a
   tarefa do toque mais recente que já chegou (`followup_lead` para e-mail e WhatsApp, com o canal no contexto para a
   mensagem; `ligar_lead` para ligação). Uma tarefa por toque (`cadencia:{lead}:{n}`). A tarefa de um toque fecha
   quando o lead responde ou quando a do toque seguinte nasce. O `followup_lead_dias` da configuração fica guardado,
   sem uso.
3. **Roteiro de ligação** (`lead_roteiro`): abertura montada (responsável, escritório, primeiro nome do decisor
   anotado ou do sócio da Receita, o gancho da campanha ou a primeira necessidade do Raio-X), por que ligar (gancho e
   até três necessidades com a norma), as perguntas do Raio-X, cinco objeções comuns de quem recebe a ligação com a
   resposta, e os cinco últimos eventos do lead.
4. **Resultado em um clique**: usa o registro de contato que já existe (canal ligação; não atendeu, pediu retorno com
   data, interessado, sem interesse, não ligar mais), que já move o lead e cria o retorno ou o "lead interessado"; a
   tarefa da agenda é concluída com o resultado.

**Consequências.** O ritmo de contato fica no Eng e muda por campanha; a ligação deixa de depender de memória. Fica
de fora: discar pelo computador e gravar a ligação (o botão "Ligar" abre o `tel:` do sistema).
