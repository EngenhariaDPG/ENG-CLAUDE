# Sugestões da IA (Eng ERP 0.8)

A IA local **só sugere** (regra permanente): nada aqui grava. A tela mostra a sugestão e a pessoa aceita, muda ou
descarta. Sem a IA instalada, ou se ela falhar, cada sugestão sai pelo caminho sem IA e a tela diz isso (ADR 0044).

| O quê | Onde |
| --- | --- |
| Itens do orçamento pelo pedido | `src/itens.rs`: as palavras do pedido escolhem até 12 candidatos do catálogo ("NR-13" casa com "nr13"); a IA escolhe entre eles (só ids da lista, quantidade > 0, sem repetir — `conferir`); sem IA, os 3 primeiros candidatos |
| Apresentação da proposta, relato da OS, resumo do contrato | `src/textos.rs`: a base em frases (`apresentacao_base`, `relato_base`, `resumo_contrato_base`) já é a sugestão sem IA; com a IA, `redigir` reescreve proibida de acrescentar número, data, valor ou serviço |
| Leitura da nota fiscal | `src/nota.rs`: XML (NF-e, NFS-e ABRASF e nacional) pelas marcas, em ordem de preferência (o emitente, não o destinatário; o valor líquido antes do total); PDF pelo texto (`pdf-extract`) com regras para CNPJ (pulando o da empresa), valor, datas e número, e a IA completa emitente, descrição e vencimento sem trocar o que as regras acharam; foto e PDF escaneado são recusados com o motivo |
| IA pronta? | `src/lib.rs` (`ia_pronta`, `perguntar`): modelo instalado ou servidor externo |
| Comandos | no núcleo, `src/comandos/sugestoes.rs`: `sugestao_itens`, `sugestao_apresentacao`, `sugestao_relato`, `sugestao_resumo_contrato`, `sugestao_nota` |
| Depende de | `eng-sistema` (IA), `eng-erp-catalogo`, `eng-erp-orcamento`, `eng-erp-contrato`, `eng-erp-os` (só os tipos; sem SQL) |
| Testes | unitários aqui; `erp/crates/nucleo/tests/sugestoes.rs` com banco e uma IA falsa |
