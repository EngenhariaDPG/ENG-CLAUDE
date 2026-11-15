//! Repositório do treino: todo o SQL de `mensagem_correcao`.

use super::{Correcao, MensagemCorrigida};
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::Db;

/// Todo o SQL das correções de mensagem.
pub struct Correcoes;

impl Repositorio for Correcoes {
    type Entidade = Correcao;
    const TABELA: &'static str = "mensagem_correcao";
    const NOME: &'static str = "Correção";
    const APELIDO: &'static str = "m";
    const SELECT: &'static str = "SELECT m.id, m.canal, m.campanha_id, c.nome AS campanha_nome, m.lead_id, \
        m.assunto_antes, m.antes, m.assunto_depois, m.depois, m.criado_em, m.atualizado_em, m.arquivado_em \
        FROM mensagem_correcao m LEFT JOIN campanha c ON c.id=m.campanha_id";
}

impl Correcoes {
    /// A correção ainda valendo para a mensagem do lead nesse canal (id), se houver.
    pub async fn da_mensagem(tx: &mut Tx<'_>, lead_id: i64, canal: &str) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM mensagem_correcao WHERE lead_id=$1 AND canal=$2 AND arquivado_em IS NULL \
             ORDER BY id DESC LIMIT 1",
        )
        .bind(lead_id)
        .bind(canal)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// Grava a correção nova; devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, m: &MensagemCorrigida<'_>) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO mensagem_correcao (canal, campanha_id, lead_id, assunto_antes, antes, assunto_depois, depois) \
             VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING id",
        )
        .bind(m.canal)
        .bind(m.campanha_id)
        .bind(m.lead_id)
        .bind(m.assunto_antes)
        .bind(m.antes)
        .bind(m.assunto_depois)
        .bind(m.depois)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca a versão corrigida (o texto da IA, "antes", fica).
    pub async fn trocar_depois(
        tx: &mut Tx<'_>,
        id: i64,
        assunto: Option<&str>,
        depois: &str,
    ) -> Resultado<()> {
        sqlx::query("UPDATE mensagem_correcao SET assunto_depois=$1, depois=$2 WHERE id=$3")
            .bind(assunto)
            .bind(depois)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// As correções valendo de um canal: as da campanha primeiro, depois as mais recentes.
    pub async fn do_canal(
        db: &Db,
        canal: &str,
        campanha_id: Option<i64>,
        n: i64,
    ) -> Resultado<Vec<Correcao>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE m.canal=$1 AND m.arquivado_em IS NULL \
             ORDER BY (m.campanha_id IS NOT DISTINCT FROM $2) DESC, m.atualizado_em DESC LIMIT $3",
            Self::SELECT
        ))
        .bind(canal)
        .bind(campanha_id)
        .bind(n)
        .fetch_all(db)
        .await?)
    }

    /// Todas as correções valendo (as mais recentes primeiro).
    pub async fn listar(db: &Db) -> Resultado<Vec<Correcao>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE m.arquivado_em IS NULL ORDER BY m.atualizado_em DESC LIMIT 300",
            Self::SELECT
        ))
        .fetch_all(db)
        .await?)
    }
}
