//! Sistema de vendas: motivos de compra, segmentos, hipóteses (serviço × segmento),
//! evidências, pilotos, meta, previsão e revisão comercial.
//!
//! Tudo aqui funciona à mão. A IA, quando entrar, só sugere (origem `ia`) nos
//! mesmos campos — o engenheiro decide.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | motivos | [`motivos`] | motivos de compra |
//! | segmentos | [`segmentos`] | públicos das hipóteses |
//! | hipóteses | [`hipoteses`] | serviço × segmento, evidências, mercado |
//! | pilotos | [`pilotos`] | campanha de teste, placar, decisão |
//! | metas | [`metas`] | meta, taxas, previsão, ritmo, revisão |
//! | canais | [`canais`] | números por canal (ativa, inbound, indicação, licitação, carteira) |
//! | repositório | [`repositorio`] | todo o SQL ([`Motivos`], [`Segmentos`], [`Hipoteses`], [`NumerosComerciais`]) |

pub mod canais;
pub mod hipoteses;
pub mod metas;
pub mod motivos;
pub mod pilotos;
pub mod repositorio;
pub mod segmentos;
#[cfg(test)]
mod testes;

pub use hipoteses::*;
pub use metas::*;
pub use motivos::*;
pub use pilotos::*;
pub use repositorio::{Hipoteses, Motivos, NumerosComerciais, Segmentos};
pub use segmentos::*;
