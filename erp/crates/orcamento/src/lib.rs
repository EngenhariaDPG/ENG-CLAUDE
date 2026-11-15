//! # eng-erp-orcamento
//!
//! O módulo **Orçamento** do Eng ERP (ADR 0040, versão 0.3): do custo à proposta aceita.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | orçamento, opções e itens; status e as regras para gravar |
//! | conta | [`calculo`] | custo do item pela composição, preço sugerido pela margem e impostos, preço mínimo, totais |
//! | aceite e recusa | [`aceite`] | quem aceitou, quando, por onde e qual opção; o motivo da recusa; o que cada status permite |
//! | documento | [`documento`] | a proposta em HTML para imprimir ou salvar em PDF (sem nenhum custo) |
//! | repositório | [`repositorio`] | todo o SQL ([`repositorio::Orcamentos`]) |
//! | serviço | [`servico`] | listar, ver, salvar, enviar, aceitar, recusar, revisar, arquivar |
//! | comandos | [`comandos`] | a porta das telas |
//!
//! Cada item copia do catálogo a composição de custo com o **valor da hora congelado** no dia em que
//! entrou: mudar o custo da hora depois não mexe em orçamento já feito. O preço sugerido é
//! custo ÷ (1 − (impostos + margem) ÷ 100); o mínimo é o que só paga custo e impostos.

pub mod aceite;
pub mod calculo;
pub mod comandos;
pub mod documento;
pub mod modelo;
pub mod repositorio;
pub mod servico;
