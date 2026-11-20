//! Repositório da plataforma: o SQL de `sequencia` e `auditoria`, o arquivamento genérico e as
//! consultas ao servidor.

use super::{Db, Tx};
use crate::erro::Resultado;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::PgConnection;

/// O SQL dos códigos legíveis (uma sequência por tipo e ano).
pub struct Sequencias;

impl Sequencias {
    /// O próximo número do tipo no ano, com a linha travada até o fim da transação.
    pub async fn proximo(tx: &mut Tx<'_>, tipo: &str, ano: i32) -> Resultado<i32> {
        sqlx::query(
            "INSERT INTO sequencia (tipo, ano, ultimo) VALUES ($1, $2, 0) ON CONFLICT DO NOTHING",
        )
        .bind(tipo)
        .bind(ano)
        .execute(&mut **tx)
        .await?;
        let ultimo: i32 = sqlx::query_scalar(
            "SELECT ultimo FROM sequencia WHERE tipo = $1 AND ano = $2 FOR UPDATE",
        )
        .bind(tipo)
        .bind(ano)
        .fetch_one(&mut **tx)
        .await?;
        let n = ultimo + 1;
        sqlx::query("UPDATE sequencia SET ultimo = $1 WHERE tipo = $2 AND ano = $3")
            .bind(n)
            .bind(tipo)
            .bind(ano)
            .execute(&mut **tx)
            .await?;
        Ok(n)
    }
}

/// O SQL da auditoria.
pub struct Auditoria;

impl Auditoria {
    /// As últimas `limite` linhas de uma coisa (a mais nova primeiro): quando, a ação e a origem.
    pub async fn ultimas(
        db: &Db,
        entidade: &str,
        entidade_id: i64,
        limite: i64,
    ) -> Resultado<Vec<(chrono::NaiveDateTime, String, Option<String>)>> {
        Ok(sqlx::query_as(
            "SELECT criado_em, acao, origem FROM auditoria WHERE entidade = $1 AND entidade_id = $2 \
             ORDER BY id DESC LIMIT $3",
        )
        .bind(entidade)
        .bind(entidade_id)
        .bind(limite)
        .fetch_all(db)
        .await?)
    }

    /// Grava a linha de auditoria (valores antes e depois em JSON, e quem gravou).
    pub async fn inserir(
        tx: &mut Tx<'_>,
        entidade: &str,
        entidade_id: i64,
        acao: &str,
        valores: (Option<Value>, Option<Value>),
        origem: Option<String>,
    ) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO auditoria (entidade, entidade_id, acao, valor_antigo, valor_novo, origem) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(entidade)
        .bind(entidade_id)
        .bind(acao)
        .bind(valores.0.map(Json))
        .bind(valores.1.map(Json))
        .bind(origem)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}

/// Marca `arquivado_em` no registro ainda não arquivado da tabela; `false` se não achou.
pub async fn marcar_arquivado(tx: &mut Tx<'_>, tabela: &'static str, id: i64) -> Resultado<bool> {
    let r = sqlx::query(&format!(
        "UPDATE {tabela} SET arquivado_em=LOCALTIMESTAMP(3) WHERE id=$1 AND arquivado_em IS NULL"
    ))
    .bind(id)
    .execute(&mut **tx)
    .await?;
    Ok(r.rows_affected() > 0)
}

/// O banco responde?
pub async fn responde(db: &Db) -> Resultado<()> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(db)
        .await?;
    Ok(())
}

/// O banco `nome` existe no servidor?
pub async fn banco_existe(conn: &mut PgConnection, nome: &str) -> Resultado<bool> {
    Ok(
        sqlx::query_scalar::<_, i32>("SELECT 1 FROM pg_database WHERE datname = $1")
            .bind(nome)
            .fetch_optional(conn)
            .await?
            .is_some(),
    )
}
