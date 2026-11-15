//! Repositório dos parceiros: todo o SQL de `parceiro`.

use super::{DadosParceiro, Parceiro};
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::Db;

/// Todo o SQL dos parceiros.
pub struct Parceiros;

impl Repositorio for Parceiros {
    type Entidade = Parceiro;
    const TABELA: &'static str = "parceiro";
    const NOME: &'static str = "Parceiro";
    const APELIDO: &'static str = "p";
    const SELECT: &'static str = "SELECT p.id, p.nome, p.tipo, p.empresa_id, p.contato, p.telefone, p.email, p.cidade, p.comissao_pct, \
        p.obs, COALESCE(n.indicacoes, 0) AS indicacoes, COALESCE(n.abertas, 0) AS abertas, COALESCE(n.ganhas, 0) AS ganhas, \
        COALESCE(n.valor_ganho, 0) AS valor_ganho, n.ultima_indicacao, p.arquivado_em FROM parceiro p \
        LEFT JOIN (SELECT parceiro_id, COUNT(*) AS indicacoes, COUNT(*) FILTER (WHERE estagio NOT IN ('ganha','perdida')) AS abertas, \
          COUNT(*) FILTER (WHERE estagio='ganha') AS ganhas, SUM(valor_estimado) FILTER (WHERE estagio='ganha') AS valor_ganho, \
          MAX(criado_em) AS ultima_indicacao FROM oportunidade WHERE parceiro_id IS NOT NULL AND arquivado_em IS NULL \
          GROUP BY parceiro_id) n ON n.parceiro_id=p.id";
}

impl Parceiros {
    /// Grava o parceiro novo (dados conferidos); devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, d: &DadosParceiro) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO parceiro (nome, tipo, empresa_id, contato, telefone, email, cidade, comissao_pct, obs) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING id",
        )
        .bind(&d.nome)
        .bind(d.tipo.map(|t| t.as_str()))
        .bind(d.empresa_id)
        .bind(&d.contato)
        .bind(&d.telefone)
        .bind(&d.email)
        .bind(&d.cidade)
        .bind(d.comissao_pct)
        .bind(&d.obs)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca os dados do parceiro.
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, d: &DadosParceiro) -> Resultado<()> {
        sqlx::query(
            "UPDATE parceiro SET nome=$1, tipo=$2, empresa_id=$3, contato=$4, telefone=$5, email=$6, cidade=$7, comissao_pct=$8, obs=$9 \
             WHERE id=$10",
        )
        .bind(&d.nome)
        .bind(d.tipo.map(|t| t.as_str()))
        .bind(d.empresa_id)
        .bind(&d.contato)
        .bind(&d.telefone)
        .bind(&d.email)
        .bind(&d.cidade)
        .bind(d.comissao_pct)
        .bind(&d.obs)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Os parceiros (os que mais venderam primeiro).
    pub async fn listar(db: &Db, incluir_arquivados: bool) -> Resultado<Vec<Parceiro>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE ($1 OR p.arquivado_em IS NULL) ORDER BY COALESCE(n.valor_ganho, 0) DESC, COALESCE(n.indicacoes, 0) DESC, p.nome",
            Self::SELECT
        ))
        .bind(incluir_arquivados)
        .fetch_all(db)
        .await?)
    }
}
