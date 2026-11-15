//! Comandos do Raio-X de oportunidades (ADR 0021). Regras em [`crate::radar`].

use crate::api::App;
use eng_plataforma::comando::{Modulo, Registro};

// Os comandos que só dependem do módulo moram no crate dele (etapa 5 da ADR 0022).
pub use eng_prospeccao::comandos::radar::*;

/// Módulo dono: o CRM (o Raio-X faz parte da prospecção).
pub struct Radar;

impl Modulo<App> for Radar {
    const NOME: &'static str = "crm";
    fn comandos(_r: &mut Registro<App>) {}
}
