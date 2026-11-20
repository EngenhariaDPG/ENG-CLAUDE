# Contrato de integração Eng CRM ↔ Eng ERP — versão 1

Este documento é a referência dos dois lados (ADR 0039 e 0043). O Eng CRM é o antigo Eng Comercial (mesmo programa,
nome novo na 2.38). Os tipos estão em `crates/protocolo/src/integracao_v1.rs` (os dois programas usam o mesmo
arquivo: um campo trocado num lado é erro de compilação no outro). Testes: `integracao_com_o_erp` e
`integracao_com_o_erp_proposta_no_erp` (`crates/core/src/testes_integracao.rs`) simulam o ERP; `erp/crates/nucleo/tests/crm.rs`
simula o Eng CRM pela rede.

Na 2.38/0.7 entraram, sem quebrar o v1 (campos e tipos novos são opcionais): o aviso `orcar`, o aviso de volta
`proposta`, o `GET /legado` e a competência da parcela no Financeiro.

## Conexão

- No Eng CRM: **Configurações → Integração com o Eng ERP** → "Abrir a porta para o Eng ERP". A tela mostra o
  endereço (`http://<computador>:8794`) e a **chave**.
- Todo pedido leva o cabeçalho `Authorization: Bearer <chave>`. Sem a chave certa (ou com a porta desligada):
  `401`.
- JSON em UTF-8. Datas `AAAA-MM-DD`; data e hora `AAAA-MM-DDTHH:MM:SS(.mmm)` (hora local do escritório). Valores em
  dinheiro como texto decimal (`"1500.00"`).
- Erros: `{ "codigo": "...", "mensagem": "..." }` com 400 (JSON fora do contrato), 404, 422 (regra) ou 503 (banco
  fora do ar).
- Versões: o que quebra o ERP vira `/integracao/v2`; campo novo opcional não quebra (ignore campos que não conhece).

## Eng CRM → ERP

### 1. Primeira vez (carga inicial)

1. `GET /integracao/v1/info` → `{ produto, versao, contrato: "1", escritorio, cnpj, ultimo_seq }`. **Guarde
   `ultimo_seq`**: depois da carga, os avisos começam dali.
2. `GET /integracao/v1/clientes?depois_id=0&limite=200` → lista de `ClienteV1`. Repita com `depois_id` = o maior
   `id_eng` recebido até vir vazia.
3. `GET /integracao/v1/servicos` → o catálogo (`ServicoV1`).
4. `GET /integracao/v1/vendas?desde=AAAA-MM-DD` → as vendas fechadas desde a data (`VendaV1`; padrão: 1 ano).

O ERP 0.7 não usa o `GET /vendas`: depois da carga ele lê os avisos **desde o começo** (`depois=0`), para não
perder o que foi vendido ou pedido antes de ligar o ERP, e deixa de fora venda, perda e `orcar` de mais de 30 dias
antes da primeira conversa (`sincronia::antigo_demais`). Cadastro (cliente, serviço) sempre entra.

### 2. Depois (avisos)

`GET /integracao/v1/eventos?depois=<seq>&limite=200` → `{ eventos: [EventoV1], ate_seq, mais }`.

- Cada evento: `{ seq, tipo, ocorrido_em, id_eng, dados }`. `dados` é o **estado atual** (grave por cima; receber o
  mesmo aviso duas vezes não faz mal). `dados` vazio = o registro não existe mais.
- Tipos: `cliente` (`ClienteV1`), `servico` (`ServicoV1`), `venda` (`VendaV1`: oportunidade ganha com a proposta
  aceita, itens e aceite — abra contrato/OS a partir dela), `oportunidade_perdida` (`PerdaV1`) e, desde a 2.38,
  `orcar` (`OportunidadeV1`: o engenheiro clicou "Orçar no ERP" na oportunidade; o orçamento é feito no ERP).
- Na próxima busca use `depois = ate_seq` (não o `seq` do último evento: mudanças que não interessam ao ERP são
  puladas). Com `mais: true`, busque de novo logo.
- Mudanças com menos de 3 segundos ainda não aparecem (uma transação aberta não pula a fila).
- Sugestão: buscar a cada 1 minuto com o ERP aberto.
- `POST /integracao/v1/confirmar` `{ "ate": <ate_seq> }` → a tela do Eng CRM mostra o que falta o ERP buscar.

Exemplo de `venda`:

```json
{
  "seq": 1842, "tipo": "venda", "ocorrido_em": "2026-11-13T10:02:11.120", "id_eng": 57,
  "dados": {
    "oportunidade_id_eng": 57, "oportunidade_codigo": "OP-2026-0057", "titulo": "PMOC da fábrica",
    "cliente": { "id_eng": 12, "codigo": "EMP-0012", "cnpj": "22333444000181", "razao_social": "Laticínio Serra Ltda",
                 "cidade": "Juiz de Fora", "uf": "MG", "cliente": true, "fornecedor": false, "arquivado": false,
                 "contatos": [ { "id_eng": 30, "nome": "Maria Souza", "cargo": "Gerente de manutenção", "principal": true } ] },
    "valor": "1500.00", "fechada_em": "2026-11-13T10:02:11.000",
    "proposta_codigo": "PR-2026-0031", "proposta_revisao": 1,
    "condicoes_pagamento": "30 dias", "prazo_execucao": "10 dias úteis",
    "itens": [ { "servico_id_eng": 4, "servico_nome": "PMOC", "descricao": "PMOC — 12 meses", "quantidade": "1.000",
                 "valor_unitario": "1500.00", "subtotal": "1500.00", "recorrente": true, "validade_meses": 12 } ],
    "aceite": { "em": "2026-11-13", "por": "Maria Souza", "canal": "whatsapp", "referencia": null, "obs": null }
  }
}
```

`OportunidadeV1` (aviso `orcar`): `oportunidade_id_eng, oportunidade_codigo, titulo, cliente (ClienteV1),
servico_id_eng, servico_nome, valor_estimado, pedido (as notas da oportunidade), pedido_em`.

### 3. O Eng Gestão antigo (uma vez)

`GET /integracao/v1/legado` → `{ contratos: [ContratoLegadoV1], titulos: [TituloLegadoV1], clientes: [ClienteV1] }`:
os contratos e as contas do antigo Eng Gestão, que ficaram guardados (só leitura) no banco do Eng CRM. O ERP importa
os contratos ativos que ainda não acabaram como rascunho a partir do mês que vem e as contas em aberto no Financeiro;
cada coisa importada fica ligada à de origem (importar de novo não repete).

## ERP → Eng CRM

`POST /integracao/v1/avisos` com uma lista (ou `{ "avisos": [...] }`), até 500 por pedido:

```json
[{ "id": "os-1029", "tipo": "os", "ocorrido_em": "2026-11-20T16:40:00",
   "dados": { "id_erp": "1029", "numero": "OS-1029", "cliente_id_eng": 12, "oportunidade_id_eng": 57,
              "status": "concluida", "concluida_em": "2026-11-20" } }]
```

- `id`: único no ERP (até 80 letras). O mesmo `id` de novo é ignorado (`"repetido"`): mande de novo sem medo se
  a rede falhar.
- O cliente vai por `cliente_id_eng` (o id do Eng CRM, recebido nos avisos) ou `cliente_cnpj`. A oportunidade
  (`oportunidade_id_eng`) é opcional, mas é ela que liga o aviso à carteira.
- Resposta: `[{ id, situacao: "recebido" | "repetido" | "erro", texto }]`. Aviso com erro fica guardado no Eng CRM
  (a tela mostra e o engenheiro refaz depois de cadastrar o cliente, por exemplo).

| tipo | dados | O que o Eng CRM faz |
| --- | --- | --- |
| `contrato` | `id_erp, numero, status (ativo/encerrado/cancelado), inicio, fim, valor_mensal, valor_total, descricao` | ativo com `fim`: os itens recorrentes da venda vencem no fim (a carteira lembra da renovação); nota na história |
| `os` | `id_erp, numero, status (aberta/em_execucao/concluida/cancelada), concluida_em, descricao` | concluída: os itens da venda ainda não entregues ficam entregues na data (a validade conta daí); nota |
| `fatura` | `id_erp, numero, status (emitida/paga/atrasada/cancelada), valor, vencimento, pago_em` | atrasada: tarefa de cobrança na agenda; paga: fecha a cobrança; nota |
| `proposta` (2.38) | `id_erp, numero, status (enviada/aceita/recusada), valor, motivo, descricao` | enviada: a oportunidade vai para Proposta com o valor; aceita: Ganha; recusada: Perdida com o motivo; nota |
| outro | — | guardado sem efeito (para versões futuras) |

Os ids dos avisos que o ERP 0.7 manda: `proposta-{código}-r{revisão}-{status}`, `contrato-{código}-{status}`,
`os-{código}-{status}`, `fatura-{chave da parcela}-{atrasada|paga}` (a paga só depois de uma atrasada).


## `GET /integracao/v1/escritorio` (Eng CRM 2.40)

Os dados da empresa no Eng CRM, para o Eng ERP preencher "Dados da empresa" ("Trazer do Eng CRM"). Campo novo, não
quebra a v1: o CRM 2.39 responde 404 e o ERP usa o nome e o CNPJ do `/info`.

```json
{ "razao_social": "Engenharia Exemplo Ltda", "nome_fantasia": "Exemplo", "cnpj": "00000000000000", "crea": "MG-000000",
  "responsavel": "Eng. Exemplo", "telefone": "(32) 0000-0000", "email": "contato@exemplo.com", "endereco": "Rua Exemplo, 1",
  "cidade": "Juiz de Fora", "uf": "MG", "dados_bancarios": "PIX: contato@exemplo.com" }
```

## v2: o ERP dono do catálogo e do preço (ERP 1.6 / CRM 2.44)

Decisão do Denys (16/11, fase 5 do acabamento, `docs/acabamento/fase-5.md`): com os dois programas ligados, o **ERP é o
dono do catálogo e do preço**. A v2 não troca a v1; só acrescenta duas rotas do ERP para o CRM, chamadas a cada conversa
(tipos em `eng_protocolo::integracao_v2`). Um CRM 2.43 ou mais velho responde 404 e o ERP segue sem elas.

| Rota | Corpo | O CRM faz |
| --- | --- | --- |
| `PUT /integracao/v2/catalogo` | `CatalogoV2`: os serviços ativos do ERP, com `id_eng` quando o serviço veio do CRM | guarda a cópia só para ler; o serviço do CRM citado em `id_eng` vira a cópia (não repete); o que some fica arquivado; responde `RecebidoV2` com a `ligacao` (id no ERP → id da cópia), que o ERP guarda como vínculo `servico` |
| `PUT /integracao/v2/contratos` | `ContratosV2`: os contratos ativos, com o cliente pelo id no CRM ou pelo CNPJ | guarda em `crm.contrato_erp`; a carteira mostra; o que some fica arquivado |

```json
{ "servicos": [ { "id_erp": 9, "codigo": "LVP-01", "nome": "Laudo de vaso de pressão", "unidade": "serviço",
  "preco_base": "2400.00", "exige_art": true, "recorrente": false, "validade_meses": 12, "descricao": null,
  "checklist": ["Visita"], "documentos": ["ART"], "id_eng": null } ] }
```

As gravações que vêm do ERP são auditadas no CRM com a ação `do_erp`, que **não** vira aviso `servico`: a cópia não volta
ao ERP. Com a integração ligada e o catálogo recebido, o CRM recusa `servico_salvar` e `servico_arquivar`; desligada, o
CRM volta a ser o dono (como na v1). Os dados da empresa (`GET /integracao/v1/escritorio`) passam a vir sozinhos a cada
conversa: o ERP grava só quando mudam.
