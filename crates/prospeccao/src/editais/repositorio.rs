//! Repositório dos editais: todo o SQL de `edital`.

use super::{Edital, FiltroEditais};
use chrono::NaiveDateTime;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::{self, Db};
use rust_decimal::Decimal;
use sqlx::types::Json;
use sqlx::QueryBuilder;

/// Todo o SQL dos editais.
pub struct Editais;

/// Um edital achado na busca, para gravar.
pub struct EditalNovo<'a> {
    /// Número de controle do PNCP.
    pub numero: &'a str,
    /// CNPJ do órgão.
    pub orgao_cnpj: &'a str,
    /// Órgão.
    pub orgao: &'a str,
    /// Município.
    pub municipio: Option<&'a str>,
    /// UF.
    pub uf: Option<&'a str>,
    /// Modalidade.
    pub modalidade: &'a str,
    /// Objeto.
    pub objeto: &'a str,
    /// Valor estimado.
    pub valor: Option<Decimal>,
    /// Encerramento das propostas.
    pub encerra_em: Option<NaiveDateTime>,
    /// Onde abrir.
    pub link: Option<&'a str>,
    /// As palavras que casaram.
    pub palavras: &'a [String],
}

/// As colunas do edital.
const SELECT: &str = "SELECT e.numero, e.orgao_cnpj, e.orgao, e.municipio, e.uf, e.modalidade, e.objeto, e.valor, e.encerra_em, \
    e.link, e.palavras, e.situacao, e.oportunidade_id, o.codigo AS oportunidade_codigo, e.motivo, e.encontrado_em \
    FROM edital e LEFT JOIN oportunidade o ON o.id=e.oportunidade_id";

impl Editais {
    /// Grava (ou atualiza os dados) do edital achado; `true` se é novo. A decisão (situação,
    /// oportunidade, motivo) fica como está.
    pub async fn gravar(db: &Db, e: &EditalNovo<'_>) -> Resultado<bool> {
        let novo: bool = sqlx::query_scalar(
            "INSERT INTO edital (numero, orgao_cnpj, orgao, municipio, uf, modalidade, objeto, valor, encerra_em, link, palavras) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) \
             ON CONFLICT (numero) DO UPDATE SET objeto=EXCLUDED.objeto, valor=EXCLUDED.valor, encerra_em=EXCLUDED.encerra_em, \
             link=EXCLUDED.link, palavras=EXCLUDED.palavras, visto_em=LOCALTIMESTAMP(3) RETURNING (xmax = 0)",
        )
        .bind(e.numero)
        .bind(e.orgao_cnpj)
        .bind(e.orgao)
        .bind(e.municipio)
        .bind(e.uf)
        .bind(e.modalidade)
        .bind(e.objeto)
        .bind(e.valor)
        .bind(e.encerra_em)
        .bind(e.link)
        .bind(Json(e.palavras))
        .fetch_one(db)
        .await?;
        Ok(novo)
    }

    /// Tira do cache os editais ainda sem decisão que a busca completa de `desde` não viu (o
    /// objeto não casa mais com as palavras, ou o edital saiu do PNCP). Devolve quantos.
    pub async fn limpar_nao_vistos(db: &Db, desde: NaiveDateTime) -> Resultado<u64> {
        Ok(
            sqlx::query("DELETE FROM edital WHERE situacao='novo' AND visto_em < $1")
                .bind(desde)
                .execute(db)
                .await?
                .rows_affected(),
        )
    }

    /// O edital pelo número.
    pub async fn buscar(db: &Db, numero: &str) -> Resultado<Edital> {
        sqlx::query_as(&format!("{SELECT} WHERE e.numero=$1"))
            .bind(numero)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Edital".into()))
    }

    /// Muda a situação (e liga a oportunidade ou guarda o motivo); `false` se não mudou.
    pub async fn marcar(
        tx: &mut Tx<'_>,
        numero: &str,
        situacao: &str,
        oportunidade_id: Option<i64>,
        motivo: Option<&str>,
    ) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE edital SET situacao=$1, oportunidade_id=COALESCE($2, oportunidade_id), motivo=$3 \
             WHERE numero=$4 AND situacao<>$1",
        )
        .bind(situacao)
        .bind(oportunidade_id)
        .bind(motivo)
        .bind(numero)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// Os editais com filtro (até 1.000), os que encerram antes primeiro.
    pub async fn listar(db: &Db, f: &FiltroEditais) -> Resultado<Vec<Edital>> {
        let mut q = QueryBuilder::new(SELECT);
        q.push(" WHERE 1=1");
        match db::opcional(&f.situacao) {
            Some(s) => {
                q.push(" AND e.situacao=").push_bind(s);
            }
            None => {
                q.push(" AND e.situacao<>'descartado'");
            }
        }
        if !f.encerrados {
            q.push(" AND (e.encerra_em IS NULL OR e.encerra_em >= LOCALTIMESTAMP(3))");
        }
        if let Some(t) = db::opcional(&f.texto) {
            let like = db::padrao_like(&t);
            q.push(" AND (eng_norm(e.objeto) LIKE ")
                .push_bind(like.clone())
                .push(" OR eng_norm(e.orgao) LIKE ")
                .push_bind(like.clone())
                .push(" OR eng_norm(e.municipio) LIKE ")
                .push_bind(like)
                .push(")");
        }
        q.push(" ORDER BY e.encerra_em NULLS LAST, e.numero LIMIT 1000");
        Ok(q.build_query_as().fetch_all(db).await?)
    }
}
