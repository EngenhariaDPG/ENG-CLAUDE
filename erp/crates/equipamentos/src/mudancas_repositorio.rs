//! Repositório das mudanças do celular: o SQL da tabela `equipamento.mudanca_campo` (migração 0013). As
//! regras ficam em `mudancas.rs` (sem banco) e `mudancas_servico.rs`.

use crate::mudancas::{Mudanca, MudancaRecebida};
use chrono::NaiveDateTime;
use eng_plataforma::erro::Resultado;
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use sqlx::types::Json;

/// A mudança como está no banco.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaMudanca {
    /// Id.
    pub id: i64,
    /// O identificador do celular.
    pub uuid: String,
    /// A mudança (o JSON inteiro, com o tipo).
    pub dados: Json<Mudanca>,
    /// Quando o RT fez a mudança no celular.
    pub feita_em: NaiveDateTime,
    /// espera, aceita ou recusada.
    pub situacao: String,
    /// O id gravado no ERP (aceita).
    pub resultado_id: Option<i64>,
    /// Quando o RT aceitou ou recusou.
    pub resolvida_em: Option<NaiveDateTime>,
    /// Quando chegou ao ERP.
    pub criado_em: NaiveDateTime,
}

const SELECT: &str =
    "SELECT id, uuid, dados, feita_em, situacao, resultado_id, resolvida_em, criado_em \
    FROM equipamento.mudanca_campo";

/// Todo o SQL das mudanças do celular.
pub struct Mudancas;

impl Mudancas {
    /// Guarda a mudança; devolve o id, ou nada quando o mesmo `uuid` já chegou antes.
    pub async fn inserir(tx: &mut Tx<'_>, r: &MudancaRecebida) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "INSERT INTO equipamento.mudanca_campo (uuid, tipo, local_id, dados, feita_em) \
             VALUES ($1, $2, $3, $4, $5) ON CONFLICT (uuid) DO NOTHING RETURNING id",
        )
        .bind(&r.uuid)
        .bind(r.mudanca.tipo())
        .bind(r.mudanca.local_id())
        .bind(Json(&r.mudanca))
        .bind(r.feita_em)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// O `uuid` da mudança que já usa o id provisório (outro celular sorteou o mesmo número).
    pub async fn dono_do_local(tx: &mut Tx<'_>, local_id: i64) -> Resultado<Option<String>> {
        Ok(
            sqlx::query_scalar("SELECT uuid FROM equipamento.mudanca_campo WHERE local_id = $1")
                .bind(local_id)
                .fetch_optional(&mut **tx)
                .await?,
        )
    }

    /// As que esperam (todas = também as resolvidas, as 300 mais novas), na ordem em que chegaram.
    pub async fn listar(db: &Db, todas: bool) -> Resultado<Vec<LinhaMudanca>> {
        let sql = if todas {
            format!("SELECT * FROM ({SELECT} ORDER BY id DESC LIMIT 300) x ORDER BY id")
        } else {
            format!("{SELECT} WHERE situacao = 'espera' ORDER BY id")
        };
        Ok(sqlx::query_as(&sql).fetch_all(db).await?)
    }

    /// As que esperam, travadas (aceitar e recusar olham as dependências com a lista parada).
    pub async fn espera_travadas(tx: &mut Tx<'_>) -> Resultado<Vec<LinhaMudanca>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT} WHERE situacao = 'espera' ORDER BY id FOR UPDATE"
        ))
        .fetch_all(&mut **tx)
        .await?)
    }

    /// A situação e o id gravado da mudança nova com este id provisório.
    pub async fn do_local(
        tx: &mut Tx<'_>,
        local_id: i64,
    ) -> Resultado<Option<(String, Option<i64>)>> {
        Ok(sqlx::query_as(
            "SELECT situacao, resultado_id FROM equipamento.mudanca_campo WHERE local_id = $1",
        )
        .bind(local_id)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// Marca a mudança como aceita (com o id gravado) ou recusada.
    pub async fn resolver(
        tx: &mut Tx<'_>,
        id: i64,
        situacao: &str,
        resultado_id: Option<i64>,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.mudanca_campo SET situacao = $2, resultado_id = $3, \
             resolvida_em = LOCALTIMESTAMP(3) WHERE id = $1 AND situacao = 'espera'",
        )
        .bind(id)
        .bind(situacao)
        .bind(resultado_id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Quantas esperam a importação (o Hoje mostra).
    pub async fn contar_espera(db: &Db) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "SELECT count(*) FROM equipamento.mudanca_campo WHERE situacao = 'espera'",
        )
        .fetch_one(db)
        .await?)
    }

    /// A situação das mudanças que o celular ainda pode ter guardadas: as que esperam e as resolvidas nos
    /// últimos 90 dias (uuid, situação, id provisório, id gravado).
    pub async fn situacoes_recentes(
        db: &Db,
    ) -> Resultado<Vec<(String, String, Option<i64>, Option<i64>)>> {
        Ok(sqlx::query_as(
            "SELECT uuid, situacao, local_id, resultado_id FROM equipamento.mudanca_campo \
             WHERE situacao = 'espera' OR resolvida_em > LOCALTIMESTAMP(3) - INTERVAL '90 days' ORDER BY id",
        )
        .fetch_all(db)
        .await?)
    }
}
