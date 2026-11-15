//! Repositório do escritório: todo o SQL da tabela `escritorio` (uma linha só).

use super::modelo::{Escritorio, EscritorioConferido};
use eng_plataforma::erro::Resultado;
use eng_plataforma::Tx;
use eng_sistema::db::{opcional, Db};

/// O registro do escritório.
pub struct RepositorioEscritorio;

impl RepositorioEscritorio {
    const COLUNAS: &'static str =
        "razao_social, nome_fantasia, cnpj, crea, responsavel, telefone, email, endereco, cidade, uf, \
        dados_bancarios, texto_padrao_proposta, custo_hora";

    /// Os dados (vazios se o escritório ainda não foi preenchido).
    pub async fn ler(db: &Db) -> Resultado<Escritorio> {
        Ok(sqlx::query_as(&format!(
            "SELECT {} FROM escritorio ORDER BY id LIMIT 1",
            Self::COLUNAS
        ))
        .fetch_optional(db)
        .await?
        .unwrap_or_default())
    }

    /// Os dados travados até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>) -> Resultado<Escritorio> {
        Ok(sqlx::query_as(&format!(
            "SELECT {} FROM escritorio ORDER BY id LIMIT 1 FOR UPDATE",
            Self::COLUNAS
        ))
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Grava os dados conferidos.
    pub async fn gravar(tx: &mut Tx<'_>, c: &EscritorioConferido) -> Resultado<()> {
        let d = &c.dados;
        sqlx::query(
            "UPDATE escritorio SET razao_social=$1, nome_fantasia=$2, cnpj=$3, crea=$4, responsavel=$5, telefone=$6, email=$7, \
             endereco=$8, cidade=$9, uf=$10, dados_bancarios=$11, texto_padrao_proposta=$12, municipio_ibge=$13, custo_hora=$14 WHERE id=(SELECT MIN(id) FROM escritorio)",
        )
        .bind(d.razao_social.trim())
        .bind(opcional(&d.nome_fantasia))
        .bind(&d.cnpj)
        .bind(opcional(&d.crea))
        .bind(opcional(&d.responsavel))
        .bind(&d.telefone)
        .bind(&d.email)
        .bind(opcional(&d.endereco))
        .bind(&d.cidade)
        .bind(&d.uf)
        .bind(opcional(&d.dados_bancarios))
        .bind(opcional(&d.texto_padrao_proposta))
        .bind(c.municipio_ibge)
        .bind(d.custo_hora)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}
