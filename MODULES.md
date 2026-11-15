# Módulos

Mapa do código. Desde a 2.22 (ADR 0025) o Eng é **só o Eng Comercial** (o `Eng.exe`, com o painel do dia na primeira
tela) e o Eng Servidor. Desde a 2.17 (etapa 5 da ADR 0022) **cada módulo é um crate** (`crates/<módulo>`), e o
`eng-core` (`crates/core`) é a camada que junta todos no Eng Servidor: estado do programa, comandos que precisam do
`App`, tarefas de fundo, reações aos eventos, visões e a varredura da agenda. Dentro de cada crate cada módulo é
`modelo` / `repositorio` / serviço (o SQL de uma tabela só no repositório do dono; repositório grande vira a pasta
`repositorio/`) e os comandos de um módulo moram em `crates/<módulo>/src/comandos/`. Os crates só dependem dos de
baixo (o Cargo recusa ciclo):

```
eng-protocolo → eng-plataforma → eng-sistema → eng-base → eng-crm → eng-prospeccao;   eng-assistente (só sistema)
  → eng-core (junta tudo) → eng-servidor, eng-cli, apps/servidor, apps/comercial (via eng-shell)
```

**Eng ERP (ADR 0040).** Outro produto no mesmo repositório, em `erp/`: `eng-erp-cadastro` (empresa, clientes,
fornecedores, custo da hora), `eng-erp-catalogo` (serviços com checklist e composição de custo), `eng-erp-orcamento` (orçamento, proposta, aceite), `eng-erp-contrato` (contrato, parcelas previstas, aditivo, reajuste, renovação), `eng-erp-os` (ordens de serviço, cronograma do recorrente, relatório), `eng-erp-integracao` (a conversa com o Eng CRM, ADR 0043: carga, caixa de entrada, avisos de volta, importação do Eng Gestão), `eng-erp-complemento` (contrato com os complementos, ADR 0041), o complemento `eng-erp-financeiro` (em `erp/complementos/financeiro`) e
`eng-erp-nucleo` (o `App` do ERP, migrações em `erp/migrations`, registro em `erp/crates/nucleo/src/modulos.rs`), mais
`eng-erp-servidor` (`eng-erp serve`) e `erp/apps/desktop` (`EngERP.exe`). Usam a mesma base (`eng-plataforma`,
`eng-sistema`) e nada do CRM ou da prospecção. Mapa e regras em `erp/LEIA-ME.md`.

A separação por módulo também está no banco (um *schema* por módulo) e no registro `crates/sistema/src/modulos.rs`,
que é a fonte da verdade de tabelas e comandos. As telas de cada módulo ficam em `app/src/modulos/<módulo>/` (com a
tabela de rotas `rotas.ts`). "Dono" = único módulo que grava na tabela.

| Módulo (área no banco) | Crate e arquivos | Tabelas (dono) | Usa de outros |
| --- | --- | --- | --- |
| **Cadastros e agenda** (`base`) | `eng-base` (`crates/base`): `empresa/` (empresa, contato), `cadastros/` (setores, CNAE, municípios), `calendario.rs`, `contato.rs` (telefones e e-mails), `cnpj.rs`, `importar.rs`, `escritorio/`, `agenda/`; no núcleo: `busca/`, `varredura/` (tarefas automáticas) | empresa, contato, setor, setor_cnae, cnae, municipio, feriado, escritorio, tarefa, modelo_tarefa | — |
| **CRM** (`crm`) | `eng-crm` (`crates/crm`): `crm/` (oportunidade, atividade, funil), `proposta/` (documento, revisões, aceite, modelos, impressão, opções lado a lado, checklist de início), `precificacao.rs`, `catalogo/` (com `temas.rs`: o vocabulário de necessidades que cada serviço atende; `nr4.rs`: grau de risco do Anexo I da NR-4; `exigencias.rs`: a tabela de obrigações), `carteira/` (o que foi vendido, entrega, vencimento, renovação e pós-venda; reage a `OportunidadeGanha`), `entrada/` (o contato que chegou, tempo de resposta, números e custo por canal; reage a `TarefaConcluida`), `qualificacao/` (ficha, nota, roteiro da visita, objeções), `parceiro/` (quem indica e os números das indicações), `integracao/` (a conversa com o Eng ERP, ADR 0039 e 0043: avisos lidos da auditoria, fotos, "Orçar no ERP", o Eng Gestão só leitura para o ERP importar, avisos do ERP aplicados na carteira, na agenda e no funil; contrato v1 em `eng_protocolo::integracao_v1`) | erp_aviso, oportunidade, atividade, proposta, proposta_item, modelo_proposta, servico_catalogo, carteira_item, entrada, custo_canal, qualificacao, parceiro, servico_pacote, servico_relacionado, exigencia_cnae, servico_motivo, motivo_compra, segmento, hipotese, hipotese_motivo, evidencia, meta_comercial | Base; Plataforma (cofre: comprovante do aceite; a integração lê a auditoria) |
| **Prospecção** (área `crm`) | `eng-prospeccao` (`crates/prospeccao`): `campanha/` (dona de campanha, campanha_lead, lead_evento, lead_fonte, lead_mensagem, nao_contatar; `Leads` é a API de gravação do lead; `cadencia.rs` os toques depois do primeiro contato), `roteiro.rs` (o roteiro de ligação: lê campanha, Raio-X e validação), `fila/`, `receita/` (receita_*), `publico/`, `persona/` (para quem a campanha fala), `treino/` (manual de vendas e correções das mensagens, ADR 0038), `pesquisa/` (busca, sites; `google.rs` os primeiros resultados e o Google Maps lidos da página), `validacao/` (lead_contato), `raio_x/` (raio_x: o dossiê, ADR 0026), `dossie/` (fontes públicas do dossiê: Google Maps, CNES, autocompletar, licitações do PNCP, BNDES, Diário de Justiça, redes sociais com login, links; `dossie/bases/` importa PGFN, SIF e Semad; dona de cnes_estabelecimento, base_publica, pgfn_divida, sif_estabelecimento, semad_licenca), `radar/` (radar_*; Raio-X de oportunidades), `editais/` (edital: editais abertos do PNCP), `mercado_ia.rs`, `email/` (email_envio, email_recebido), `mensagens/`, `vendas/` (motivos, segmentos, hipóteses, metas; `canais/` os números por canal) | campanha, campanha_lead, lead_*, nao_contatar, raio_x, cnes_estabelecimento, base_publica, pgfn_divida, sif_estabelecimento, semad_licenca, radar_fonte, radar_noticia, radar_sugestao, edital, receita_*, email_envio, email_recebido | Base, CRM (catálogo, oportunidade ao converter) |
| **Prumo** (assistente) | `eng-assistente` (`crates/assistente`): `assistente/` (ferramentas → comandos); conversa no núcleo em `api/prumo.rs` | — | todos, sempre por `App::chamar` |
| **Painel** | `painel.rs` no núcleo (só leitura): agenda, funil, e-mails de clientes | — | todos (só leitura) |
| **Eng Servidor** | `crates/servidor`, `apps/servidor`; roda o núcleo inteiro (`App`, tarefas de fundo em `crates/core/src/tarefas/`) | — | todos |
| **Plataforma** (`plataforma`) | crate `eng-plataforma` (`crates/plataforma`: erro, banco, estado, texto, tempo, campos, comando, tarefa, evento, dinheiro — ADR 0022) e `eng-sistema` (`crates/sistema`): `db.rs` (conexão e migrações), `config.rs`, `disco.rs`, `servidor_postgres.rs`, `processo_restrito.rs` (Windows), `modulos.rs`, `ia/` (IA local), `navegador.rs`, `componentes.rs`, `arquivos/` (cofre e o registro no banco), `manutencao.rs` | auditoria, sequencia, parametro, pesquisa_uso, arquivo | — |

**Descontinuados (ADR 0025).** Projetos e OS (`projetos`), Financeiro e contratos (`financeiro`), Prazos (`prazos`),
Documentos (`documentos`), Equipamentos (`equipamentos`), Eng Campo (`campo`) e Eng Fluxos (`automacao`) não têm mais
código; as tabelas e os dados continuam no banco, cada uma na área de quem era dona (`DESCONTINUADOS` em
`modulos.rs`). O código deles está no Git até a 2.21.

## Contratos que já existem

- `App::chamar(cmd, args) -> Result<Value, Erro>`; erro serializado como `{ tipo, mensagem, campo? }` (`eng_plataforma::erro`).
- `db::auditar(tx, entidade, id, acao, antigo, novo)`, `db::proximo_codigo(tx, tipo)`: toda escrita usa.
- `agenda::criar_tx(tx, NovaTarefa)`: como qualquer módulo põe algo na agenda (chave única evita repetição).

## Como os módulos conversam

- Um crate chama direto o crate de baixo (mesmo processo, mesma transação): a conversão do lead (`eng-prospeccao`)
  cria a empresa (`eng-base`) e a oportunidade (`eng-crm`).
- No sentido contrário, o de baixo **avisa um evento** (`eng_plataforma::evento`) e o de cima reage, na mesma
  transação; quem reage a quê está em `crates/core/src/reacoes/` (ex.: tarefa concluída → vira atividade no CRM; lead
  convertido → o Raio-X passa para a empresa).
- O que junta vários módulos só para mostrar mora no núcleo: `visoes/` (ficha da empresa), `painel.rs`, `busca/`.
