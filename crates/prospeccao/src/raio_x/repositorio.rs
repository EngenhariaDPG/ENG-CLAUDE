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

/// [F30-R03] A empresa de um CNPJ na base da Receita (o estabelecimento, a empresa, a atividade, a cidade e os
/// sócios), para o Raio-X de quem ainda não é lead nem empresa do CRM.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DaReceita {
    /// O CNPJ achado (o pedido ou, sem ele, a matriz ou outro estabelecimento da mesma raiz).
    pub cnpj: String,
    /// Razão social.
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// O CNAE principal.
    pub cnae: Option<i32>,
    /// A descrição do CNAE principal.
    pub cnae_descricao: Option<String>,
    /// Logradouro, número e complemento.
    pub endereco: Option<String>,
    /// Bairro.
    pub bairro: Option<String>,
    /// CEP.
    pub cep: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF.
    pub uf: Option<String>,
    /// O porte (código da Receita).
    pub porte: Option<String>,
    /// O capital social.
    pub capital_social: Option<Decimal>,
    /// A abertura do estabelecimento.
    pub data_abertura: Option<chrono::NaiveDate>,
    /// Telefones e e-mail da Receita.
    pub telefone1: Option<String>,
    /// O segundo telefone.
    pub telefone2: Option<String>,
    /// O e-mail.
    pub email: Option<String>,
    /// Os sócios.
    pub socios: Option<Json<Vec<crate::campanha::SocioLead>>>,
}

/// As leituras de apoio do Raio-X (Receita, fontes, contatos, catálogo e hipóteses).
pub struct ApoioRaioX;

impl ApoioRaioX {
    /// [F30-R03] A empresa do CNPJ na base da Receita. Sem o estabelecimento exato (a Receita importada guarda só os
    /// ativos das UFs escolhidas), vale a matriz ou outro estabelecimento da mesma raiz.
    pub async fn da_receita(db: &Db, cnpj: &str) -> Resultado<Option<DaReceita>> {
        Ok(sqlx::query_as(
            "SELECT e.cnpj, COALESCE(m.razao_social, e.nome_fantasia, e.cnpj) AS razao_social, e.nome_fantasia, \
               e.cnae_principal AS cnae, COALESCE(c.descricao, co.descricao) AS cnae_descricao, \
               NULLIF(CONCAT_WS(', ', NULLIF(TRIM(CONCAT_WS(' ', e.tipo_logradouro, e.logradouro)), ''), e.numero, \
                 e.complemento), '') AS endereco, \
               e.bairro, e.cep, mu.nome AS cidade, e.uf, m.porte, m.capital_social, e.data_inicio AS data_abertura, \
               e.telefone1, e.telefone2, e.email, \
               (SELECT jsonb_agg(jsonb_build_object('nome', s.nome, 'qualificacao', s.qualificacao, 'tipo', s.tipo)) \
                  FROM receita_socio s WHERE s.cnpj_basico = e.cnpj_basico) AS socios \
             FROM receita_estabelecimento e \
             LEFT JOIN receita_empresa m ON m.cnpj_basico = e.cnpj_basico \
             LEFT JOIN receita_cnae c ON c.codigo = e.cnae_principal LEFT JOIN cnae co ON co.codigo = e.cnae_principal \
             LEFT JOIN receita_municipio mu ON mu.codigo = e.municipio \
             WHERE e.cnpj_basico = left($1, 8)::int \
             ORDER BY (e.cnpj = $1) DESC, e.matriz DESC, e.cnpj LIMIT 1",
        )
        .bind(cnpj)
        .fetch_optional(db)
        .await?)
    }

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
