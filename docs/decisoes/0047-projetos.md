# ADR 0047 — Projetos no Eng ERP 1.2 (cliente → projeto → tudo dentro)

**Situação:** aceita (2026-11-16). Pedido do Denys: "eu precisava de uma organização assim, cliente → projeto /
serviço, e lá dentro ter tudo, a parte financeira desse projeto, os documentos dele, as OS, os prazos e datas e todo o
resto do ERP". Escolhas dele: projeto como cadastro novo, **cronograma completo** (com Gantt e dependências) e
financeiro com **receitas e despesas** do projeto (Financeiro 1.3).

## Decisão

1. **Módulo novo `projeto`** (crate `eng-erp-projetos`, migração `0008_projetos.sql`, schema `projeto`, tabelas
   `projeto` e `ligacao`, comandos `projeto_*`). O projeto é do cliente (`parceiro_id`), com ficha, situação (com o
   motivo de pausar e cancelar e a data da entrega ao concluir) e o cronograma numa lista JSONB (como o checklist da OS).
2. **Ligar em vez de mudar os outros módulos.** Orçamento, contrato e OS não ganharam coluna: a tabela
   `projeto.ligacao` guarda o que foi ligado à mão e a vista `projeto.membro` deriva o resto (todas as revisões do
   orçamento ligado, o contrato desse orçamento, as OS do contrato ou do orçamento). Cada item fica em um projeto só
   (índice único da ligação que vale + conferência pela vista); o item precisa ser do mesmo cliente. Desligar marca a
   data; nada se apaga. Documentos ganharam o alvo `projeto` e o filtro "tudo do projeto" lendo a vista (sem depender
   da crate de projetos).
3. **O cronograma é só conta** (`cronograma.rs`, sem banco): números de dia no calendário (úteis: segunda a sexta;
   corridos), fim exclusivo por dentro (o marco termina no dia em que começa e fica no último dia da anterior), ida em
   ordem topológica (dependência em círculo é recusada com o nome da etapa), volta para a folga total e o caminho
   crítico, datas reais mandam (começou/terminou), grupos pelo recuo (sem dependência própria; datas e % das de
   dentro), linha de base guardada por etapa e desvio em dias. `projeto_calcular` faz a conta sem gravar para a tela.
   Feriados e calendário por recurso ficam para o Eng Projetos.
4. **Financeiro do projeto no núcleo** (`resultado_projeto`): contratado = parcelas dos contratos ativos + valor a
   faturar das OS fora de contrato + receitas lançadas no projeto; custo = custo das OS + despesas lançadas; com o
   complemento ligado, `fin_projeto` (Financeiro 1.3) devolve os títulos lançados no projeto (`titulo.projeto_id`,
   migração 3 do complemento) e os das origens dele (as chaves das parcelas e OS que o ERP manda). O complemento
   guarda o id e o nome do projeto (não lê o ERP).
5. **Telas:** Projetos (menu próprio), o projeto com abas, o quadro na ficha do cliente, o projeto no orçamento, contrato
   e OS, card no Início; Prumo `listar_projetos`, `ver_projeto`, `projetos_atrasados`.

## Fora (por enquanto)

Feriados, recursos com carga e nivelamento, custo por etapa, arrastar as barras no Gantt, exportar para o MS Project
(.mpp/.xml) e o Eng Projetos (o terceiro programa) — a ideia é ele abrir este mesmo cronograma.
