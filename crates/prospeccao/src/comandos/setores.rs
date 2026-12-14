//! Comando do painel dos setores da cidade (fase 24, F24-R06): empregos da RAIS e do Novo Caged e acidentes das
//! CAT por classe do CNAE. As bases são importadas com as outras bases públicas (`bases_importar`).

use crate::dossie::bases::painel::{self, PainelSetores};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos do painel dos setores.
pub struct ComandosSetores;

impl<C: Contexto> Modulo<C> for ComandosSetores {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<BasesSetores>(nome);
    }
}

/// Os setores de uma cidade (sem cidade: a do escritório).
#[derive(Debug, Deserialize, TS)]
pub struct BasesSetores {
    /// O código do IBGE da cidade, com 6 algarismos.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub municipio: Option<i32>,
}

impl<C: Contexto> Comando<C> for BasesSetores {
    const NOME: &'static str = "bases_setores";
    type Saida = PainelSetores;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        painel::painel(&app.db().await?, self.municipio).await
    }
}
