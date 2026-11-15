# ADR 0044 — A IA no Eng ERP: o Prumo e as sugestões (ERP 0.8)

**Situação:** aceita (2026-11-15). **Contexto:** ADR 0016 (o Prumo no Eng CRM), ADR 0040 (o Eng ERP como produto,
IA local opcional que só sugere), ADR 0043 (a integração).

## Decisão

1. **O Prumo também no Eng ERP** (pedido do Denys). O motor continua um só (`eng-assistente`), agora com um
   `Perfil` por programa: o nome, do que cuida, as ferramentas, o manual e a tradução da ação em comando. O do Eng
   CRM é o `PERFIL_CRM` (nada muda para o CRM); o do ERP fica no núcleo do ERP (`erp/crates/nucleo/src/prumo/`),
   porque o ERP não pode depender do CRM. Os comandos têm os mesmos nomes nos dois (`assistente_passo`,
   `assistente_executar`), e a tela do Prumo é a mesma, recebendo o nome, a apresentação e as sugestões.
   - 18 ferramentas do ERP: consultas (clientes, orçamentos, contratos, OS, resumos, catálogo, pedidos do Eng CRM,
     abrir tela) rodam direto; cadastrar, editar (só os campos ditos) e arquivar cliente, gerar as OS do período e
     iniciar uma OS pedem a confirmação no cartão — pelos mesmos comandos das telas, com a mesma auditoria.
   - O manual do ERP (`erp/MANUAL.md`) é o que o Prumo usa para tirar dúvidas, e serve de base para o manual da 1.0.
2. **As sugestões da IA** num módulo próprio, `eng-erp-sugestoes`, sem SQL (o núcleo lê o banco e entrega os dados):
   itens do orçamento pelo pedido do cliente, apresentação da proposta, relato da OS, resumo do contrato e leitura da
   nota fiscal. **Nada grava sozinho**: a tela mostra a sugestão, e a pessoa usa, muda ou descarta.
3. **Toda sugestão tem um caminho sem IA** e diz de onde veio. Os textos partem de uma base em frases montada com os
   fatos salvos, que já é a sugestão sem IA; com a IA, ela só reescreve a base, proibida de acrescentar número,
   data, valor, serviço ou nome. Nos itens, as palavras do pedido escolhem os candidatos do catálogo e a IA só pode
   escolher entre eles (conferido no código: id da lista, quantidade positiva, sem repetir).
4. **Nota fiscal:** o XML (NF-e, NFS-e ABRASF e a nacional) é lido pelas marcas, sem IA — é exato. Do PDF sai o
   texto; regras acham CNPJ (pulando o da própria empresa), valor (o líquido antes do total), datas e número, e a IA
   só completa o que faltou (quem emitiu, descrição, vencimento). Foto e PDF escaneado ficam de fora (precisariam
   de OCR) e a tela diz isso. O botão fica no Financeiro (conta nova), que chama o comando do ERP: Financeiro 1.2.

## Por quê

A regra permanente é "tudo funciona à mão e a IA só sugere". O modelo local é pequeno: amarrar a IA a uma lista
(candidatos, base de fatos) e conferir a resposta no código evita serviço ou valor inventado. Um motor só para o
Prumo dos dois programas faz cada melhoria valer para os dois.

## Consequências

- Sem a IA instalada tudo funciona, com sugestões mais simples; os testes cobrem os dois caminhos (com uma IA falsa
  compatível com a API da OpenAI).
- Os testes do ERP passam a usar um arquivo de configuração só deles (`ENG_CONFIG`), para não mexer na da máquina.
- A sugestão parte do que está salvo: a tela pede para salvar antes.
