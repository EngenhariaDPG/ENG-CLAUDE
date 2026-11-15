//! Visões: telas que juntam dados de vários módulos (etapa 4 da ADR 0022).
//!
//! A ficha da empresa (Base) mostra as oportunidades, as propostas e a linha do tempo (CRM). Se essa
//! composição morasse num dos módulos, ele dependeria do outro (e o outro dele) — os ciclos que a
//! etapa 4 desfez. Aqui, na camada de cima, cada módulo só oferece a sua lista com filtro, e a visão
//! junta.
//!
//! Só leitura: nada aqui grava nem decide regra de negócio.

use crate::db::Db;
use crate::erro::Resultado;
use crate::{crm, empresa, proposta};
use serde::Serialize;
use ts_rs::TS;

/// Ficha completa da empresa: tudo numa tela.
#[derive(Debug, Serialize, TS)]
pub struct FichaEmpresa {
    /// A empresa.
    pub empresa: empresa::Empresa,
    /// Os contatos.
    pub contatos: Vec<empresa::Contato>,
    /// As oportunidades.
    pub oportunidades: Vec<crm::Oportunidade>,
    /// As propostas.
    pub propostas: Vec<proposta::PropostaLista>,
    /// A linha do tempo (atividades)
    pub timeline: Vec<crm::Atividade>,
}

/// Junta a ficha da empresa `id`.
pub async fn empresa_ficha(db: &Db, id: i64) -> Resultado<FichaEmpresa> {
    let empresa = empresa::empresa_buscar(db, id).await?;
    Ok(FichaEmpresa {
        contatos: empresa::contato_listar(db, id).await?,
        oportunidades: crm::op_listar(
            db,
            crm::FiltroOportunidade {
                empresa_id: Some(id),
                ..Default::default()
            },
        )
        .await?,
        propostas: proposta::listar(
            db,
            proposta::FiltroProposta {
                empresa_id: Some(id),
                ..Default::default()
            },
        )
        .await?,
        timeline: crm::atividade_listar(
            db,
            crm::FiltroAtividade {
                empresa_id: Some(id),
                limite: Some(200),
                ..Default::default()
            },
        )
        .await?,
        empresa,
    })
}
