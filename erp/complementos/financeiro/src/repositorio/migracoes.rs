//! O SQL da tabela de controle das migrações do complemento (`financeiro.migracao`).

use eng_plataforma::banco::{Db, Tx};
use eng_plataforma::erro::Resultado;
use sqlx::Executor;

/// O controle das migrações.
pub struct Migracoes;

impl Migracoes {
    /// Cria a tabela de controle, se faltar.
    pub async fn preparar(db: &Db) -> Resultado<()> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS migracao (versao INTEGER PRIMARY KEY, nome VARCHAR(80) NOT NULL, \
             aplicada_em TIMESTAMP(3) NOT NULL DEFAULT LOCALTIMESTAMP(3))",
        )
        .execute(db)
        .await?;
        Ok(())
    }

    /// As versões já aplicadas.
    pub async fn feitas(db: &Db) -> Resultado<Vec<i32>> {
        Ok(sqlx::query_scalar("SELECT versao FROM migracao")
            .fetch_all(db)
            .await?)
    }

    /// Aplica o SQL de uma migração (vários comandos, pelo protocolo simples) e registra a versão.
    pub async fn aplicar(tx: &mut Tx<'_>, versao: i32, nome: &str, sql: &str) -> Resultado<()> {
        (&mut **tx).execute(sql).await?;
        sqlx::query("INSERT INTO migracao (versao, nome) VALUES ($1, $2)")
            .bind(versao)
            .bind(nome)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}
