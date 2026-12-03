//! Repositório do laudo técnico (fase 12, migração 0017): só o SQL. As regras ficam em `laudos.rs`.

use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use sqlx::types::Json;

/// O laudo como está no banco.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaLaudo {
    /// Id.
    pub id: i64,
    /// O número (LAU-2026-0001).
    pub codigo: String,
    /// A inspeção de onde veio.
    pub inspecao_id: i64,
    /// O equipamento.
    pub equipamento_id: i64,
    /// apto, apto_com_restricao ou inapto.
    pub conclusao: String,
    /// O parecer.
    pub parecer: String,
    /// As recomendações, na ordem.
    pub recomendacoes: Json<Vec<String>>,
    /// O documento do cliente com o PDF.
    pub documento_id: Option<i64>,
    /// A data da última emissão.
    pub emitido_em: NaiveDate,
    /// Quantas vezes foi emitido (a revisão do documento).
    pub emissoes: i32,
}

const SELECT_LAUDO: &str =
    "SELECT id, codigo, inspecao_id, equipamento_id, conclusao, parecer, recomendacoes, \
    documento_id, emitido_em, emissoes FROM equipamento.laudo";

/// O que o laudo grava ao emitir.
pub struct Emissao<'a> {
    /// apto, apto_com_restricao ou inapto.
    pub conclusao: &'a str,
    /// O parecer.
    pub parecer: &'a str,
    /// As recomendações.
    pub recomendacoes: &'a [String],
    /// A data da emissão.
    pub emitido_em: NaiveDate,
}

/// O SQL dos laudos.
pub struct Laudos;

impl Laudos {
    /// O laudo da inspeção (vazio = ainda não emitido).
    pub async fn da_inspecao(db: &Db, inspecao_id: i64) -> Resultado<Option<LinhaLaudo>> {
        Ok(
            sqlx::query_as(&format!("{SELECT_LAUDO} WHERE inspecao_id=$1"))
                .bind(inspecao_id)
                .fetch_optional(db)
                .await?,
        )
    }

    /// O laudo da inspeção travado até o fim da transação.
    pub async fn travar_da_inspecao(
        tx: &mut Tx<'_>,
        inspecao_id: i64,
    ) -> Resultado<Option<LinhaLaudo>> {
        Ok(
            sqlx::query_as(&format!("{SELECT_LAUDO} WHERE inspecao_id=$1 FOR UPDATE"))
                .bind(inspecao_id)
                .fetch_optional(&mut **tx)
                .await?,
        )
    }

    /// Os laudos do equipamento, do mais novo ao mais antigo.
    pub async fn do_equipamento(db: &Db, equipamento_id: i64) -> Resultado<Vec<LinhaLaudo>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_LAUDO} WHERE equipamento_id=$1 ORDER BY emitido_em DESC, id DESC"
        ))
        .bind(equipamento_id)
        .fetch_all(db)
        .await?)
    }

    /// Grava o laudo novo; devolve o id.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        codigo: &str,
        inspecao_id: i64,
        equipamento_id: i64,
        e: &Emissao<'_>,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO equipamento.laudo (codigo, inspecao_id, equipamento_id, conclusao, parecer, recomendacoes, \
             emitido_em) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
        )
        .bind(codigo)
        .bind(inspecao_id)
        .bind(equipamento_id)
        .bind(e.conclusao)
        .bind(e.parecer)
        .bind(Json(e.recomendacoes))
        .bind(e.emitido_em)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Emite de novo: a conclusão, o parecer e as recomendações novos, e mais uma emissão.
    pub async fn reemitir(tx: &mut Tx<'_>, id: i64, e: &Emissao<'_>) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.laudo SET conclusao=$2, parecer=$3, recomendacoes=$4, emitido_em=$5, \
             emissoes = emissoes + 1, atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(e.conclusao)
        .bind(e.parecer)
        .bind(Json(e.recomendacoes))
        .bind(e.emitido_em)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Liga o documento do cliente (a primeira emissão).
    pub async fn ligar_documento(tx: &mut Tx<'_>, id: i64, documento_id: i64) -> Resultado<()> {
        sqlx::query("UPDATE equipamento.laudo SET documento_id=$2 WHERE id=$1")
            .bind(id)
            .bind(documento_id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}
