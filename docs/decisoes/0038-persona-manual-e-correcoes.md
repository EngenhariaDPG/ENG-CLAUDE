# ADR 0038 — Persona, manual de vendas e a IA aprendendo com as correções (2.36)

**Estado:** aceita (13/11/2026). Pedido do Denys (07/11/2026): "às vezes a IA cria uma mensagem para o cliente, mas eu
sei que aquela mensagem não deveria ser daquele tipo, e eu corrijo. Eu queria que a IA conseguisse aprender a partir
das minhas correções […] Eu queria que ela tivesse acesso também a um treinamento de vendas do século XXI: gatilhos de
vendas, gatilhos mentais, persona […] Uma coisa que falta na campanha é a persona do cliente."

**Decisão.**

1. **Persona** (`prospeccao::persona`, tabela `crm.persona`, migração 0025): nome, cargo, empresa, dores, ganhos,
   objeções ("objeção: resposta", uma por linha), como falar e canal preferido; criar, editar e arquivar auditados. A
   campanha guarda `persona_id` (`campanha_persona`, auditado; persona arquivada não liga). Na mensagem, a persona vai
   em texto no contexto da IA (`Persona::texto_para_ia`). No roteiro de ligação: o cargo na abertura quando não há
   decisor, as duas primeiras dores nos motivos, perguntas de situação pelas dores quando não há Raio-X e as objeções
   da persona antes das do padrão (sem resposta, usa a do padrão parecida).
2. **Manual de vendas** (`prospeccao::treino`): o padrão vem com o Eng (`treino/manual_padrao.md`: quem é a pessoa,
   dor → ganho, SPIN, gatilhos usados com honestidade — prova social, autoridade, reciprocidade, urgência e escassez
   só reais, compromisso pequeno, especificidade —, estrutura por canal, objeções e o que nunca fazer). Editável nas
   Configurações (parâmetro `manual_vendas`; vazio volta ao padrão). Vai nas instruções da IA por canal
   (`trecho_para`: SPIN e objeções só na ligação e na visita; até 6.000 letras, o contexto da IA local é curto).
3. **Correções** (`crm.mensagem_correcao`): a mensagem da IA ganha a marca `lead_mensagem.pela_ia`. Ao salvar uma
   mensagem que a IA escreveu e que ainda não tinha sido editada, guarda o antes e o depois (só se mudou de verdade:
   `vale_aprender` ignora espaço, pontuação e maiúscula); as edições seguintes da mesma mensagem trocam o "depois".
   Na mesma transação de salvar a mensagem, auditado. As 3 correções mais recentes do canal (as da mesma campanha
   primeiro) vão como exemplo no pedido à IA ("aprenda o estilo da versão corrigida; não copie nomes nem fatos de
   outra empresa"). Configurações → Treino da IA de vendas mostra o antes e o depois de cada uma; "Esquecer" arquiva
   (sai dos exemplos; nada é apagado).

**Consequências.** A IA não é treinada de verdade (os pesos do modelo não mudam): aprende pelo exemplo no pedido, o
que funciona com qualquer modelo local e deixa o engenheiro ver e desfazer o que ela "aprendeu". Mensagens feitas pelo
modelo do engenheiro, sem IA, não geram correção. O pedido cresce (manual + persona + até 3 exemplos, cada um cortado
em 700 letras): cabe no contexto padrão de 8.192 da IA local.
