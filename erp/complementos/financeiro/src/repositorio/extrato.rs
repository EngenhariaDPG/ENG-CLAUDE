//! O SQL do extrato importado (OFX), dos lançamentos dele e do que a conciliação procura: os
//! títulos em aberto e as baixas da conta que ainda não estão ligadas a um lançamento.

use crate::conciliacao::ofx::{ExtratoOfx, LancamentoOfx};
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::banco::{Db, Tx};
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Um lançamento do extrato, com a baixa a que está ligado (se estiver).
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow)]
pub struct ItemExtrato {
    /// Id.
    pub id: i64,
    /// A conta.
    pub conta_id: i64,
    /// O dia.
    pub data: NaiveDate,
    /// O valor (positivo entra, negativo sai).
    #[ts(type = "string")]
    pub valor: Decimal,
    /// A descrição do banco.
    pub descricao: String,
    /// A baixa ligada (conciliado).
    pub baixa_id: Option<i64>,
    /// O título da baixa ligada.
    pub titulo_id: Option<i64>,
    /// O código do título da baixa ligada.
    pub titulo_codigo: Option<String>,
    /// Quando foi posto de lado.
    pub ignorado_em: Option<NaiveDateTime>,
    /// Por quê.
    pub ignorado_motivo: Option<String>,
}

/// Um título em aberto que pode ser o lançamento.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct CandidatoTitulo {
    /// Id.
    pub id: i64,
    /// Código.
    pub codigo: String,
    /// `receber` ou `pagar`.
    pub tipo: String,
    /// Cliente ou fornecedor.
    pub pessoa: String,
    /// O que é.
    pub descricao: String,
    /// Vencimento.
    pub vencimento: NaiveDate,
    /// O que falta.
    #[ts(type = "string")]
    pub saldo: Decimal,
}

/// Uma baixa da conta ainda sem lançamento do extrato.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct CandidatoBaixa {
    /// Id da baixa.
    pub id: i64,
    /// O título.
    pub titulo_id: i64,
    /// Código do título.
    pub codigo: String,
    /// `receber` ou `pagar`.
    pub tipo: String,
    /// Cliente ou fornecedor.
    pub pessoa: String,
    /// O dia da baixa.
    pub data: NaiveDate,
    /// O que passou pela conta (valor + juros + multa).
    #[ts(type = "string")]
    pub total: Decimal,
}

/// O último extrato importado de uma conta: (até, saldo final).
pub type UltimoExtrato = (Option<NaiveDate>, Option<Decimal>);

const ITEM: &str = "SELECT i.id, i.conta_id, i.data, i.valor, i.descricao, i.baixa_id, b.titulo_id, t.codigo AS titulo_codigo, \
    i.ignorado_em, i.ignorado_motivo FROM extrato_item i LEFT JOIN baixa b ON b.id = i.baixa_id \
    LEFT JOIN titulo t ON t.id = b.titulo_id";

/// O SQL do extrato.
pub struct Extratos;

impl Extratos {
    /// Grava o extrato e os lançamentos novos (o que já foi importado, pelo `FITID`, fica de fora).
    /// Devolve (id do extrato, novos, repetidos).
    pub async fn importar(
        tx: &mut Tx<'_>,
        conta_id: i64,
        arquivo: &str,
        e: &ExtratoOfx,
    ) -> Resultado<(i64, usize, usize)> {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO extrato (conta_id, arquivo, de, ate, saldo_final) VALUES ($1,$2,$3,$4,$5) RETURNING id",
        )
        .bind(conta_id)
        .bind(arquivo)
        .bind(e.de)
        .bind(e.ate)
        .bind(e.saldo_final)
        .fetch_one(&mut **tx)
        .await?;
        let mut novos = 0;
        for l in &e.lancamentos {
            novos += Self::inserir(tx, id, conta_id, l).await? as usize;
        }
        let repetidos = e.lancamentos.len() - novos;
        sqlx::query("UPDATE extrato SET novos=$2, repetidos=$3 WHERE id=$1")
            .bind(id)
            .bind(novos as i32)
            .bind(repetidos as i32)
            .execute(&mut **tx)
            .await?;
        Ok((id, novos, repetidos))
    }

    /// Um lançamento; falso se já existia.
    async fn inserir(
        tx: &mut Tx<'_>,
        extrato: i64,
        conta: i64,
        l: &LancamentoOfx,
    ) -> Resultado<bool> {
        let r = sqlx::query(
            "INSERT INTO extrato_item (extrato_id, conta_id, fitid, data, valor, descricao) VALUES ($1,$2,$3,$4,$5,$6) \
             ON CONFLICT (conta_id, fitid) DO NOTHING",
        )
        .bind(extrato)
        .bind(conta)
        .bind(&l.fitid)
        .bind(l.data)
        .bind(l.valor)
        .bind(&l.descricao)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected() == 1)
    }

    /// Os lançamentos da conta: os pendentes (todos) e os últimos 60 resolvidos.
    pub async fn itens(db: &Db, conta_id: i64) -> Resultado<Vec<ItemExtrato>> {
        Ok(sqlx::query_as(&format!(
            "({ITEM} WHERE i.conta_id=$1 AND i.baixa_id IS NULL AND i.ignorado_em IS NULL ORDER BY i.data, i.id) \
             UNION ALL ({ITEM} WHERE i.conta_id=$1 AND (i.baixa_id IS NOT NULL OR i.ignorado_em IS NOT NULL) \
             ORDER BY i.data DESC, i.id DESC LIMIT 60)"
        ))
        .bind(conta_id)
        .fetch_all(db)
        .await?)
    }

    /// O lançamento `id`, travado.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<ItemExtrato> {
        sqlx::query_as(&format!("{ITEM} WHERE i.id=$1 FOR UPDATE OF i"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Lançamento do extrato".into()))
    }

    /// Liga o lançamento à baixa.
    pub async fn ligar(tx: &mut Tx<'_>, id: i64, baixa: i64) -> Resultado<()> {
        sqlx::query("UPDATE extrato_item SET baixa_id=$2, ignorado_em=NULL, ignorado_motivo=NULL WHERE id=$1")
            .bind(id)
            .bind(baixa)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Põe o lançamento de lado, com o motivo.
    pub async fn ignorar(tx: &mut Tx<'_>, id: i64, motivo: &str) -> Resultado<()> {
        sqlx::query(
            "UPDATE extrato_item SET ignorado_em=LOCALTIMESTAMP(3), ignorado_motivo=$2 WHERE id=$1",
        )
        .bind(id)
        .bind(motivo)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Volta o lançamento a pendente (a baixa, se havia, continua valendo).
    pub async fn soltar(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE extrato_item SET baixa_id=NULL, ignorado_em=NULL, ignorado_motivo=NULL WHERE id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Solta o lançamento ligado a uma baixa (a baixa foi estornada).
    pub async fn soltar_baixa(tx: &mut Tx<'_>, baixa: i64) -> Resultado<()> {
        sqlx::query("UPDATE extrato_item SET baixa_id=NULL WHERE baixa_id=$1")
            .bind(baixa)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Os títulos em aberto (os candidatos a um lançamento).
    pub async fn titulos_abertos(db: &Db) -> Resultado<Vec<CandidatoTitulo>> {
        Ok(sqlx::query_as(
            "SELECT t.id, t.codigo, t.tipo, t.pessoa, t.descricao, t.vencimento, \
             (t.valor - t.retencoes - coalesce((SELECT sum(b.valor + b.desconto) FROM baixa b \
               WHERE b.titulo_id = t.id AND b.estornada_em IS NULL), 0))::numeric(12,2) AS saldo \
             FROM titulo t WHERE t.status IN ('aberto', 'parcial') ORDER BY t.vencimento",
        )
        .fetch_all(db)
        .await?)
    }

    /// As baixas que valem na conta e ainda não têm lançamento ligado.
    pub async fn baixas_soltas(db: &Db, conta_id: i64) -> Resultado<Vec<CandidatoBaixa>> {
        Ok(sqlx::query_as(
            "SELECT b.id, b.titulo_id, t.codigo, t.tipo, t.pessoa, b.data, (b.valor + b.juros + b.multa)::numeric(12,2) AS total \
             FROM baixa b JOIN titulo t ON t.id = b.titulo_id \
             WHERE b.conta_id=$1 AND b.estornada_em IS NULL \
               AND NOT EXISTS (SELECT 1 FROM extrato_item i WHERE i.baixa_id = b.id) ORDER BY b.data",
        )
        .bind(conta_id)
        .fetch_all(db)
        .await?)
    }

    /// A baixa `id` pode ser ligada? (conta dela, vale, e não está ligada a outro lançamento).
    pub async fn baixa_livre(tx: &mut Tx<'_>, baixa: i64, conta: i64) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM baixa b WHERE b.id=$1 AND b.conta_id=$2 AND b.estornada_em IS NULL \
             AND NOT EXISTS (SELECT 1 FROM extrato_item i WHERE i.baixa_id = b.id))",
        )
        .bind(baixa)
        .bind(conta)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// O último extrato da conta.
    pub async fn ultimo(db: &Db, conta_id: i64) -> Resultado<UltimoExtrato> {
        Ok(sqlx::query_as(
            "SELECT ate, saldo_final FROM extrato WHERE conta_id=$1 ORDER BY ate DESC NULLS LAST, id DESC LIMIT 1",
        )
        .bind(conta_id)
        .fetch_optional(db)
        .await?
        .unwrap_or((None, None)))
    }

    /// A conta existe e não está arquivada?
    pub async fn conta_ativa(db: &Db, conta_id: i64) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM conta WHERE id=$1 AND arquivado_em IS NULL)",
        )
        .bind(conta_id)
        .fetch_one(db)
        .await?)
    }
}
