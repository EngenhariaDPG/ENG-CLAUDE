//! Repositório dos feriados locais: todo o SQL da tabela `feriado`.

use super::modelo::Feriado;
use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use eng_plataforma::Tx;
use eng_sistema::db::Db;

/// Os feriados locais cadastrados pelo escritório (a data é a chave).
pub struct FeriadosLocais;

impl FeriadosLocais {
    /// Todas as datas (para o calendário de dias úteis).
    pub async fn datas(db: &Db) -> Resultado<Vec<NaiveDate>> {
        Ok(sqlx::query_scalar("SELECT data FROM feriado")
            .fetch_all(db)
            .await?)
    }

    /// Os do ano, por data.
    pub async fn do_ano(db: &Db, ano: i32) -> Resultado<Vec<Feriado>> {
        Ok(sqlx::query_as(
            "SELECT data, nome FROM feriado WHERE CAST(EXTRACT(YEAR FROM data) AS INTEGER)=$1 ORDER BY data",
        )
        .bind(ano)
        .fetch_all(db)
        .await?)
    }

    /// Grava (ou renomeia) o feriado da data.
    pub async fn gravar(tx: &mut Tx<'_>, data: NaiveDate, nome: &str) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO feriado (data, nome) VALUES ($1, $2) ON CONFLICT (data) DO UPDATE SET nome=EXCLUDED.nome",
        )
        .bind(data)
        .bind(nome)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Tira o feriado da data (a data volta a ser dia útil).
    pub async fn remover(tx: &mut Tx<'_>, data: NaiveDate) -> Resultado<()> {
        sqlx::query("DELETE FROM feriado WHERE data=$1")
            .bind(data)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}
