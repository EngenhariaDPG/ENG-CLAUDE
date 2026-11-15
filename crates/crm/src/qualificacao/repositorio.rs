//! Repositório da qualificação: todo o SQL de `qualificacao`.

use super::modelo::{DadosQualificacao, Objecao, PassoRoteiro, Qualificacao};
use eng_plataforma::erro::Resultado;
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use sqlx::types::Json;

/// Todo o SQL da qualificação.
pub struct Qualificacoes;

/// As colunas da ficha.
const SELECT: &str = "SELECT oportunidade_id, motivo_compra, motivo_detalhe, prazo, decisor, falou_com_decisor, verba, \
    concorrentes, tamanho, visita_em, visita_obs, roteiro, objecoes, atualizado_em FROM qualificacao";

impl Qualificacoes {
    /// A ficha da oportunidade, se já foi preenchida.
    pub async fn ler(db: &Db, oportunidade_id: i64) -> Resultado<Option<Qualificacao>> {
        Ok(
            sqlx::query_as(&format!("{SELECT} WHERE oportunidade_id=$1"))
                .bind(oportunidade_id)
                .fetch_optional(db)
                .await?,
        )
    }

    /// A ficha travada para alterar (cria vazia se ainda não existe).
    pub async fn travar(tx: &mut Tx<'_>, oportunidade_id: i64) -> Resultado<Qualificacao> {
        sqlx::query(
            "INSERT INTO qualificacao (oportunidade_id) VALUES ($1) ON CONFLICT DO NOTHING",
        )
        .bind(oportunidade_id)
        .execute(&mut **tx)
        .await?;
        Ok(
            sqlx::query_as(&format!("{SELECT} WHERE oportunidade_id=$1 FOR UPDATE"))
                .bind(oportunidade_id)
                .fetch_one(&mut **tx)
                .await?,
        )
    }

    /// Grava a ficha (o roteiro fica como está quando não vem).
    pub async fn gravar(
        tx: &mut Tx<'_>,
        oportunidade_id: i64,
        d: &DadosQualificacao,
        roteiro: &[PassoRoteiro],
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE qualificacao SET motivo_compra=$1, motivo_detalhe=$2, prazo=$3, decisor=$4, falou_com_decisor=$5, verba=$6, \
             concorrentes=$7, tamanho=$8, visita_em=$9, visita_obs=$10, roteiro=$11 WHERE oportunidade_id=$12",
        )
        .bind(d.motivo_compra.map(|m| m.as_str()))
        .bind(&d.motivo_detalhe)
        .bind(d.prazo)
        .bind(&d.decisor)
        .bind(d.falou_com_decisor)
        .bind(d.verba.map(|v| v.as_str()))
        .bind(&d.concorrentes)
        .bind(&d.tamanho)
        .bind(d.visita_em)
        .bind(&d.visita_obs)
        .bind(Json(roteiro))
        .bind(oportunidade_id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Grava a lista de objeções.
    pub async fn gravar_objecoes(
        tx: &mut Tx<'_>,
        oportunidade_id: i64,
        objecoes: &[Objecao],
    ) -> Resultado<()> {
        sqlx::query("UPDATE qualificacao SET objecoes=$1 WHERE oportunidade_id=$2")
            .bind(Json(objecoes))
            .bind(oportunidade_id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}
