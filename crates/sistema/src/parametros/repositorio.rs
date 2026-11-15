//! Repositório dos parâmetros: o SQL da tabela `parametro` (chave → valor em texto).

use crate::db::Db;
use eng_plataforma::erro::Resultado;

/// Todo o SQL dos parâmetros.
pub struct Parametros;

impl Parametros {
    /// O valor da chave, se gravado.
    pub async fn ler(db: &Db, chave: &str) -> Resultado<Option<String>> {
        Ok(
            sqlx::query_scalar("SELECT valor FROM parametro WHERE chave=$1")
                .bind(chave)
                .fetch_optional(db)
                .await?,
        )
    }

    /// Grava (ou troca) o valor da chave.
    pub async fn gravar(db: &Db, chave: &str, valor: &str) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO parametro (chave, valor) VALUES ($1,$2) ON CONFLICT (chave) DO UPDATE SET valor=EXCLUDED.valor, atualizado_em=LOCALTIMESTAMP(3)",
        )
        .bind(chave)
        .bind(valor)
        .execute(db)
        .await?;
        Ok(())
    }

    /// Grava a chave só se ainda não existe; devolve se gravou (a primeira vez de algo).
    pub async fn gravar_se_novo(db: &Db, chave: &str, valor: &str) -> Resultado<bool> {
        let r = sqlx::query(
            "INSERT INTO parametro (chave, valor) VALUES ($1,$2) ON CONFLICT (chave) DO NOTHING",
        )
        .bind(chave)
        .bind(valor)
        .execute(db)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// Soma `n` ao contador da chave (começa do zero) e devolve o total, numa gravação só.
    pub async fn somar(db: &Db, chave: &str, n: i64) -> Resultado<i64> {
        let v: String = sqlx::query_scalar(
            "INSERT INTO parametro (chave, valor) VALUES ($1, CAST(CAST($2 AS BIGINT) AS TEXT)) \
             ON CONFLICT (chave) DO UPDATE SET valor=CAST(CAST(parametro.valor AS BIGINT) + CAST($2 AS BIGINT) AS TEXT), \
             atualizado_em=LOCALTIMESTAMP(3) RETURNING valor",
        )
        .bind(chave)
        .bind(n)
        .fetch_one(db)
        .await?;
        Ok(v.parse().unwrap_or(0))
    }
}
