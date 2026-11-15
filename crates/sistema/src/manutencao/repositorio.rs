//! Repositório do questionário de uso: o SQL de `pesquisa_uso`.

use super::RespostaUso;
use crate::db::{Db, Tx};
use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use rust_decimal::Decimal;

/// Todo o SQL das respostas do questionário de uso.
pub struct PesquisasDeUso;

impl PesquisasDeUso {
    /// Grava a resposta; devolve o id.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        data: NaiveDate,
        horas_fora: Decimal,
        horas_engenharia: Option<Decimal>,
        maior_dor: Option<String>,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO pesquisa_uso (data, horas_fora_engenharia, horas_engenharia, maior_dor) VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(data)
        .bind(horas_fora)
        .bind(horas_engenharia)
        .bind(maior_dor)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// A resposta `id`.
    pub async fn buscar(db: &Db, id: i64) -> Resultado<RespostaUso> {
        Ok(sqlx::query_as(
            "SELECT id, data, horas_fora_engenharia, horas_engenharia, maior_dor, criado_em FROM pesquisa_uso WHERE id=$1",
        )
        .bind(id)
        .fetch_one(db)
        .await?)
    }

    /// Todas as respostas, pela data.
    pub async fn todas(db: &Db) -> Resultado<Vec<RespostaUso>> {
        Ok(sqlx::query_as(
            "SELECT id, data, horas_fora_engenharia, horas_engenharia, maior_dor, criado_em FROM pesquisa_uso ORDER BY data, id",
        )
        .fetch_all(db)
        .await?)
    }

    /// Já respondeu nesta semana (ISO)?
    pub async fn respondeu_esta_semana(db: &Db) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pesquisa_uso WHERE to_char(data, 'IYYY-IW')=to_char(CURRENT_DATE, 'IYYY-IW'))",
        )
        .fetch_one(db)
        .await?)
    }
}
