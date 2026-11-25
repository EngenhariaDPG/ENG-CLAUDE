//! Eng ERP — equipamentos em obra (fase 8 do acabamento, `docs/acabamento/fase-8.md`).
//!
//! O exemplo que define o módulo: o RT de uma locadora de elevadores cremalheira inspeciona cada
//! elevador na obra da construtora que alugou, na periodicidade combinada, a partir da liberação
//! inicial. O equipamento é do cliente (a locadora) e passa por uma obra de cada vez.
//!
//! | Módulo | O que tem |
//! | --- | --- |
//! | [`periodicidade`] | "A cada N dias, semanas ou meses", a próxima inspeção e a situação do prazo (sem banco) |
//! | [`inspecao`] | A inspeção que o celular manda e o plano das pendências (sem banco) |
//! | [`inspecoes`] | As inspeções: começar, registrar (uma vez por `uuid`), pendências, fotos, ver |
//! | [`inspecoes_repositorio`] | O SQL das inspeções e das pendências |
//! | [`modelo`] | As fichas (tipo, equipamento, obra, ida para a obra, ajustes) e as conferências (sem banco) |
//! | [`pdf`] | O gerador de PDF (Helvetica WinAnsi, fotos JPEG/PNG) e o relatório de inspeção (sem banco) |
//! | [`relatorio_inspecao`] | O PDF de cada inspeção no cofre e nos documentos da locadora (na transação dela) |
//! | [`repositorio`] | Todo o SQL do schema `equipamento` |
//! | [`servico`] | O equipamento: lista, ficha, obras, checklist |
//! | [`obras`] | A obra: lista, ficha com os equipamentos |
//! | [`tipos`] | A personalização: os tipos e os ajustes |
//! | [`agenda`] | O calendário das inspeções e o painel do Hoje e do sininho |
//! | [`ics`] | O calendário das inspeções em iCalendar (para o Mitra e outros calendários assinarem) |
//! | [`comandos`] | Os comandos `equipamento_*` e `obra_*` que as telas chamam |

pub mod agenda;
pub mod comandos;
pub mod ics;
pub mod inspecao;
pub mod inspecoes;
pub mod inspecoes_repositorio;
pub mod modelo;
pub mod obras;
pub mod pdf;
pub mod periodicidade;
pub mod relatorio_inspecao;
pub mod repositorio;
pub mod servico;
pub mod tipos;
