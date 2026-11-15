//! Repositório do Raio-X: o SQL de `raio_x` (Receita, fontes do lead, contatos, catálogo e
//! hipóteses entram só como leitura de apoio).

#![allow(clippy::type_complexity)]

use super::{FonteTexto, RaioX};
use chrono::NaiveDateTime;
use eng_plataforma::erro::Resultado;
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use sqlx::types::Json;

/// O Raio-X gravado: id, origem, quando, dados e fontes.
pub type RaioXLido = (
    i64,
    String,
    NaiveDateTime,
    Json<RaioX>,
    Option<Json<Vec<FonteTexto>>>,
);

/// Todo o SQL dos Raio-X (de um lead ou de uma empresa).
pub struct RaiosX;

impl RaiosX {
    /// Grava (ou troca) o Raio-X do lead ou da empresa (`coluna` = `lead_id` ou `empresa_id`).
    pub async fn gravar(
        db: &Db,
        coluna: &str,
        id: i64,
        origem: &str,
        rx: &RaioX,
        fontes: Option<&[FonteTexto]>,
    ) -> Resultado<()> {
        sqlx::query(&format!(
            "INSERT INTO raio_x ({coluna}, origem, dados, fontes) VALUES ($1, $2, $3, $4) \
             ON CONFLICT ({coluna}) DO UPDATE SET origem=EXCLUDED.origem, dados=EXCLUDED.dados, fontes=COALESCE(EXCLUDED.fontes, raio_x.fontes), \
             gerado_em=LOCALTIMESTAMP(3)"
        ))
        .bind(id)
        .bind(origem)
        .bind(Json(rx))
        .bind(fontes.map(Json))
        .execute(db)
        .await?;
        Ok(())
    }

    /// O Raio-X do lead ou da empresa (`coluna` = `lead_id` ou `empresa_id`).
    pub async fn ler(db: &Db, coluna: &str, id: i64) -> Resultado<Option<RaioXLido>> {
        Ok(sqlx::query_as(&format!(
            "SELECT id, origem, gerado_em, dados, fontes FROM raio_x WHERE {coluna}=$1"
        ))
        .bind(id)
        .fetch_optional(db)
        .await?)
    }

    /// O Raio-X do lead passa a ser o da empresa (substitui o anterior só se o lead tiver um).
    pub async fn passar_para_empresa(
        tx: &mut Tx<'_>,
        lead_id: i64,
        empresa_id: i64,
        fontes: &[FonteTexto],
    ) -> Resultado<()> {
        sqlx::query(
            "DELETE FROM raio_x WHERE empresa_id=$1 AND (lead_id IS NULL OR lead_id<>$2) \
             AND EXISTS (SELECT 1 FROM raio_x WHERE lead_id=$2)",
        )
        .bind(empresa_id)
        .bind(lead_id)
        .execute(&mut **tx)
        .await?;
        sqlx::query("UPDATE raio_x SET empresa_id=$1, fontes=$2 WHERE lead_id=$3")
            .bind(empresa_id)
            .bind(Json(fontes))
            .bind(lead_id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}

/// As leituras de apoio do Raio-X (Receita, fontes, contatos, catálogo e hipóteses).
pub struct ApoioRaioX;

impl ApoioRaioX {
    /// CNAEs secundários e CNPJ básico do estabelecimento na base da Receita.
    pub async fn estabelecimento(db: &Db, cnpj: &str) -> Resultado<Option<(Option<String>, i32)>> {
        Ok(sqlx::query_as(
            "SELECT cnaes_secundarios, cnpj_basico FROM receita_estabelecimento WHERE cnpj=$1",
        )
        .bind(cnpj)
        .fetch_optional(db)
        .await?)
    }

    /// Quantos estabelecimentos (matriz e filiais) a empresa tem.
    pub async fn estabelecimentos(db: &Db, cnpj_basico: i32) -> Resultado<i64> {
        Ok(
            sqlx::query_scalar("SELECT COUNT(*) FROM receita_estabelecimento WHERE cnpj_basico=$1")
                .bind(cnpj_basico)
                .fetch_one(db)
                .await?,
        )
    }

    /// O capital social da empresa do CNPJ.
    pub async fn capital_social(db: &Db, cnpj: &str) -> Resultado<Option<Decimal>> {
        Ok(sqlx::query_scalar(
            "SELECT m.capital_social FROM receita_empresa m JOIN receita_estabelecimento s ON s.cnpj_basico=m.cnpj_basico WHERE s.cnpj=$1",
        )
        .bind(cnpj)
        .fetch_optional(db)
        .await?)
    }

    /// Tipo, URL, título e texto das fontes da pesquisa do lead.
    pub async fn fontes(
        db: &Db,
        lead_id: i64,
    ) -> Resultado<Vec<(String, String, Option<String>, Option<String>)>> {
        Ok(sqlx::query_as(
            "SELECT tipo, url, titulo, texto FROM lead_fonte WHERE lead_id=$1 ORDER BY ordem, id",
        )
        .bind(lead_id)
        .fetch_all(db)
        .await?)
    }

    /// Nome e cargo dos 5 primeiros contatos da empresa.
    pub async fn contatos(db: &Db, empresa_id: i64) -> Resultado<Vec<(String, Option<String>)>> {
        Ok(sqlx::query_as(
            "SELECT nome, cargo FROM contato WHERE empresa_id=$1 AND arquivado_em IS NULL ORDER BY principal DESC, id LIMIT 5",
        )
        .bind(empresa_id)
        .fetch_all(db)
        .await?)
    }

    /// Hipóteses ativas cujo segmento usa um setor com este CNAE: (serviço, nome, "H-… segmento").
    pub async fn hipoteses_do_cnae(db: &Db, cnae: i32) -> Resultado<Vec<(i64, String, String)>> {
        Ok(sqlx::query_as(
            "SELECT DISTINCT h.servico_id, s.nome, CONCAT(h.codigo, ' — ', seg.nome) FROM hipotese h \
             JOIN servico_catalogo s ON s.id=h.servico_id JOIN segmento seg ON seg.id=h.segmento_id \
             JOIN setor_cnae sc ON sc.cnae=$1 \
             WHERE h.arquivado_em IS NULL AND s.arquivado_em IS NULL AND seg.arquivado_em IS NULL \
             AND COALESCE(seg.filtros->'setores', '[]'::jsonb) @> to_jsonb(sc.setor_id) \
             LIMIT 5",
        )
        .bind(cnae)
        .fetch_all(db)
        .await?)
    }
}
