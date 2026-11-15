# ADR 0021 — Raio-X de oportunidades: notícias + catálogo + clientes e leads (2.12)

**Estado:** aceita (22/10/2026), implementada na 2.12.0 (não validada no Windows real; a coleta de notícias
foi testada aqui com o Google Notícias de verdade e um feed RSS local).

**Contexto.** O Denys: "sabe o Raio-X de clientes? Quero no painel um Raio-X de oportunidades de negócio; o LLM vai
ser alimentado com notícias e vai correlacionar com a carta de serviços cadastrada, com as informações dos clientes e
leads (inclusive os Raio-X dos leads)". O Raio-X de cliente (ADR 0012) olha uma empresa por vez; faltava olhar o
mundo de fora (obra nova, fábrica ampliando, caldeira instalada, fiscalização) e cruzar com quem o escritório já
conhece.

**Decisões.**

1. **Onde**: cartão no Painel (as 5 melhores novas) e a tela `/radar` no Eng Comercial (novas, aceitas, descartadas,
   notícias lidas, fontes e palavras). Tabelas no esquema do CRM (migração 0011): `radar_fonte`, `radar_noticia`,
   `radar_sugestao`. Código em `crates/core/src/radar.rs`.
2. **Notícias**: RSS/Atom. As buscas automáticas saem do próprio Eng — fontes cadastradas primeiro, depois os
   principais clientes (nome sem "Ltda", com a cidade do cliente), depois as palavras dos temas do Raio-X cujos serviços estão no catálogo, na
   cidade e no estado do escritório, mais "investimento"/"nova fábrica"/"ampliação" na região — e vão ao Google Notícias (RSS, últimos 30 dias). O engenheiro pode incluir
   feeds RSS (jornal da região, sindicato, diário oficial) e buscas próprias. Máximo de 40 buscas por rodada; notícia
   repetida (mesmo endereço ou mesmo título) não entra; mais de 45 dias, também não.
3. **Correlação em duas camadas**:
   - **Regras** (sempre): temas pelas palavras (os mesmos temas do Raio-X de cliente; palavra comum como "obra",
     "frota" ou "telhado" sozinha só vale se a notícia cita um cliente ou lead), sinais de negócio (investimento:
     nova fábrica, ampliação, edital; risco: incêndio, interdição, fiscalização), cliente ou lead citado (o nome só
     vale com a cidade dele na notícia, ou o nome inteiro numa notícia de engenharia que não fala de outro município —
     "Horizonte" de Belo Horizonte e o "Hospital São Lucas" de outro estado não contam), cidade da região, serviço do
     catálogo. Sugestão só com assunto (tema forte, ou sinal/tema comum com cliente citado) e perto (cliente/lead
     citado ou cidade da região), e aderência ≥ 45. Calibrado com 439 notícias reais do Google Notícias (Juiz de Fora,
     22/10/2026): 7 sugestões, todas pertinentes; antes da calibragem eram 48, a maioria vagas de emprego e homônimos.
   - **IA local** (quando instalada): nas 12 notícias mais promissoras da rodada, o modelo recebe o catálogo, a notícia
     e os clientes/leads relacionados com o resumo do Raio-X de cada um, e responde em JSON com esquema fechado
     (serviço só do catálogo, "quem" só dos candidatos). Se a IA diz que não é oportunidade, vale a resposta dela.
4. **Dos dados do Eng**, sem notícia: serviço relacionado (catálogo) ao que o cliente já contratou e ainda não foi
   oferecido, lead com Raio-X ≥ 75% ainda sem contato, cliente parado há mais de um ano.
5. **Decisão é do engenheiro**: aceitar vira **oportunidade** no funil (origem "Raio-X de oportunidades", com nota no
   histórico) ou **tarefa** na agenda; lead não vira oportunidade direto (converta antes). **Descartar** pede um
   motivo rápido e ensina: cada descarte tira 5 pontos do tema nas próximas, cada aceite dá 5. Nada se repete (chave
   única por notícia/regra). Aceitar e descartar auditam; notícias e sugestões novas são dados gerados pelo Eng (não
   auditados, como a fila de pesquisa).
6. **Quando roda**: o Eng Servidor roda a cada 6 horas (na mesma volta dos fluxos); "Atualizar" no painel ou na tela
   roda na hora.

**Consequências.** Primeira função do Eng que busca na internet sem pedido do usuário: só leitura de feeds públicos,
sem enviar dados dos clientes para fora (os nomes vão na busca do Google Notícias; a análise com IA é local). Sem
internet, as sugestões dos dados do Eng continuam aparecendo.
