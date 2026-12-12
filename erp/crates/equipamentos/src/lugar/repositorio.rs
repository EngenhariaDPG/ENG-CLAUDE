//! Repositório do lugar da obra e do Raio-X da obra (fase 22, migração 0022): o SQL das tabelas `lugar_obra` e
//! `raio_x_obra`. As regras ficam em `lugar/mod.rs` e `lugar/raio_x.rs`.

use chrono::NaiveDateTime;
use eng_plataforma::erro::Resultado;
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use serde_json::Value;

/// O que se guardou do lugar de uma obra.
pub struct Lugares;

impl Lugares {
    /// O JSON guardado da obra, com a hora da consulta (nada = nunca consultado).
    pub async fn ler(db: &Db, obra_id: i64) -> Resultado<Option<(Value, NaiveDateTime)>> {
        Ok(sqlx::query_as(
            "SELECT dados, consultado_em FROM equipamento.lugar_obra WHERE obra_id = $1",
        )
        .bind(obra_id)
        .fetch_optional(db)
        .await?)
    }

    /// Guarda o JSON da obra (troca o anterior: é a última consulta, não um registro da obra).
    pub async fn gravar(tx: &mut Tx<'_>, obra_id: i64, dados: &Value) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO equipamento.lugar_obra (obra_id, dados, consultado_em) VALUES ($1, $2, now()) \
             ON CONFLICT (obra_id) DO UPDATE SET dados = EXCLUDED.dados, consultado_em = now()",
        )
        .bind(obra_id)
        .bind(dados)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}

/// Os Raios-X das obras.
pub struct RaiosX;

impl RaiosX {
    /// O último Raio-X da obra: (id, origem, JSON, quando).
    pub async fn ultimo(
        db: &Db,
        obra_id: i64,
    ) -> Resultado<Option<(i64, String, Value, NaiveDateTime)>> {
        Ok(sqlx::query_as(
            "SELECT id, origem, dados, gerado_em FROM equipamento.raio_x_obra WHERE obra_id = $1 \
             ORDER BY gerado_em DESC, id DESC LIMIT 1",
        )
        .bind(obra_id)
        .fetch_optional(db)
        .await?)
    }

    /// Guarda um Raio-X novo; devolve o id.
    pub async fn gravar(
        tx: &mut Tx<'_>,
        obra_id: i64,
        origem: &str,
        dados: &Value,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO equipamento.raio_x_obra (obra_id, origem, dados) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(obra_id)
        .bind(origem)
        .bind(dados)
        .fetch_one(&mut **tx)
        .await?)
    }
}
