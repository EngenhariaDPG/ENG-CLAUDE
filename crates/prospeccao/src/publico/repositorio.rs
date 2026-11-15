//! O SQL do público dos setores: a contagem na base da Receita e os filtros antigos das
//! campanhas e segmentos (a migração para setores, uma vez).

use super::EmpresasNaUf;
use crate::campanha::{self, Filtros};
use eng_base::cadastros::Cnae;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use sqlx::types::Json;

/// As leituras (e a gravação da migração) do público dos setores.
pub struct LeiturasDoPublico;

impl LeiturasDoPublico {
    /// Empresas por UF que se encaixam no público (filtros já preparados).
    pub async fn empresas_por_uf(db: &Db, f: &Filtros) -> Resultado<Vec<EmpresasNaUf>> {
        let mut q = sqlx::QueryBuilder::<sqlx::Postgres>::new(
            "SELECT e.uf, COUNT(*) FROM receita_estabelecimento e LEFT JOIN receita_empresa m ON m.cnpj_basico=e.cnpj_basico",
        );
        campanha::onde_publico(&mut q, f, 0);
        q.push(" GROUP BY e.uf ORDER BY e.uf");
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// Alguma empresa da base local tem o CNAE como principal?
    pub async fn tem_empresa(db: &Db, c: &Cnae) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM receita_estabelecimento WHERE cnae_principal=$1)",
        )
        .bind(c.codigo)
        .fetch_one(db)
        .await?)
    }

    /// Id, nome e filtros de cada segmento ou campanha (`tabela` é uma das duas, fixa no código).
    pub async fn filtros(
        db: &Db,
        tabela: &'static str,
    ) -> Resultado<Vec<(i64, String, Json<Filtros>)>> {
        Ok(
            sqlx::query_as(&format!("SELECT id, nome, filtros FROM {tabela}"))
                .fetch_all(db)
                .await?,
        )
    }

    /// Troca os filtros do segmento ou da campanha (migração dos CNAEs soltos para setores).
    pub async fn gravar_filtros(
        db: &Db,
        tabela: &'static str,
        id: i64,
        f: &Filtros,
    ) -> Resultado<()> {
        sqlx::query(&format!("UPDATE {tabela} SET filtros=$1 WHERE id=$2"))
            .bind(Json(f))
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }
}
