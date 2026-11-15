//! # eng-erp-contrato
//!
//! O módulo **Contrato** do Eng ERP (ADR 0040, versão 0.4): o orçamento aceito vira contrato, o
//! contrato gera as parcelas previstas e, depois de ativo, muda só por alteração registrada.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | contrato avulso ou recorrente, escopo, plano de pagamento, retenções, reajuste; regras para gravar; avisos |
//! | parcelas | [`parcelas`] | competências, vencimentos, a geração das parcelas e o que acontece com elas em cada mudança |
//! | origem | [`origem`] | o rascunho a partir do orçamento aceito |
//! | alterações | [`alteracao`] | aditivo, reajuste, renovação, encerramento: os pedidos e as regras; o que cada status permite |
//! | documento | [`documento`] | o contrato e os termos (aditivo, reajuste, renovação) para imprimir ou salvar em PDF |
//! | repositório | [`repositorio`] | todo o SQL (contrato, parcela, alteração) |
//! | serviço | [`servico`] | listar, ver, painel, montar do orçamento, salvar, prévia, ativar, descartar, documento |
//! | mudanças | [`mudancas`] | aditivo, reajuste, renovação, encerrar e cancelar, cada um numa transação |
//! | comandos | [`comandos`] | a porta das telas |
//!
//! Status: **rascunho** (edita-se) → **ativo** (gerou as parcelas) → **encerrado** ou **cancelado**.
//! O código (CTR-ano-nº) não muda nunca: é o que o Eng Comercial e o Eng Projetos guardam. As parcelas
//! são o que deve ser cobrado; quem cobra e dá baixa é o complemento Financeiro (0.6).

pub mod alteracao;
pub mod comandos;
pub mod documento;
pub mod modelo;
pub mod mudancas;
pub mod origem;
pub mod parcelas;
pub mod repositorio;
pub mod servico;
