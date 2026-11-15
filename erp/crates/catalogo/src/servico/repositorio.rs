//! Repositório do catálogo: todo o SQL de `catalogo.servico`.

use super::modelo::{DadosServico, UnidadeServico};
use chrono::NaiveDateTime;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use sqlx::types::Json;

/// A linha de `servico` (as listas vêm do JSONB).
#[derive(sqlx::FromRow)]
pub struct LinhaServico {
    /// Id.
    pub id: i64,
    codigo: Option<String>,
    nome: String,
    descricao: Option<String>,
    categoria: Option<String>,
    unidade: String,
    preco_base: Option<Decimal>,
    exige_art: bool,
    validade_meses: Option<i16>,
    recorrente: bool,
    periodicidade_meses: Option<i16>,
    checklist: Json<Vec<super::modelo::ItemChecklist>>,
    documentos: Json<Vec<super::modelo::DocumentoServico>>,
    composicao: Json<Vec<super::modelo::ItemComposicao>>,
    /// Quando foi arquivado.
    pub arquivado_em: Option<NaiveDateTime>,
}

impl LinhaServico {
    /// Os dados editáveis do serviço.
    pub fn dados(self) -> Resultado<(i64, DadosServico, Option<NaiveDateTime>)> {
        Ok((
            self.id,
            DadosServico {
                codigo: self.codigo,
                nome: self.nome,
                descricao: self.descricao,
                categoria: self.categoria,
                unidade: UnidadeServico::de_texto(&self.unidade)?,
                preco_base: self.preco_base,
                exige_art: self.exige_art,
                validade_meses: self.validade_meses,
                recorrente: self.recorrente,
                periodicidade_meses: self.periodicidade_meses,
                checklist: self.checklist.0,
                documentos: self.documentos.0,
                composicao: self.composicao.0,
            },
            self.arquivado_em,
        ))
    }
}

const SELECT: &str = "SELECT id, codigo, nome, descricao, categoria, unidade, preco_base, exige_art, \
    validade_meses, recorrente, periodicidade_meses, checklist, documentos, composicao, arquivado_em \
    FROM servico";

/// Todo o SQL do catálogo.
pub struct Servicos;

impl Servicos {
    /// Os serviços (até 500, por nome) que batem com a busca no nome, código ou categoria.
    pub async fn listar(
        db: &Db,
        busca: Option<&str>,
        arquivados: bool,
    ) -> Resultado<Vec<LinhaServico>> {
        let busca = busca.map(str::trim).filter(|b| !b.is_empty());
        Ok(sqlx::query_as(&format!(
            "{SELECT} WHERE (arquivado_em IS NOT NULL) = $1 \
               AND ($2::text IS NULL OR eng_norm(nome) LIKE '%' || eng_norm($2) || '%' \
                    OR upper(coalesce(codigo, '')) LIKE '%' || upper($2) || '%' \
                    OR eng_norm(coalesce(categoria, '')) LIKE '%' || eng_norm($2) || '%') \
             ORDER BY eng_norm(coalesce(categoria, '')), eng_norm(nome) LIMIT 500"
        ))
        .bind(arquivados)
        .bind(busca)
        .fetch_all(db)
        .await?)
    }

    /// O serviço `id` travado até o fim da transação (ou lido, fora de uma).
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<LinhaServico> {
        sqlx::query_as(&format!("{SELECT} WHERE id=$1 FOR UPDATE"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Serviço".into()))
    }

    /// O serviço ativo com este código (para não repetir).
    pub async fn por_codigo(db: &Db, codigo: &str) -> Resultado<Option<(i64, String)>> {
        Ok(sqlx::query_as(
            "SELECT id, nome FROM servico WHERE upper(codigo)=upper($1) AND arquivado_em IS NULL",
        )
        .bind(codigo)
        .fetch_optional(db)
        .await?)
    }

    /// Grava os dados conferidos (cria quando `id` é vazio). Devolve o id.
    pub async fn gravar(tx: &mut Tx<'_>, id: Option<i64>, d: &DadosServico) -> Resultado<i64> {
        let sql = match id {
            None => "INSERT INTO servico (codigo, nome, descricao, categoria, unidade, preco_base, exige_art, \
                     validade_meses, recorrente, periodicidade_meses, checklist, documentos, composicao) \
                     VALUES ($2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14) RETURNING id",
            Some(_) => "UPDATE servico SET codigo=$2, nome=$3, descricao=$4, categoria=$5, unidade=$6, preco_base=$7, \
                        exige_art=$8, validade_meses=$9, recorrente=$10, periodicidade_meses=$11, checklist=$12, \
                        documentos=$13, composicao=$14 WHERE id=$1 RETURNING id",
        };
        Ok(sqlx::query_scalar(sql)
            .bind(id.unwrap_or(0))
            .bind(&d.codigo)
            .bind(&d.nome)
            .bind(&d.descricao)
            .bind(&d.categoria)
            .bind(d.unidade.as_str())
            .bind(d.preco_base)
            .bind(d.exige_art)
            .bind(d.validade_meses)
            .bind(d.recorrente)
            .bind(d.periodicidade_meses)
            .bind(Json(&d.checklist))
            .bind(Json(&d.documentos))
            .bind(Json(&d.composicao))
            .fetch_one(&mut **tx)
            .await?)
    }

    /// Arquiva (`true`) ou volta a ativar (`false`).
    pub async fn arquivar(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<()> {
        let r = sqlx::query(
            "UPDATE servico SET arquivado_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) END \
              WHERE id=$1 AND (arquivado_em IS NULL) = $2",
        )
        .bind(id)
        .bind(arquivar)
        .execute(&mut **tx)
        .await?;
        if r.rows_affected() == 0 {
            return Err(Erro::Regra("Esse serviço já está assim".into()));
        }
        Ok(())
    }
}
