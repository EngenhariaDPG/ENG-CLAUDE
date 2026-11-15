//! SQL dos números por canal: oportunidades, propostas e vendas agrupadas pelo canal da origem
//! comercial, leads contatados, contatos que chegaram, custo dos canais e renovações da carteira
//! (leituras de apoio de campanha, entrada, custo_canal e carteira_item).

use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use sqlx::FromRow;

/// O canal de cada origem comercial, em SQL (a mesma regra de `canal_da_origem`).
const SQL_CANAL: &str = "CASE COALESCE(o.origem_comercial,'outro') \
    WHEN 'campanha' THEN 'ativa' WHEN 'procura' THEN 'inbound' \
    WHEN 'indicacao' THEN 'indicacao' WHEN 'parceiro' THEN 'indicacao' \
    WHEN 'licitacao' THEN 'licitacao' \
    WHEN 'cliente_antigo' THEN 'carteira' WHEN 'renovacao' THEN 'carteira' WHEN 'recorrente' THEN 'carteira' \
    ELSE 'outro' END";

/// Uma linha por canal com o funil do período.
#[derive(Debug, Clone, FromRow, Default, PartialEq)]
pub struct LinhaCanal {
    /// Canal (ativa, inbound, indicacao, licitacao, carteira, outro).
    pub canal: String,
    /// Oportunidades criadas no período.
    pub oportunidades: i64,
    /// Oportunidades com proposta enviada no período.
    pub propostas: i64,
    /// Ganhas no período.
    pub ganhas: i64,
    /// Perdidas no período.
    pub perdidas: i64,
    /// Valor ganho no período.
    pub valor: Decimal,
    /// Média de dias da criação ao ganho.
    pub dias: Option<f64>,
}

/// Todo o SQL dos números por canal.
pub struct NumerosCanais;

impl NumerosCanais {
    /// O funil de cada canal desde `desde`.
    pub async fn funil(db: &Db, desde: NaiveDate) -> Resultado<Vec<LinhaCanal>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {SQL_CANAL} AS canal, \
             COUNT(*) FILTER (WHERE o.criado_em >= $1) AS oportunidades, \
             COUNT(*) FILTER (WHERE EXISTS (SELECT 1 FROM proposta p WHERE p.oportunidade_id=o.id AND p.enviada_em >= $1)) AS propostas, \
             COUNT(*) FILTER (WHERE o.estagio='ganha' AND o.fechada_em >= $1) AS ganhas, \
             COUNT(*) FILTER (WHERE o.estagio='perdida' AND o.fechada_em >= $1) AS perdidas, \
             COALESCE(SUM(o.valor_estimado) FILTER (WHERE o.estagio='ganha' AND o.fechada_em >= $1), 0) AS valor, \
             CAST(AVG(o.fechada_em::date - o.criado_em::date) FILTER (WHERE o.estagio='ganha' AND o.fechada_em >= $1) AS DOUBLE PRECISION) AS dias \
             FROM oportunidade o WHERE o.arquivado_em IS NULL \
             AND (o.criado_em >= $1 OR o.fechada_em >= $1 OR EXISTS (SELECT 1 FROM proposta p WHERE p.oportunidade_id=o.id AND p.enviada_em >= $1)) \
             GROUP BY 1"
        ))
        .bind(desde)
        .fetch_all(db)
        .await?)
    }

    /// Leads contatados (primeiro contato) desde `desde`: os contatos da prospecção ativa.
    pub async fn leads_contatados(db: &Db, desde: NaiveDate) -> Resultado<i64> {
        Ok(
            sqlx::query_scalar("SELECT COUNT(*) FROM campanha_lead WHERE contatado_em >= $1")
                .bind(desde)
                .fetch_one(db)
                .await?,
        )
    }

    /// Contatos que chegaram (entradas) desde `desde`: os contatos do inbound.
    pub async fn entradas(db: &Db, desde: NaiveDate) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COUNT(*) FROM entrada WHERE criado_em >= $1 AND arquivado_em IS NULL",
        )
        .bind(desde)
        .fetch_one(db)
        .await?)
    }

    /// Quanto custaram os canais de entrada (anúncios) nos meses do período.
    pub async fn custo_inbound(db: &Db, desde: NaiveDate) -> Resultado<Decimal> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE(SUM(valor), 0) FROM custo_canal WHERE mes >= date_trunc('month', $1::date)",
        )
        .bind(desde)
        .fetch_one(db)
        .await?)
    }

    /// Renovações esperadas da carteira até `ate`: itens entregues (ou em renovação) que vencem
    /// entre hoje e `ate`.
    pub async fn renovacoes_ate(db: &Db, ate: NaiveDate) -> Resultado<Decimal> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE(SUM(valor), 0) FROM carteira_item WHERE arquivado_em IS NULL \
             AND situacao IN ('entregue','renovacao') AND vence_em >= CURRENT_DATE AND vence_em <= $1",
        )
        .bind(ate)
        .fetch_one(db)
        .await?)
    }

    /// Receita recorrente por mês (contratos recorrentes ativos da carteira).
    pub async fn recorrente_mensal(db: &Db) -> Resultado<Decimal> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE(SUM(valor_mensal), 0) FROM carteira_item WHERE arquivado_em IS NULL AND recorrente \
             AND situacao IN ('entregue','renovacao','a_entregar')",
        )
        .fetch_one(db)
        .await?)
    }

    /// Vendido entre as datas que veio da carteira (renovação, cliente antigo, recorrente).
    pub async fn vendido_carteira(
        db: &Db,
        inicio: NaiveDate,
        fim: NaiveDate,
    ) -> Resultado<Decimal> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE(SUM(valor_estimado), 0) FROM oportunidade WHERE estagio='ganha' AND arquivado_em IS NULL \
             AND origem_comercial IN ('renovacao','cliente_antigo','recorrente') \
             AND fechada_em >= $1 AND fechada_em < $2::date + INTERVAL '1 day'",
        )
        .bind(inicio)
        .bind(fim)
        .fetch_one(db)
        .await?)
    }
}
