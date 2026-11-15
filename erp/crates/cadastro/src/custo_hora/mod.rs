//! Custo da hora (`cadastro.custo_hora`): o seu e o de quem você contrata. Alimenta a composição dos
//! serviços do catálogo e, a partir da 0.3, o orçamento.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | [`DadosCustoHora`] e a conta ([`conferir`]) |
//! | repositório | [`repositorio`] | todo o SQL ([`CustosHora`]) |
//! | serviço | este arquivo | listar, salvar, arquivar |

pub mod modelo;
pub mod repositorio;

pub use modelo::{conferir, DadosCustoHora, TipoCustoHora};
pub use repositorio::CustosHora;

use chrono::NaiveDateTime;
use eng_plataforma::banco::{auditar, auditar_acao};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Um custo da hora gravado.
#[derive(Debug, Clone, Serialize, PartialEq, TS)]
pub struct CustoHora {
    /// Id.
    pub id: i64,
    /// O valor da hora (calculado na própria).
    #[ts(type = "string")]
    pub valor_hora: Decimal,
    /// Os dados editáveis.
    pub dados: DadosCustoHora,
    /// Quando foi arquivado.
    pub arquivado_em: Option<NaiveDateTime>,
}

/// Os custos da hora (os arquivados só se pedir: o catálogo precisa deles para os serviços antigos).
pub async fn listar(db: &Db, arquivados: bool) -> Resultado<Vec<CustoHora>> {
    CustosHora::listar(db, arquivados).await
}

/// Confere e grava (cria quando `id` é vazio), auditado. Marcar como padrão tira a marca dos outros.
/// O primeiro custo da hora cadastrado vira o padrão sozinho.
pub async fn salvar(db: &Db, id: Option<i64>, dados: DadosCustoHora) -> Resultado<CustoHora> {
    let mut d = conferir(dados)?;
    if id.is_none() && CustosHora::listar(db, false).await?.is_empty() {
        d.padrao = true;
    }
    let mut tx = db.begin().await?;
    let antes = match id {
        Some(id) => Some(CustosHora::travar(&mut tx, id).await?),
        None => None,
    };
    if d.padrao {
        CustosHora::tirar_padrao(&mut tx, id).await?;
    }
    let id = CustosHora::gravar(&mut tx, id, &d).await?;
    let depois = CustosHora::travar(&mut tx, id).await?;
    let acao = if antes.is_some() { "editar" } else { "criar" };
    auditar(
        &mut tx,
        "custo_hora",
        id,
        acao,
        antes.as_ref(),
        Some(&depois),
    )
    .await?;
    tx.commit().await?;
    Ok(depois)
}

/// Arquiva ou volta a ativar um custo da hora (os serviços que usam continuam com o valor dele).
pub async fn arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<CustoHora> {
    let mut tx = db.begin().await?;
    CustosHora::arquivar(&mut tx, id, arquivar).await?;
    let acao = if arquivar { "arquivar" } else { "desarquivar" };
    auditar_acao(&mut tx, "custo_hora", id, acao).await?;
    let c = CustosHora::travar(&mut tx, id).await?;
    tx.commit().await?;
    Ok(c)
}

/// O valor da hora de cada custo (inclusive os arquivados), para a conta do catálogo:
/// id → (nome, valor, arquivado).
pub async fn valores(
    db: &Db,
) -> Resultado<std::collections::HashMap<i64, (String, Decimal, bool)>> {
    Ok(CustosHora::listar(db, true)
        .await?
        .into_iter()
        .map(|c| (c.id, (c.dados.nome, c.valor_hora, c.arquivado_em.is_some())))
        .collect())
}
