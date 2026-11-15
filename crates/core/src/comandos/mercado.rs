//! Comandos do mapa de mercado: motivos de compra, segmentos, hipóteses de venda, evidências e pilotos

use crate::api::App;
use crate::vendas;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use serde::Deserialize;
use ts_rs::TS;

// Os comandos que só dependem do módulo moram no crate dele (etapa 5 da ADR 0022).
pub use eng_prospeccao::comandos::mercado::*;

/// Comandos de `crm`: motivos, segmentos, hipóteses, evidências e pilotos.
pub struct MercadoEHipoteses;

impl Modulo<App> for MercadoEHipoteses {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<App>) {
        r.registrar::<PilotoDecidir>(Self::NOME);
    }
}

/// Decide o piloto de uma campanha (escalar, ajustar ou encerrar) e acorda a fila de envios.
#[derive(Debug, Deserialize, TS)]
pub struct PilotoDecidir {
    /// id da campanha em piloto
    pub id: i64,
    /// o que fazer com a campanha
    pub decisao: vendas::DecisaoPiloto,
    /// por que decidiu assim (fica no histórico da hipótese)
    #[ts(optional = nullable)]
    pub notas: Option<String>,
}

impl Comando<App> for PilotoDecidir {
    const NOME: &'static str = "piloto_decidir";
    type Saida = vendas::ResultadoDecisao;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let cfg = app.config().await.vendas;
        let r = vendas::piloto_decidir(&db, &cfg, self.id, self.decisao, self.notas).await?;
        // escalar ou ajustar muda o que a fila tem para mandar: ela olha de novo agora
        app.fila().cutucar();
        Ok(r)
    }
}
