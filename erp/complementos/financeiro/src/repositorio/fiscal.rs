//! O SQL das tabelas fiscais (regime, faixas do Simples, tributos, retenções, receita anterior) e
//! das somas que a apuração usa (receita pela competência ou pelo caixa, folha, retido nas notas).

use crate::fiscal::modelo::{
    DadosFaixa, DadosReceitaAnterior, DadosRegime, DadosRetencao, DadosTributo, Vigente,
};
use chrono::NaiveDate;
use eng_plataforma::banco::{Db, Tx};
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::types::Json;
use std::collections::BTreeMap;
use ts_rs::TS;

/// O regime a partir de um mês.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct Regime {
    /// Id.
    pub id: i64,
    /// A partir de quando.
    pub vigente_desde: NaiveDate,
    /// `simples` ou `presumido`.
    pub regime: String,
    /// O anexo do Simples.
    pub anexo: Option<String>,
    /// Sujeito ao fator R.
    pub fator_r: bool,
    /// `competencia` ou `caixa`.
    pub apuracao: String,
    /// Início da atividade.
    pub inicio_atividade: Option<NaiveDate>,
    /// Observações.
    pub observacoes: Option<String>,
}

/// Uma faixa do Simples.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct Faixa {
    /// Id.
    pub id: i64,
    /// O anexo.
    pub anexo: String,
    /// 1 a 6.
    pub faixa: i16,
    /// Receita de 12 meses até.
    #[ts(type = "string")]
    pub receita_ate: Decimal,
    /// Alíquota nominal (%).
    #[ts(type = "string")]
    pub aliquota: Decimal,
    /// Parcela a deduzir.
    #[ts(type = "string")]
    pub deduzir: Decimal,
    /// A partir de quando.
    pub vigente_desde: NaiveDate,
}

/// Um tributo sobre a receita.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct Tributo {
    /// Id.
    pub id: i64,
    /// Código.
    pub codigo: String,
    /// Nome.
    pub nome: String,
    /// `simples`, `presumido` ou `todos`.
    pub regime: String,
    /// `mensal` ou `trimestral`.
    pub periodo: String,
    /// Alíquota (%).
    #[ts(type = "string")]
    pub aliquota: Decimal,
    /// Presunção (%).
    #[ts(type = "string")]
    pub presuncao: Decimal,
    /// Só a receita acima deste valor.
    #[ts(type = "string")]
    pub receita_acima: Decimal,
    /// Base que não paga.
    #[ts(type = "string")]
    pub base_isenta: Decimal,
    /// Dia do vencimento.
    pub vence_dia: i16,
    /// A partir de quando.
    pub vigente_desde: NaiveDate,
    /// Observações.
    pub observacoes: Option<String>,
}

/// Uma retenção na nota.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct Retencao {
    /// Id.
    pub id: i64,
    /// Código.
    pub codigo: String,
    /// Nome.
    pub nome: String,
    /// Alíquota (%).
    #[ts(type = "string")]
    pub aliquota: Decimal,
    /// Dispensada até.
    #[ts(type = "string")]
    pub minimo: Decimal,
    /// Vale no Simples.
    pub no_simples: bool,
    /// A partir de quando.
    pub vigente_desde: NaiveDate,
    /// Observações.
    pub observacoes: Option<String>,
}

/// A receita e a folha de um mês de antes do programa.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct ReceitaAnterior {
    /// O mês.
    pub mes: NaiveDate,
    /// A receita.
    #[ts(type = "string")]
    pub receita: Decimal,
    /// A folha.
    #[ts(type = "string")]
    pub folha: Decimal,
}

impl Vigente for Regime {
    fn chave(&self) -> String {
        "regime".into()
    }
    fn desde(&self) -> NaiveDate {
        self.vigente_desde
    }
}
impl Vigente for Faixa {
    fn chave(&self) -> String {
        format!("{}:{}", self.anexo, self.faixa)
    }
    fn desde(&self) -> NaiveDate {
        self.vigente_desde
    }
}
impl Vigente for Tributo {
    fn chave(&self) -> String {
        self.codigo.clone()
    }
    fn desde(&self) -> NaiveDate {
        self.vigente_desde
    }
}
impl Vigente for Retencao {
    fn chave(&self) -> String {
        self.codigo.clone()
    }
    fn desde(&self) -> NaiveDate {
        self.vigente_desde
    }
}

/// O SQL das tabelas fiscais.
pub struct Fiscal;

/// Linha repetida (mesma chave e mesma data) vira erro de validação no campo da data.
fn repetida(e: sqlx::Error) -> Erro {
    match &e {
        sqlx::Error::Database(d) if d.code().as_deref() == Some("23505") => Erro::validacao(
            "vigente_desde",
            "Já existe uma linha igual a partir desse dia: edite aquela ou use outra data",
        ),
        _ => Erro::Banco(e),
    }
}

impl Fiscal {
    /// Os regimes que valem (não arquivados), do mais novo ao mais velho.
    pub async fn regimes(db: &Db) -> Resultado<Vec<Regime>> {
        Ok(sqlx::query_as(
            "SELECT id, vigente_desde, regime, anexo, fator_r, apuracao, inicio_atividade, observacoes \
             FROM regime WHERE arquivado_em IS NULL ORDER BY vigente_desde DESC",
        )
        .fetch_all(db)
        .await?)
    }

    /// Cria (sem `id`) ou grava o regime. Devolve o id.
    pub async fn salvar_regime(
        tx: &mut Tx<'_>,
        id: Option<i64>,
        d: &DadosRegime,
    ) -> Resultado<i64> {
        let sql = match id {
            Some(_) => "UPDATE regime SET vigente_desde=$2, regime=$3, anexo=$4, fator_r=$5, apuracao=$6, \
                        inicio_atividade=$7, observacoes=$8 WHERE id=$1 AND arquivado_em IS NULL RETURNING id",
            None => "INSERT INTO regime (vigente_desde, regime, anexo, fator_r, apuracao, inicio_atividade, observacoes) \
                     SELECT $2,$3,$4,$5,$6,$7,$8 WHERE $1::bigint IS NULL RETURNING id",
        };
        sqlx::query_scalar(sql)
            .bind(id)
            .bind(d.vigente_desde)
            .bind(d.regime.as_str())
            .bind(&d.anexo)
            .bind(d.fator_r)
            .bind(d.apuracao.as_str())
            .bind(d.inicio_atividade)
            .bind(&d.observacoes)
            .fetch_optional(&mut **tx)
            .await
            .map_err(repetida)?
            .ok_or_else(|| Erro::NaoEncontrado("Regime".into()))
    }

    /// As faixas do Simples que valem, por anexo, data e faixa.
    pub async fn faixas(db: &Db) -> Resultado<Vec<Faixa>> {
        Ok(sqlx::query_as(
            "SELECT id, anexo, faixa, receita_ate, aliquota, deduzir, vigente_desde FROM faixa_simples \
             WHERE arquivado_em IS NULL ORDER BY anexo, vigente_desde DESC, faixa",
        )
        .fetch_all(db)
        .await?)
    }

    /// Cria (sem `id`) ou grava uma faixa. Devolve o id.
    pub async fn salvar_faixa(tx: &mut Tx<'_>, id: Option<i64>, d: &DadosFaixa) -> Resultado<i64> {
        let sql = match id {
            Some(_) => "UPDATE faixa_simples SET anexo=$2, faixa=$3, receita_ate=$4, aliquota=$5, deduzir=$6, \
                        vigente_desde=$7 WHERE id=$1 AND arquivado_em IS NULL RETURNING id",
            None => "INSERT INTO faixa_simples (anexo, faixa, receita_ate, aliquota, deduzir, vigente_desde) \
                     SELECT $2,$3,$4,$5,$6,$7 WHERE $1::bigint IS NULL RETURNING id",
        };
        sqlx::query_scalar(sql)
            .bind(id)
            .bind(&d.anexo)
            .bind(d.faixa)
            .bind(d.receita_ate)
            .bind(d.aliquota)
            .bind(d.deduzir)
            .bind(d.vigente_desde)
            .fetch_optional(&mut **tx)
            .await
            .map_err(repetida)?
            .ok_or_else(|| Erro::NaoEncontrado("Faixa".into()))
    }

    /// Os tributos que valem, por código e data.
    pub async fn tributos(db: &Db) -> Resultado<Vec<Tributo>> {
        Ok(sqlx::query_as(
            "SELECT id, codigo, nome, regime, periodo, aliquota, presuncao, receita_acima, base_isenta, vence_dia, \
             vigente_desde, observacoes FROM tributo WHERE arquivado_em IS NULL ORDER BY regime, codigo, vigente_desde DESC",
        )
        .fetch_all(db)
        .await?)
    }

    /// Cria (sem `id`) ou grava um tributo. Devolve o id.
    pub async fn salvar_tributo(
        tx: &mut Tx<'_>,
        id: Option<i64>,
        d: &DadosTributo,
    ) -> Resultado<i64> {
        let sql = match id {
            Some(_) => "UPDATE tributo SET codigo=$2, nome=$3, regime=$4, periodo=$5, aliquota=$6, presuncao=$7, \
                        receita_acima=$8, base_isenta=$9, vence_dia=$10, vigente_desde=$11, observacoes=$12 \
                        WHERE id=$1 AND arquivado_em IS NULL RETURNING id",
            None => "INSERT INTO tributo (codigo, nome, regime, periodo, aliquota, presuncao, receita_acima, base_isenta, \
                     vence_dia, vigente_desde, observacoes) SELECT $2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12 \
                     WHERE $1::bigint IS NULL RETURNING id",
        };
        sqlx::query_scalar(sql)
            .bind(id)
            .bind(&d.codigo)
            .bind(&d.nome)
            .bind(&d.regime)
            .bind(&d.periodo)
            .bind(d.aliquota)
            .bind(d.presuncao)
            .bind(d.receita_acima)
            .bind(d.base_isenta)
            .bind(d.vence_dia)
            .bind(d.vigente_desde)
            .bind(&d.observacoes)
            .fetch_optional(&mut **tx)
            .await
            .map_err(repetida)?
            .ok_or_else(|| Erro::NaoEncontrado("Tributo".into()))
    }

    /// As retenções que valem, por código e data.
    pub async fn retencoes(db: &Db) -> Resultado<Vec<Retencao>> {
        Ok(sqlx::query_as(
            "SELECT id, codigo, nome, aliquota, minimo, no_simples, vigente_desde, observacoes FROM retencao \
             WHERE arquivado_em IS NULL ORDER BY codigo, vigente_desde DESC",
        )
        .fetch_all(db)
        .await?)
    }

    /// Cria (sem `id`) ou grava uma retenção. Devolve o id.
    pub async fn salvar_retencao(
        tx: &mut Tx<'_>,
        id: Option<i64>,
        d: &DadosRetencao,
    ) -> Resultado<i64> {
        let sql = match id {
            Some(_) => "UPDATE retencao SET codigo=$2, nome=$3, aliquota=$4, minimo=$5, no_simples=$6, \
                        vigente_desde=$7, observacoes=$8 WHERE id=$1 AND arquivado_em IS NULL RETURNING id",
            None => "INSERT INTO retencao (codigo, nome, aliquota, minimo, no_simples, vigente_desde, observacoes) \
                     SELECT $2,$3,$4,$5,$6,$7,$8 WHERE $1::bigint IS NULL RETURNING id",
        };
        sqlx::query_scalar(sql)
            .bind(id)
            .bind(&d.codigo)
            .bind(&d.nome)
            .bind(d.aliquota)
            .bind(d.minimo)
            .bind(d.no_simples)
            .bind(d.vigente_desde)
            .bind(&d.observacoes)
            .fetch_optional(&mut **tx)
            .await
            .map_err(repetida)?
            .ok_or_else(|| Erro::NaoEncontrado("Retenção".into()))
    }

    /// A receita anterior cadastrada, do mês mais novo ao mais velho.
    pub async fn receitas_anteriores(db: &Db) -> Resultado<Vec<ReceitaAnterior>> {
        Ok(
            sqlx::query_as("SELECT mes, receita, folha FROM receita_anterior ORDER BY mes DESC")
                .fetch_all(db)
                .await?,
        )
    }

    /// Grava a receita anterior de um mês (o que havia antes, para a auditoria).
    pub async fn salvar_receita_anterior(
        tx: &mut Tx<'_>,
        d: &DadosReceitaAnterior,
    ) -> Resultado<Option<ReceitaAnterior>> {
        let antes = sqlx::query_as(
            "SELECT mes, receita, folha FROM receita_anterior WHERE mes=$1 FOR UPDATE",
        )
        .bind(d.mes)
        .fetch_optional(&mut **tx)
        .await?;
        sqlx::query(
            "INSERT INTO receita_anterior (mes, receita, folha) VALUES ($1,$2,$3) ON CONFLICT (mes) DO UPDATE \
             SET receita=EXCLUDED.receita, folha=EXCLUDED.folha, atualizado_em=LOCALTIMESTAMP(3)",
        )
        .bind(d.mes)
        .bind(d.receita)
        .bind(d.folha)
        .execute(&mut **tx)
        .await?;
        Ok(antes)
    }

    /// A receita de serviços por mês de competência entre `de` e `ate` (os títulos a receber que
    /// valem, sem categoria ou na linha de receita de serviços).
    pub async fn receita_competencia(
        db: &Db,
        de: NaiveDate,
        ate: NaiveDate,
    ) -> Resultado<Vec<(NaiveDate, Decimal)>> {
        Ok(sqlx::query_as(
            "SELECT t.competencia, sum(t.valor)::numeric(14,2) FROM titulo t LEFT JOIN categoria c ON c.id = t.categoria_id \
             WHERE t.tipo='receber' AND t.status <> 'cancelado' AND (c.grupo IS NULL OR c.grupo='receita_servicos') \
               AND t.competencia BETWEEN $1 AND $2 GROUP BY 1",
        )
        .bind(de)
        .bind(ate)
        .fetch_all(db)
        .await?)
    }

    /// A receita de serviços pelo caixa: cada recebimento devolvido ao bruto (o que o cliente reteve
    /// entra junto, na proporção do que foi pago), por mês da baixa.
    pub async fn receita_caixa(
        db: &Db,
        de: NaiveDate,
        ate: NaiveDate,
    ) -> Resultado<Vec<(NaiveDate, Decimal)>> {
        Ok(sqlx::query_as(
            "SELECT date_trunc('month', b.data)::date, sum(b.valor * t.valor / (t.valor - t.retencoes))::numeric(14,2) \
             FROM baixa b JOIN titulo t ON t.id = b.titulo_id LEFT JOIN categoria c ON c.id = t.categoria_id \
             WHERE t.tipo='receber' AND b.estornada_em IS NULL AND (c.grupo IS NULL OR c.grupo='receita_servicos') \
               AND b.data BETWEEN $1 AND (($2::date + interval '1 month')::date - 1) GROUP BY 1",
        )
        .bind(de)
        .bind(ate)
        .fetch_all(db)
        .await?)
    }

    /// A folha (títulos a pagar das categorias da folha) por mês de competência.
    pub async fn folha(
        db: &Db,
        de: NaiveDate,
        ate: NaiveDate,
    ) -> Resultado<Vec<(NaiveDate, Decimal)>> {
        Ok(sqlx::query_as(
            "SELECT t.competencia, sum(t.valor)::numeric(14,2) FROM titulo t JOIN categoria c ON c.id = t.categoria_id \
             WHERE t.tipo='pagar' AND t.status <> 'cancelado' AND c.folha AND t.competencia BETWEEN $1 AND $2 GROUP BY 1",
        )
        .bind(de)
        .bind(ate)
        .fetch_all(db)
        .await?)
    }

    /// O retido nas notas do mês: (total, detalhe se calculado aqui).
    pub async fn retidos(
        db: &Db,
        comp: NaiveDate,
    ) -> Resultado<Vec<(Decimal, Option<Json<BTreeMap<String, Decimal>>>)>> {
        Ok(sqlx::query_as(
            "SELECT retencoes, retencoes_detalhe FROM titulo WHERE tipo='receber' AND status <> 'cancelado' \
             AND competencia=$1 AND retencoes > 0",
        )
        .bind(comp)
        .fetch_all(db)
        .await?)
    }

    /// A primeira categoria de impostos (a dos impostos lançados a pagar).
    pub async fn categoria_impostos(tx: &mut Tx<'_>) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM categoria WHERE grupo='impostos' AND arquivado_em IS NULL ORDER BY id LIMIT 1",
        )
        .fetch_optional(&mut **tx)
        .await?)
    }
}
