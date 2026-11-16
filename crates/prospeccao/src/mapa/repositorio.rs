//! O SQL do mapa (2.41): as empresas e os contatos das campanhas com o endereço, e o guardado das
//! posições (`local_endereco`). As empresas e os contatos só são lidos.

use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use std::collections::HashMap;

/// Um registro com endereço (empresa ou contato de campanha).
#[derive(Debug, sqlx::FromRow)]
pub struct ComEndereco {
    pub id: i64,
    pub nome: String,
    /// Empresa: cliente; contato: a etapa na campanha.
    pub situacao: String,
    pub endereco: Option<String>,
    pub bairro: Option<String>,
    pub cidade: Option<String>,
    pub uf: Option<String>,
    pub cep: Option<String>,
}

/// O SQL do mapa.
pub struct Locais;

impl Locais {
    /// As empresas não arquivadas: só os clientes (`todas` falso) ou todas.
    pub async fn empresas(db: &Db, todas: bool) -> Resultado<Vec<ComEndereco>> {
        Ok(sqlx::query_as(
            "SELECT id, coalesce(nullif(nome_fantasia, ''), razao_social) AS nome, \
               CASE WHEN cliente THEN 'cliente' ELSE 'empresa' END AS situacao, endereco, bairro, cidade, uf, cep \
             FROM empresa WHERE arquivado_em IS NULL AND ($1 OR cliente) ORDER BY 2",
        )
        .bind(todas)
        .fetch_all(db)
        .await?)
    }

    /// Os contatos da campanha que ainda não viraram empresa (os que viraram já aparecem como empresa).
    pub async fn leads(db: &Db, campanha_id: i64) -> Resultado<Vec<ComEndereco>> {
        Ok(sqlx::query_as(
            "SELECT id, coalesce(nullif(nome_fantasia, ''), razao_social) AS nome, etapa AS situacao, endereco, \
               bairro, cidade, uf, cep FROM campanha_lead WHERE campanha_id = $1 AND empresa_id IS NULL ORDER BY 2",
        )
        .bind(campanha_id)
        .fetch_all(db)
        .await?)
    }

    /// Tudo o que já foi procurado: chave → posição (ou nada, se não achou).
    pub async fn guardados(db: &Db) -> Resultado<HashMap<String, Option<(f64, f64)>>> {
        let l: Vec<(String, Option<f64>, Option<f64>)> =
            sqlx::query_as("SELECT chave, lat, lon FROM local_endereco")
                .fetch_all(db)
                .await?;
        Ok(l.into_iter()
            .map(|(c, lat, lon)| (c, lat.zip(lon)))
            .collect())
    }

    /// Guarda o resultado da busca do endereço (por cima, se já havia).
    pub async fn guardar(db: &Db, chave: &str, p: Option<(f64, f64)>) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO local_endereco (chave, achado, lat, lon) VALUES ($1, $2, $3, $4) \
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
