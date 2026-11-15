//! # eng-erp-os
//!
//! O módulo **Ordens de serviço** do Eng ERP (ADR 0040, versão 0.5): a execução de cada serviço no
//! cliente, do agendamento ao relatório.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | a OS, checklist, horas, materiais, fotos, não conformidades; regras para gravar e concluir; o que cada status permite |
//! | agenda | [`agenda`] | quais OS o contrato recorrente pede (um por serviço recorrente e período) |
//! | geração | [`geracao`] | grava o cronograma dos contratos, cancela as de contrato que terminou; rascunho do contrato e do orçamento |
//! | fotos | [`fotos`] | as fotos no cofre de arquivos (base64 na ida, `data:` na volta) |
//! | relatório | [`relatorio`] | o relatório em A4 para imprimir ou salvar em PDF (sem custo) |
//! | repositório | [`repositorio`] | todo o SQL ([`repositorio::Ordens`]) |
//! | serviço | [`servico`] | listar, ver, painel, salvar, iniciar, concluir, reabrir, cancelar, relatório |
//! | comandos | [`comandos`] | a porta das telas |
//!
//! Status: **aberta** → **em execução** → **concluída** (ou **cancelada**, com motivo; a concluída
//! pode ser reaberta). O código (OS-ano-nº) não muda nunca. A OS do orçamento ou avulsa guarda o
//! valor a faturar; a do contrato é cobrada pelas parcelas do contrato.

pub mod agenda;
pub mod comandos;
pub mod fotos;
pub mod geracao;
pub mod modelo;
pub mod relatorio;
pub mod repositorio;
pub mod servico;
