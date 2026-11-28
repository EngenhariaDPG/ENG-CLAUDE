//! Repositório da conferência no CNO (fase 9, F9-R02): o SQL das colunas `cno_*` da obra e dos ajustes
//! (migração 0014). As regras ficam em `cno.rs`.

use crate::cno::NoCno;
use chrono::NaiveDateTime;
use eng_plataforma::erro::Resultado;
use eng_plataforma::Tx;
use eng_sistema::db::Db;

/// O estado da conferência guardado nos ajustes.
#[derive(Debug, Clone, sqlx::FromRow, Default)]
pub struct LinhaConferencia {
    /// A última conferência que deu certo.
    pub cno_conferido_em: Option<NaiveDateTime>,
    /// A versão do arquivo da Receita (o `Last-Modified`).
    pub cno_versao: Option<String>,
    /// O erro da última tentativa.
    pub cno_erro: Option<String>,
    /// Quando foi o erro.
    pub cno_erro_em: Option<NaiveDateTime>,
}

/// Uma obra parada no CNO com equipamento dentro (o aviso do Hoje).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaParada {
    /// A obra.
    pub id: i64,
    /// O nome.
    pub nome: String,
    /// O número do CNO.
    pub cno: String,
    /// O que a conferência achou.
    #[sqlx(flatten)]
    pub no_cno: NoCno,
    /// Quantos equipamentos estão nela agora.
    pub equipamentos: i64,
}

const COLUNAS: &str =
    "o.cno_achado, o.cno_situacao, o.cno_situacao_data, o.cno_inicio, o.cno_responsavel, \
    o.cno_responsavel_cnpj, o.cno_conferido_em";

/// Todo o SQL da conferência no CNO.
pub struct Cnos;

impl Cnos {
    /// As obras em andamento com o número do CNO (id e número).
    pub async fn com_numero(db: &Db) -> Resultado<Vec<(i64, String)>> {
        Ok(sqlx::query_as("SELECT id, cno FROM equipamento.obra WHERE cno IS NOT NULL AND arquivado_em IS NULL ORDER BY id")
            .fetch_all(db)
            .await?)
    }

    /// O que a obra tem agora (travada até o fim da transação).
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<NoCno> {
        Ok(sqlx::query_as(&format!(
            "SELECT {COLUNAS} FROM equipamento.obra o WHERE o.id = $1 FOR UPDATE"
        ))
        .bind(id)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Grava o que a conferência achou.
    pub async fn gravar(tx: &mut Tx<'_>, id: i64, n: &NoCno) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.obra SET cno_achado=$2, cno_situacao=$3, cno_situacao_data=$4, cno_inicio=$5, \
             cno_responsavel=$6, cno_responsavel_cnpj=$7, cno_conferido_em=$8 WHERE id=$1",
        )
        .bind(id)
        .bind(n.achado)
        .bind(&n.situacao)
        .bind(n.situacao_data)
        .bind(n.inicio)
        .bind(&n.responsavel)
        .bind(&n.responsavel_cnpj)
        .bind(n.conferido_em)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// O estado da conferência.
    pub async fn conferencia(db: &Db) -> Resultado<LinhaConferencia> {
        Ok(sqlx::query_as("SELECT cno_conferido_em, cno_versao, cno_erro, cno_erro_em FROM equipamento.ajuste WHERE id=1")
            .fetch_optional(db)
            .await?
            .unwrap_or_default())
    }

    /// Anota a conferência que deu certo (o erro anterior some).
    pub async fn deu_certo(tx: &mut Tx<'_>, versao: Option<&str>) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.ajuste SET cno_conferido_em=LOCALTIMESTAMP(3), cno_versao=$1, cno_erro=NULL, \
             cno_erro_em=NULL WHERE id=1",
        )
        .bind(versao)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Anota o erro da tentativa (a última conferência boa continua valendo).
    pub async fn deu_erro(db: &Db, erro: &str) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.ajuste SET cno_erro=$1, cno_erro_em=LOCALTIMESTAMP(3) WHERE id=1",
        )
        .bind(erro)
        .execute(db)
        .await?;
        Ok(())
    }

    /// As obras com equipamento que pararam, acabaram ou não estão no CNO (o Hoje).
    pub async fn paradas_com_equipamento(db: &Db) -> Resultado<Vec<LinhaParada>> {
        Ok(sqlx::query_as(&format!(
            "SELECT * FROM (SELECT o.id, o.nome, o.cno, {COLUNAS}, \
               (SELECT count(*) FROM equipamento.estadia s WHERE s.obra_id = o.id AND s.saida IS NULL) AS equipamentos \
             FROM equipamento.obra o WHERE o.arquivado_em IS NULL AND o.cno IS NOT NULL \
               AND (o.cno_achado = false OR (o.cno_achado AND o.cno_situacao <> 'ativa'))) x \
             WHERE equipamentos > 0 ORDER BY nome"
        ))
        .fetch_all(db)
        .await?)
    }
}
