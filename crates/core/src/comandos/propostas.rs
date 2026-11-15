//! Comandos das propostas e do catálogo de serviços (módulo `crm`, etapa 2 da ADR 0022).

use crate::api::App;
use eng_plataforma::comando::{Modulo, Registro};

// Os comandos que só dependem do módulo moram no crate dele (etapa 5 da ADR 0022).
pub use eng_crm::comandos::propostas::*;

/// Comandos de `crm`: as propostas e o catálogo de serviços.
pub struct Propostas;

impl Modulo<App> for Propostas {
    const NOME: &'static str = "crm";
    fn comandos(_r: &mut Registro<App>) {}
}
