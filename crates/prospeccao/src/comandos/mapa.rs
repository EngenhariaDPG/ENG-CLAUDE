//! Comandos do mapa dos clientes (2.41, ADR 0048): o mapa e "localizar" os endereços que faltam.

use crate::mapa::{self, LocalizadosCrm};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// O módulo do mapa (dentro do CRM, como as campanhas).
pub struct Mapa;

impl<C: Contexto> Modulo<C> for Mapa {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<MapaClientes>(nome);
        r.registrar::<MapaLocalizar>(nome);
    }
}

/// O mapa: os clientes (ou todas as empresas) e, se escolhida, os contatos de uma campanha.
#[derive(Debug, Deserialize, TS)]
pub struct MapaClientes {
    /// Todas as empresas (não só os clientes).
    #[ts(optional = nullable)]
    pub todas: Option<bool>,
    /// Mostrar também os contatos desta campanha.
    #[ts(optional = nullable)]
    pub campanha_id: Option<i64>,
}

impl<C: Contexto> Comando<C> for MapaClientes {
    const NOME: &'static str = "mapa_clientes";
    type Saida = eng_geo::Mapa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        mapa::mapa(
            &app.db().await?,
            self.todas.unwrap_or(false),
            self.campanha_id,
        )
        .await
    }
}

/// Procura os endereços que faltam do que está no mapa (até `limite`, um por segundo; internet).
#[derive(Debug, Deserialize, TS)]
pub struct MapaLocalizar {
    /// Todas as empresas (não só os clientes).
    #[ts(optional = nullable)]
    pub todas: Option<bool>,
    /// Com os contatos desta campanha.
    #[ts(optional = nullable)]
    pub campanha_id: Option<i64>,
    /// Quantos nesta rodada (padrão 5; a tela chama de novo até acabar).
    #[ts(optional = nullable)]
    pub limite: Option<i64>,
}

impl<C: Contexto> Comando<C> for MapaLocalizar {
    const NOME: &'static str = "mapa_localizar";
    type Saida = LocalizadosCrm;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let limite = self.limite.unwrap_or(5).clamp(1, 20) as usize;
        mapa::localizar(
            &app.db().await?,
            self.todas.unwrap_or(false),
            self.campanha_id,
            limite,
        )
        .await
    }
}
