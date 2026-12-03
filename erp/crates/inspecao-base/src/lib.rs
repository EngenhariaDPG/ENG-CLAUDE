//! Eng ERP — o que a inspeção de equipamentos em obra (fase 8) usa sem banco de dados: o mesmo código no
//! Eng ERP (o computador) e no Eng Campo (o celular Android, sem internet).
//!
//! | Módulo | O que tem |
//! | --- | --- |
//! | [`periodicidade`] | "A cada N dias, semanas ou meses", a próxima inspeção e a situação do prazo |
//! | [`checklist`] | O item do checklist |
//! | [`inspecao`] | A inspeção que o celular manda, as pendências e o plano delas |
//! | [`evento`] | Uma inspeção no calendário |
//! | [`ics`] | O calendário das inspeções em iCalendar (para o Mitra e outros calendários) |
//! | [`pdf`] | O gerador de PDF (Helvetica WinAnsi, fotos JPEG/PNG) e o relatório de inspeção |

pub mod checklist;
pub mod evento;
pub mod ics;
pub mod inspecao;
pub mod laudo;
pub mod modelo_checklist;
pub mod modelos_prontos;
pub mod pdf;
pub mod periodicidade;
