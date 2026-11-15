//! Comandos do funil de vendas: oportunidades, atividades, metas, previsão e revisão comercial
//! (módulo `crm`, etapa 2 da ADR 0022).

use crate::api::App;
use eng_plataforma::comando::{Modulo, Registro};

// Os comandos que só dependem do módulo moram no crate dele (etapa 5 da ADR 0022).
pub use eng_crm::comandos::vendas::*;
pub use eng_prospeccao::comandos::vendas::*;

/// Comandos de `crm`.
pub struct Vendas;

impl Modulo<App> for Vendas {
    const NOME: &'static str = "crm";
    fn comandos(_r: &mut Registro<App>) {}
}
