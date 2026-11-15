//! O SQL dos relatórios: os movimentos do DRE (pela competência dos títulos ou pelo caixa das
//! baixas), os atrasados com o último contato de cobrança e o registro de cada contato.

use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::banco::{Db, Tx};
use eng_plataforma::erro::Resultado;
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Um movimento somado do DRE: o mês, o lado, a linha e a categoria, o valor e os juros e multas.
#[derive(Debug, Clone, sqlx::FromRow, PartialEq)]
pub struct MovimentoDre {
    /// O mês (dia 1).
    pub mes: NaiveDate,
    /// `receber` ou `pagar`.
    pub tipo: String,
    /// A linha do DRE da categoria (vazia = sem categoria).
    pub grupo: Option<String>,
    /// O nome da categoria.
    pub categoria: Option<String>,
    /// O valor.
    pub valor: Decimal,
    /// Juros e multas (só pelo caixa).
    pub encargos: Decimal,
}

/// Um título a receber atrasado, com o último contato de cobrança.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct Atrasado {
    /// Id.
    pub id: i64,
    /// Código.
    pub codigo: String,
    /// O cliente.
    pub pessoa: String,
    /// CNPJ ou CPF.
    pub pessoa_documento: Option<String>,
    /// O que é.
    pub descricao: String,
    /// O código no ERP.
    pub referencia: Option<String>,
    /// A nota fiscal.
    pub documento_fiscal: Option<String>,
    /// O vencimento.
    pub vencimento: NaiveDate,
    /// O que falta.
    #[ts(type = "string")]
    pub saldo: Decimal,
    /// O último contato: canal.
    pub ultimo_canal: Option<String>,
    /// Quando.
    pub ultimo_em: Option<NaiveDateTime>,
    /// O que ficou combinado.
    pub ultimo_obs: Option<String>,
    /// O próximo contato combinado.
    pub proximo_contato: Option<NaiveDate>,
}

/// Um contato de cobrança.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow)]
pub struct ContatoCobranca {
    /// Id.
    pub id: i64,
    /// O título.
    pub titulo_id: i64,
    /// `whatsapp`, `email`, `telefone` ou `outro`.
    pub canal: String,
    /// O que ficou combinado.
    pub obs: Option<String>,
    /// O próximo contato.
    pub proximo_contato: Option<NaiveDate>,
    /// Quando.
    pub criado_em: NaiveDateTime,
}

/// Uma baixa do mês, para o pacote do contador.
#[derive(Debug, Clone, sqlx::FromRow, PartialEq)]
pub struct MovimentoBaixa {
    /// O dia.
    pub data: NaiveDate,
    /// A conta.
    pub conta: String,
    /// `receber` ou `pagar`.
    pub tipo: String,
    /// O código do título.
    pub codigo: String,
    /// Cliente ou fornecedor.
    pub pessoa: String,
    /// O que é.
    pub descricao: String,
    /// O que abateu.
    pub valor: Decimal,
    /// Juros.
    pub juros: Decimal,
    /// Multa.
    pub multa: Decimal,
    /// Desconto.
    pub desconto: Decimal,
    /// Como.
    pub forma: String,
    /// Ligada a um lançamento do extrato.
    pub conciliada: bool,
}

/// O SQL dos relatórios.
pub struct Relatorios;

impl Relatorios {
    /// Os títulos que valem pela competência entre os meses `de` e `ate`.
    pub async fn dre_competencia(
        db: &Db,
        de: NaiveDate,
        ate: NaiveDate,
    ) -> Resultado<Vec<MovimentoDre>> {
        Ok(sqlx::query_as(
            "SELECT t.competencia AS mes, t.tipo, c.grupo, c.nome AS categoria, sum(t.valor)::numeric(14,2) AS valor, \
             0::numeric(14,2) AS encargos FROM titulo t LEFT JOIN categoria c ON c.id = t.categoria_id \
             WHERE t.status <> 'cancelado' AND t.competencia BETWEEN $1 AND $2 GROUP BY 1, 2, 3, 4",
        )
        .bind(de)
        .bind(ate)
        .fetch_all(db)
        .await?)
    }

    /// As baixas que valem pelo mês do pagamento entre os meses `de` e `ate`.
    pub async fn dre_caixa(db: &Db, de: NaiveDate, ate: NaiveDate) -> Resultado<Vec<MovimentoDre>> {
        Ok(sqlx::query_as(
            "SELECT date_trunc('month', b.data)::date AS mes, t.tipo, c.grupo, c.nome AS categoria, \
             sum(b.valor)::numeric(14,2) AS valor, sum(b.juros + b.multa)::numeric(14,2) AS encargos \
             FROM baixa b JOIN titulo t ON t.id = b.titulo_id LEFT JOIN categoria c ON c.id = t.categoria_id \
             WHERE b.estornada_em IS NULL AND b.data BETWEEN $1 AND (($2::date + interval '1 month')::date - 1) \
             GROUP BY 1, 2, 3, 4",
        )
        .bind(de)
        .bind(ate)
        .fetch_all(db)
        .await?)
    }

    /// As baixas que valem com data no mês de `m`.
    pub async fn movimento(db: &Db, m: NaiveDate) -> Resultado<Vec<MovimentoBaixa>> {
        Ok(sqlx::query_as(
            "SELECT b.data, c.nome AS conta, t.tipo, t.codigo, t.pessoa, t.descricao, b.valor, b.juros, b.multa, b.desconto, \
             b.forma, EXISTS (SELECT 1 FROM extrato_item i WHERE i.baixa_id = b.id) AS conciliada \
             FROM baixa b JOIN titulo t ON t.id = b.titulo_id JOIN conta c ON c.id = b.conta_id \
             WHERE b.estornada_em IS NULL AND b.data BETWEEN $1 AND (($1::date + interval '1 month')::date - 1) \
             ORDER BY b.data, b.id",
        )
        .bind(m)
        .fetch_all(db)
        .await?)
    }

    /// Os títulos a receber vencidos antes de `hoje`, com o último contato de cobrança.
    pub async fn atrasados(db: &Db, hoje: NaiveDate) -> Resultado<Vec<Atrasado>> {
        Ok(sqlx::query_as(
            "SELECT t.id, t.codigo, t.pessoa, t.pessoa_documento, t.descricao, t.referencia, t.documento_fiscal, t.vencimento, \
             (t.valor - t.retencoes - coalesce((SELECT sum(b.valor + b.desconto) FROM baixa b \
               WHERE b.titulo_id = t.id AND b.estornada_em IS NULL), 0))::numeric(12,2) AS saldo, \
             u.canal AS ultimo_canal, u.criado_em AS ultimo_em, u.obs AS ultimo_obs, u.proximo_contato \
             FROM titulo t LEFT JOIN LATERAL (SELECT canal, criado_em, obs, proximo_contato FROM cobranca \
               WHERE titulo_id = t.id ORDER BY criado_em DESC, id DESC LIMIT 1) u ON TRUE \
             WHERE t.tipo='receber' AND t.status IN ('aberto', 'parcial') AND t.vencimento < $1 \
             ORDER BY t.pessoa, t.vencimento",
        )
        .bind(hoje)
        .fetch_all(db)
        .await?)
    }

    /// Registra um contato de cobrança. Devolve o id.
    pub async fn registrar_cobranca(
        tx: &mut Tx<'_>,
        titulo: i64,
        canal: &str,
        obs: Option<&str>,
        proximo: Option<NaiveDate>,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO cobranca (titulo_id, canal, obs, proximo_contato) VALUES ($1,$2,$3,$4) RETURNING id",
        )
        .bind(titulo)
        .bind(canal)
        .bind(obs)
        .bind(proximo)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Os contatos de cobrança do título, do mais novo ao mais velho.
    pub async fn contatos(db: &Db, titulo: i64) -> Resultado<Vec<ContatoCobranca>> {
        Ok(sqlx::query_as(
            "SELECT id, titulo_id, canal, obs, proximo_contato, criado_em FROM cobranca WHERE titulo_id=$1 \
             ORDER BY criado_em DESC, id DESC",
        )
        .bind(titulo)
        .fetch_all(db)
        .await?)
    }

    /// O título é a receber e está em aberto?
    pub async fn cobravel(tx: &mut Tx<'_>, titulo: i64) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM titulo WHERE id=$1 AND tipo='receber' AND status IN ('aberto', 'parcial'))",
        )
        .bind(titulo)
        .fetch_one(&mut **tx)
        .await?)
    }
}
