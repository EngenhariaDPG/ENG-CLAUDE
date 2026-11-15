//! O SQL das notas fiscais (e outros documentos) anexadas aos títulos. O arquivo fica no próprio
//! banco do complemento (até 10 MB cada); arquivar tira de cena sem apagar.

use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::banco::{Db, Tx};
use eng_plataforma::erro::{Erro, Resultado};
use serde::Serialize;
use ts_rs::TS;

/// Um anexo, sem o conteúdo.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow)]
pub struct Anexo {
    /// Id.
    pub id: i64,
    /// O título.
    pub titulo_id: i64,
    /// O nome do arquivo.
    pub nome: String,
    /// O tipo (`application/pdf`).
    pub tipo: String,
    /// O tamanho em bytes.
    pub tamanho: i32,
    /// Quando foi anexado.
    pub criado_em: NaiveDateTime,
}

/// Um anexo da competência, para o pacote do contador: (código do título, nome, conteúdo).
pub type AnexoDoMes = (String, String, Vec<u8>);

/// O SQL dos anexos.
pub struct Anexos;

impl Anexos {
    /// Grava o anexo. Devolve o id.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        titulo: i64,
        nome: &str,
        tipo: &str,
        conteudo: &[u8],
        sha256: &str,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO anexo (titulo_id, nome, tipo, tamanho, sha256, conteudo) VALUES ($1,$2,$3,$4,$5,$6) RETURNING id",
        )
        .bind(titulo)
        .bind(nome)
        .bind(tipo)
        .bind(conteudo.len() as i32)
        .bind(sha256)
        .bind(conteudo)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Os anexos do título que valem.
    pub async fn listar(db: &Db, titulo: i64) -> Resultado<Vec<Anexo>> {
        Ok(sqlx::query_as(
            "SELECT id, titulo_id, nome, tipo, tamanho, criado_em FROM anexo WHERE titulo_id=$1 AND arquivado_em IS NULL \
             ORDER BY criado_em, id",
        )
        .bind(titulo)
        .fetch_all(db)
        .await?)
    }

    /// O conteúdo do anexo `id`: (nome, tipo, bytes).
    pub async fn conteudo(db: &Db, id: i64) -> Resultado<(String, String, Vec<u8>)> {
        sqlx::query_as(
            "SELECT nome, tipo, conteudo FROM anexo WHERE id=$1 AND arquivado_em IS NULL",
        )
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Anexo".into()))
    }

    /// Os anexos dos títulos de uma competência (os cancelados ficam de fora).
    pub async fn da_competencia(db: &Db, comp: NaiveDate) -> Resultado<Vec<AnexoDoMes>> {
        Ok(sqlx::query_as(
            "SELECT t.codigo, a.nome, a.conteudo FROM anexo a JOIN titulo t ON t.id = a.titulo_id \
             WHERE a.arquivado_em IS NULL AND t.competencia=$1 AND t.status <> 'cancelado' ORDER BY t.codigo, a.id",
        )
        .bind(comp)
        .fetch_all(db)
        .await?)
    }

    /// O título existe?
    pub async fn titulo_existe(tx: &mut Tx<'_>, titulo: i64) -> Resultado<bool> {
        Ok(
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM titulo WHERE id=$1)")
                .bind(titulo)
                .fetch_one(&mut **tx)
                .await?,
        )
    }
}
