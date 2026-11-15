//! As leituras das mensagens prontas: os dados do contato e da origem da tarefa (lead, empresa,
//! proposta, título, OS, e-mail, oportunidade e histórico; tudo só leitura).

#![allow(clippy::type_complexity)]

use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use rust_decimal::Decimal;

/// As leituras de apoio das mensagens.
pub struct ApoioMensagens;

impl ApoioMensagens {
    /// Message-ID e assunto do último e-mail enviado ao lead.
    pub async fn ultimo_email_ao_lead(
        db: &Db,
        lead_id: i64,
    ) -> Resultado<Option<(String, String)>> {
        Ok(sqlx::query_as(
            "SELECT message_id, assunto FROM email_envio WHERE lead_id=$1 AND estado='enviado' ORDER BY enviado_em DESC LIMIT 1",
        )
        .bind(lead_id)
        .fetch_optional(db)
        .await?)
    }

    /// Nome, e-mail, WhatsApp e telefone do contato principal da empresa.
    pub async fn contato_principal(
        db: &Db,
        empresa_id: i64,
    ) -> Resultado<Option<(String, Option<String>, Option<String>, Option<String>)>> {
        Ok(sqlx::query_as(
            "SELECT nome, email, whatsapp, telefone FROM contato WHERE empresa_id=$1 AND arquivado_em IS NULL ORDER BY principal DESC, id LIMIT 1",
        )
        .bind(empresa_id)
        .fetch_optional(db)
        .await?)
    }

    /// E-mail e telefone da empresa.
    pub async fn contato_da_empresa(
        db: &Db,
        empresa_id: i64,
    ) -> Resultado<(Option<String>, Option<String>)> {
        Ok(
            sqlx::query_as("SELECT email, telefone FROM empresa WHERE id=$1")
                .bind(empresa_id)
                .fetch_one(db)
                .await?,
        )
    }

    /// O que falta pedir ao cliente no checklist de início da proposta (um por linha).
    pub async fn pendencias_inicio(db: &Db, id: i64) -> Resultado<Option<String>> {
        Ok(sqlx::query_scalar(
            "SELECT string_agg('• ' || (j.v->>'para_cliente'), E'\\n' ORDER BY j.n) FROM proposta p \
             CROSS JOIN LATERAL jsonb_array_elements(COALESCE(p.inicio, '[]'::jsonb)) WITH ORDINALITY AS j(v, n) \
             WHERE p.id=$1 AND NOT COALESCE((j.v->>'feito')::boolean, FALSE)",
        )
        .bind(id)
        .fetch_one(db)
        .await?)
    }

    /// Código, revisão, total, envio e validade da proposta.
    pub async fn proposta(
        db: &Db,
        id: i64,
    ) -> Resultado<
        Option<(
            String,
            i32,
            Decimal,
            Option<chrono::NaiveDateTime>,
            Option<NaiveDate>,
        )>,
    > {
        Ok(sqlx::query_as(
            "SELECT codigo, revisao, total, enviada_em, validade FROM proposta WHERE id=$1",
        )
        .bind(id)
        .fetch_optional(db)
        .await?)
    }

    /// Remetente, nome, assunto e Message-ID do e-mail recebido.
    pub async fn email_recebido(
        db: &Db,
        id: i64,
    ) -> Resultado<Option<(String, Option<String>, Option<String>, String)>> {
        Ok(sqlx::query_as(
            "SELECT de, nome_de, assunto, message_id FROM email_recebido WHERE id=$1",
        )
        .bind(id)
        .fetch_optional(db)
        .await?)
    }

    /// O serviço e o título da oportunidade.
    pub async fn oportunidade(db: &Db, id: i64) -> Resultado<Option<(Option<String>, String)>> {
        Ok(sqlx::query_as(
            "SELECT s.nome, o.titulo FROM oportunidade o LEFT JOIN servico_catalogo s ON s.id=o.servico_id WHERE o.id=$1",
        )
        .bind(id)
        .fetch_optional(db)
        .await?)
    }

    /// As últimas 6 atividades da empresa (tipo e o começo da descrição).
    pub async fn historico(db: &Db, empresa_id: i64) -> Resultado<Vec<(String, String)>> {
        Ok(sqlx::query_as(
            "SELECT tipo, LEFT(descricao, 300) FROM atividade WHERE empresa_id=$1 AND arquivado_em IS NULL ORDER BY data DESC LIMIT 6",
        )
        .bind(empresa_id)
        .fetch_all(db)
        .await?)
    }
}
