# ADR 0006 — Agenda, base sólida e sistema de vendas (Eng 1.3)

**Contexto.** O Eng passa a ser "o resto da operação" do escritório de engenharia autônomo: o engenheiro faz a
engenharia, o Eng faz ou lembra todo o resto. O plano de evolução (marcos 0, 1 e 2) foi implementado nesta versão.
WhatsApp automático, emissão de NFS-e, PostgreSQL, operação por agente e recursos de campo ficaram para depois.

**Decisões.**
- **Manual primeiro, IA depois.** Nada pode depender só do LLM. Cada recurso existe à mão nos mesmos campos
  (pesquisa do lead, mensagens, motivos, hipóteses, evidências); quando a IA preencher, grava `origem = 'ia'` e o
  engenheiro edita. Campanha sem IA usa a nota pelos dados da Receita e os modelos de mensagem do engenheiro; a fila
  nunca para por falta de IA.
- **Nada cai no chão → tarefas com chave única.** O que o software não faz vira `tarefa` com data. As automáticas
  nascem de uma varredura idempotente (`chave_unica` por origem e passo, ex.: `followup:<proposta>:7`) que roda no
  supervisor (a cada 30 min), ao abrir a agenda e no `eng agenda varrer`. Regras de fechamento automático por tipo
  (proposta respondida, ART anotada, título pago…) evitam lista de pendências falsas. Passos já vencidos geram só o mais
  recente, para a primeira varredura de um banco antigo não inundar a agenda.
- **Dias úteis no próprio Eng.** Feriados nacionais calculados (Páscoa por Meeus/Jones/Butcher, carnaval, Sexta-feira
  Santa, Corpus Christi, fixos e Consciência Negra desde 2024) + tabela `feriado` para os locais. O planejador
  empurra tarefas não urgentes quando o dia passa do limite configurado.
- **Origem comercial obrigatória** na API (`op_criar` falha sem ela). A CLI usa `outro` como padrão; a conversão de
  lead grava `campanha` + `campanha_id` + `hipotese_id`. Sem origem não dá para saber qual canal vende.
- **Hipótese = serviço × segmento × motivos.** Força do motivo vem do tipo (obrigação fiscalizada 5 … "seria bom" 1)
  e cai para no máximo 2 sem referência; taxa esperada por força (3/2/1/0,5/0,2%, configurável) até existir a taxa
  real do piloto; confiança = 20 + evidências (vendas próprias contam até +30), 0–100;
  prioridade = tamanho × taxa × ticket × confiança/100. Os números e a explicação aparecem na tela.
- **Piloto é uma campanha** com `piloto = TRUE`, amostra sorteada (`ORDER BY RAND() LIMIT n`) entre empresas com
  contato, metas e prazo. O placar sai dos leads (contatado/respondeu/resultado) e das oportunidades com
  `campanha_id`. A sugestão é só sugestão: o engenheiro decide; escalar cria a campanha completa sem quem já foi
  abordado e grava a taxa real e uma evidência na hipótese.
- **Previsão simples e explicável**: garantido (títulos a receber) + provável (renovações que vencem × 70%) + funil
  (chance do estágio, ajustada pela taxa histórica quando houver 10+ oportunidades fechadas, na data provável de
  fechamento). Meta reversa com padrões declarados (proposta → venda 30%, conversa → proposta 50%, resposta 10%) até
  haver histórico.
- **Base sólida.** Backup diário automático sem as tabelas da Receita (re-baixáveis), rodízio 14 diários + 1 mensal;
  atualização por manifesto com SHA-256 (nada é instalado se não conferir) e backup antes; pacote de diagnóstico sem
  senhas e sem dados de clientes; supervisor que religa a fila. `tarefa.rs` virou `progresso.rs` (`Trabalho`) para
  liberar o nome "tarefa" para a agenda.

**Consequências.** Três migrations novas (0005–0007) aplicadas sozinhas sobre bancos da 1.0. Endereço de atualização
começa vazio (sem servidor público ainda): o recurso fica pronto e é ligado em Configurações → Atualização.
