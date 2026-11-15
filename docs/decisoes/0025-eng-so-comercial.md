# ADR 0025 — O Eng fica só com o Comercial (2.22)

**Estado:** aceita (05/11/2026). Substitui, no que conflita, as ADRs 0013 (três programas), 0014 (projeto como pasta),
0015 (horas e campo), 0018 (Eng Project), 0019 (Eng BI), 0020 (Eng Fluxos) e 0024 (projeto e contrato só de venda
fechada).

**Contexto.** O Denys (05/11/2026), no meio da etapa 7 da arquitetura 3.0: "vamos abandonar o resto do projeto por
hora, vamos focar os esforços somente no Eng Comercial" e, em seguida, "na verdade é descontinuar mesmo, remover o
resto e deixar somente o módulo comercial; no momento estou usando o AFFiNE para a parte do técnico e o módulo de
gestão não vai ter uso". Perguntado, decidiu:

1. **Fica** o Eng Comercial (cadastros e agenda, CRM, prospecção) **e o Prumo** (assistente de IA). Saem o Eng Técnico
   (projetos, OS, documentos, equipamentos, GRD, horas, Eng Campo), o Eng Gestão (contas, contratos, futuro,
   obrigações), o Eng Fluxos, o Eng Project, o Eng BI e o lançador.
2. **Os dados ficam no banco.** O código sai; as tabelas e os dados dos módulos que saíram continuam intactos, sem uso
   (dá para voltar atrás). Nada é apagado.
3. **O aceite da proposta só fecha a venda:** proposta aceita, oportunidade ganha pelo valor fechado, com canal, quem
   aceitou, referência e comprovante. Não nasce projeto, fase, OS, parcela nem título.
4. **O atalho "Eng" abre direto o Comercial:** o lançador sai e o painel do dia vira a primeira tela do Comercial
   (agenda, funil e e-mails de clientes).

**Decisão.**

- Saem os crates `eng-projetos`, `eng-campo`, `eng-documentos`, `eng-equipamentos`, `eng-financeiro`,
  `eng-contratos`, `eng-automacao`, `engp-core`, `engp-io` e `bi-engine`; os programas `apps/lancador`, `tecnico`,
  `gestao`, `fluxos`, `project` e `bi`; o app Android (`android/`) e a porta do Eng Campo no servidor.
- O programa `apps/comercial` passa a gerar o **`Eng.exe`** (mesmo nome que o atalho, o registro e a desinstalação
  sempre usaram — ADR 0011). `eng-protocolo::PROGRAMAS` tem só o Comercial; `PROGRAMAS_ANTIGOS` ganha
  `EngComercial`, `EngTecnico`, `EngGestao`, `EngProject`, `EngFluxos` e `EngBI`, que o instalador apaga (com os
  atalhos e a pasta `campo`).
- `eng-sistema::modulos`: `MODULOS` só com Base, CRM, Painel e Plataforma; os que saíram ficam em
  `DESCONTINUADOS` (donos das tabelas, sem comandos). O `search_path` continua com todas as áreas, porque o histórico
  ainda as lê (atividade ligada a um projeto antigo).
- O cofre de arquivos (tabela `arquivo`) segue em uso pelo comprovante do aceite e passa da área dos Documentos para a
  da plataforma (migração `0013_arquivo_na_plataforma.sql`, um `ALTER TABLE … SET SCHEMA`; as chaves estrangeiras
  seguem a tabela). O registro fica em `eng_sistema::arquivos::Arquivos`.
- O que dependia dos dados que saíram foi refeito com dados do Comercial: o Raio-X de oportunidades acha "cliente
  parado" e "serviço relacionado" pelas oportunidades ganhas (não pelos projetos); a previsão de vendas é só o funil
  (contas a receber e renovações eram do Gestão e do Técnico). A varredura da agenda deixa de gerar ART, nota fiscal,
  cobrança, renovação, pedido de indicação, próximo serviço, contratos e obrigações; as tarefas desses tipos que já
  estavam na agenda ficam lá, para o Denys concluir ou descartar.
- Saem também as "listas simples" de cadastro (tipos de equipamento e categorias de conta), que só serviam aos módulos
  que saíram. O catálogo de serviços continua guardando checklist, documentos, ART e validade (o dado não se perde),
  mas a tela não mostra mais.

**Consequências.** Um programa só, com o mesmo instalador e a mesma identidade. O Eng fica bem menor (cerca de metade
do código e dos testes). Voltar a ter Técnico ou Gestão no futuro é possível pelo histórico do Git (até a 2.21) e pelos
dados, que continuam no banco; seria uma decisão nova.
