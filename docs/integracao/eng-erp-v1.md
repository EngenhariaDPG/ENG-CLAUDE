# Contrato de integração Eng Comercial ↔ Eng ERP — versão 1

Este documento é a referência para escrever o lado do **Eng ERP** (ADR 0039). Os tipos estão em
`crates/crm/src/integracao/contrato.rs`; o teste `integracao_com_o_erp` (`crates/core/src/testes_integracao.rs`)
simula um ERP conversando com o Comercial.

## Conexão

- No Comercial: **Configurações → Integração com o Eng ERP** → "Abrir a porta para o Eng ERP". A tela mostra o
  endereço (`http://<computador>:8794`) e a **chave**.
- Todo pedido leva o cabeçalho `Authorization: Bearer <chave>`. Sem a chave certa (ou com a porta desligada):
  `401`.
- JSON em UTF-8. Datas `AAAA-MM-DD`; data e hora `AAAA-MM-DDTHH:MM:SS(.mmm)` (hora local do escritório). Valores em
  dinheiro como texto decimal (`"1500.00"`).
- Erros: `{ "codigo": "...", "mensagem": "..." }` com 400 (JSON fora do contrato), 404, 422 (regra) ou 503 (banco
  fora do ar).
- Versões: o que quebra o ERP vira `/integracao/v2`; campo novo opcional não quebra (ignore campos que não conhece).

## Comercial → ERP

### 1. Primeira vez (carga inicial)

1. `GET /integracao/v1/info` → `{ produto, versao, contrato: "1", escritorio, cnpj, ultimo_seq }`. **Guarde
   `ultimo_seq`**: depois da carga, os avisos começam dali.
2. `GET /integracao/v1/clientes?depois_id=0&limite=200` → lista de `ClienteV1`. Repita com `depois_id` = o maior
   `id_eng` recebido até vir vazia.
3. `GET /integracao/v1/servicos` → o catálogo (`ServicoV1`).
4. `GET /integracao/v1/vendas?desde=AAAA-MM-DD` → as vendas fechadas desde a data (`VendaV1`; padrão: 1 ano).

### 2. Depois (avisos)

`GET /integracao/v1/eventos?depois=<seq>&limite=200` → `{ eventos: [EventoV1], ate_seq, mais }`.

- Cada evento: `{ seq, tipo, ocorrido_em, id_eng, dados }`. `dados` é o **estado atual** (grave por cima; receber o
  mesmo aviso duas vezes não faz mal). `dados` vazio = o registro não existe mais.
- Tipos: `cliente` (`ClienteV1`), `servico` (`ServicoV1`), `venda` (`VendaV1`: oportunidade ganha com a proposta
  aceita, itens e aceite — abra contrato/OS a partir dela), `oportunidade_perdida` (`PerdaV1`).
- Na próxima busca use `depois = ate_seq` (não o `seq` do último evento: mudanças que não interessam ao ERP são
  puladas). Com `mais: true`, busque de novo logo.
- Mudanças com menos de 3 segundos ainda não aparecem (uma transação aberta não pula a fila).
- Sugestão: buscar a cada 1 minuto com o ERP aberto.
- `POST /integracao/v1/confirmar` `{ "ate": <ate_seq> }` → a tela do Comercial mostra o que falta o ERP buscar.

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

## ERP → Comercial

`POST /integracao/v1/avisos` com uma lista (ou `{ "avisos": [...] }`), até 500 por pedido:

```json
[{ "id": "os-1029", "tipo": "os", "ocorrido_em": "2026-11-20T16:40:00",
   "dados": { "id_erp": "1029", "numero": "OS-1029", "cliente_id_eng": 12, "oportunidade_id_eng": 57,
              "status": "concluida", "concluida_em": "2026-11-20" } }]
```

- `id`: único no ERP (até 80 letras). O mesmo `id` de novo é ignorado (`"repetido"`): mande de novo sem medo se
  a rede falhar.
- O cliente vai por `cliente_id_eng` (o id do Comercial, recebido nos avisos) ou `cliente_cnpj`. A oportunidade
  (`oportunidade_id_eng`) é opcional, mas é ela que liga o aviso à carteira.
- Resposta: `[{ id, situacao: "recebido" | "repetido" | "erro", texto }]`. Aviso com erro fica guardado no Comercial
  (a tela mostra e o engenheiro refaz depois de cadastrar o cliente, por exemplo).

| tipo | dados | O que o Comercial faz |
| --- | --- | --- |
| `contrato` | `id_erp, numero, status (ativo/encerrado/cancelado), inicio, fim, valor_mensal, valor_total, descricao` | ativo com `fim`: os itens recorrentes da venda vencem no fim (a carteira lembra da renovação); nota na história |
| `os` | `id_erp, numero, status (aberta/em_execucao/concluida/cancelada), concluida_em, descricao` | concluída: os itens da venda ainda não entregues ficam entregues na data (a validade conta daí); nota |
| `fatura` | `id_erp, numero, status (emitida/paga/atrasada/cancelada), valor, vencimento, pago_em` | atrasada: tarefa de cobrança na agenda; paga: fecha a cobrança; nota |
| outro | — | guardado sem efeito (para versões futuras) |
