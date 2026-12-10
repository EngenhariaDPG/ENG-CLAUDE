//! O histórico dos equipamentos para o Eng Campo (fase 16, F16-R01 e F16-R02): todas as inspeções e os laudos de
//! cada equipamento da cópia do celular, com o documento em PDF de cada um (a revisão que vale), que o celular baixa
//! na primeira vez que o Denys abre (`GET /campo/arquivo/{revisão}`). Os laudos vão inteiros, para o celular emitir
//! de novo e mostrar o número definitivo.

use crate::inspecoes;
use crate::inspecoes_repositorio::Inspecoes;
use crate::laudos::{self, Laudo};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Um item do histórico do equipamento: uma inspeção ou um laudo.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ItemDoHistorico {
    /// O equipamento.
    pub equipamento_id: i64,
    /// "inspecao" ou "laudo".
    pub tipo: String,
    /// O número (INS-… ou LAU-…).
    pub codigo: String,
    /// A data da inspeção ou da emissão do laudo.
    pub data: chrono::NaiveDate,
    /// O resumo para a lista ("2 não conformes", "Apto com restrição").
    pub situacao: String,
    /// A revisão do PDF que vale (vazio = sem PDF).
    #[ts(optional = nullable)]
    pub revisao_id: Option<i64>,
    /// O identificador da inspeção no celular (a do laudo também), para ligar ao que o celular tem.
    pub inspecao_uuid: String,
}

/// Um laudo como o celular guarda (F16-R02): o laudo do ERP e o identificador da inspeção dele.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct LaudoNoCampo {
    /// O identificador da inspeção no celular.
    pub inspecao_uuid: String,
    /// O laudo.
    pub laudo: Laudo,
}

/// A revisão que vale do documento (a mais nova).
async fn revisao(db: &Db, documento_id: Option<i64>) -> Resultado<Option<i64>> {
    let Some(id) = documento_id else {
        return Ok(None);
    };
    let d = eng_erp_documentos::servico::ver(db, id).await?;
    Ok(d.revisoes.first().map(|r| r.id))
}

/// O histórico e os laudos dos equipamentos, do mais novo para o mais antigo (sem as inspeções arquivadas).
pub async fn montar(
    db: &Db,
    equipamentos: &[i64],
) -> Resultado<(Vec<ItemDoHistorico>, Vec<LaudoNoCampo>)> {
    let (mut h, mut ls) = (Vec::new(), Vec::new());
    for e in equipamentos {
        for i in inspecoes::do_equipamento(db, *e)
            .await?
            .into_iter()
            .filter(|i| !i.arquivada)
        {
            let uuid = Inspecoes::buscar(db, i.id).await?.uuid;
            h.push(ItemDoHistorico {
                equipamento_id: *e,
                tipo: "inspecao".into(),
                codigo: i.codigo.clone(),
                data: i.data,
                situacao: match i.nao_conformes {
                    0 => "sem não conformidade".into(),
                    n => format!("{n} não conforme(s)"),
                },
                revisao_id: revisao(db, i.documento_id).await?,
                inspecao_uuid: uuid,
            });
        }
        for l in laudos::do_equipamento(db, *e).await? {
            let uuid = Inspecoes::buscar(db, l.inspecao_id).await?.uuid;
            h.push(ItemDoHistorico {
                equipamento_id: *e,
                tipo: "laudo".into(),
                codigo: l.codigo.clone(),
                data: l.emitido_em,
                situacao: l.dados.conclusao.rotulo().into(),
                revisao_id: revisao(db, l.documento_id).await?,
                inspecao_uuid: uuid.clone(),
            });
            ls.push(LaudoNoCampo {
                inspecao_uuid: uuid,
                laudo: l,
            });
        }
    }
    h.sort_by(|a, b| b.data.cmp(&a.data).then(b.codigo.cmp(&a.codigo)));
    Ok((h, ls))
}
