//! O SQL do mapa: os clientes e fornecedores com o endereço, e o guardado das posições
//! (`cadastro.local`).

use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use std::collections::HashMap;

/// Um cliente ou fornecedor com o endereço.
#[derive(Debug, sqlx::FromRow)]
pub struct ParceiroLocal {
    pub id: i64,
    pub nome: String,
    pub cliente: bool,
    pub fornecedor: bool,
    pub endereco: Option<String>,
    pub bairro: Option<String>,
    pub cidade: Option<String>,
    pub uf: Option<String>,
    pub cep: Option<String>,
}

/// O SQL do mapa.
pub struct Locais;

impl Locais {
    /// Os não arquivados (`papel` = cliente, fornecedor ou todos), pelo nome.
    pub async fn parceiros(db: &Db, papel: Option<&str>) -> Resultado<Vec<ParceiroLocal>> {
        Ok(sqlx::query_as(
            "SELECT id, coalesce(nullif(nome_fantasia, ''), nome) AS nome, cliente, fornecedor, endereco, bairro, \
             cidade, uf, cep FROM cadastro.parceiro WHERE arquivado_em IS NULL \
             AND ($1::text IS NULL OR ($1 = 'cliente' AND cliente) OR ($1 = 'fornecedor' AND fornecedor)) \
             ORDER BY 2",
        )
        .bind(papel.filter(|p| !p.is_empty()))
        .fetch_all(db)
        .await?)
    }

    /// Tudo o que já foi procurado: chave → posição (ou nada, se não achou).
    pub async fn guardados(db: &Db) -> Resultado<HashMap<String, Option<(f64, f64)>>> {
        let l: Vec<(String, Option<f64>, Option<f64>)> =
            sqlx::query_as("SELECT chave, lat, lon FROM cadastro.local")
                .fetch_all(db)
                .await?;
        Ok(l.into_iter()
            .map(|(c, lat, lon)| (c, lat.zip(lon)))
            .collect())
    }

    /// Guarda o resultado da busca do endereço (por cima, se já havia).
    pub async fn guardar(db: &Db, chave: &str, p: Option<(f64, f64)>) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO cadastro.local (chave, achado, lat, lon) VALUES ($1, $2, $3, $4) \
             ON CONFLICT (chave) DO UPDATE SET achado = EXCLUDED.achado, lat = EXCLUDED.lat, \
             lon = EXCLUDED.lon, localizado_em = LOCALTIMESTAMP(3)",
        )
        .bind(chave)
        .bind(p.is_some())
        .bind(p.map(|x| x.0))
        .bind(p.map(|x| x.1))
        .execute(db)
        .await?;
        Ok(())
    }
}
