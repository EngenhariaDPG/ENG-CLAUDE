//! Comandos do módulo `painel` (etapa 2 da ADR 0022).

use crate::api::App;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos de `painel`.
pub struct Painel;

impl Modulo<App> for Painel {
    const NOME: &'static str = "painel";
    fn comandos(r: &mut Registro<App>) {
        r.registrar::<PainelHojeConsultar>(Self::NOME);
    }
}

/// O painel "Hoje": o que vence, o que está atrasado e os números do dia, de todos os módulos.
#[derive(Debug, Deserialize, TS)]
pub struct PainelHojeConsultar {}

impl Comando<App> for PainelHojeConsultar {
    const NOME: &'static str = "painel_hoje";
    type Saida = crate::painel::PainelHoje;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        crate::painel::hoje_painel(&app.db().await?).await
    }
}
