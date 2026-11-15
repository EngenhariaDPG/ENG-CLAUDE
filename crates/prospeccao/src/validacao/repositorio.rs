//! Repositório da validação: todo o SQL de `lead_contato` (os contatos conferidos do lead, só a
//! validação grava) e as leituras de apoio (fontes guardadas pela pesquisa, base da Receita e o
//! Maps guardado no lead).
//!
//! A validação refaz os contatos achados automaticamente a cada rodada: os que sumiram das fontes
//! saem da tabela (são resultado de cálculo, não registro). Os que o engenheiro confirmou ou marcou
//! ficam sempre.

use super::{ContatoLead, FonteContato};
use chrono::NaiveDateTime;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::FromRow;

/// Um contato achado na rodada da validação, com o status calculado.
pub(super) struct ContatoNovo<'a> {
    pub tipo: &'a str,
    pub valor: &'a str,
    pub da_receita: bool,
    pub fontes: &'a [FonteContato],
    pub status: &'a str,
    pub observacao: Option<&'a str>,
}

const SELECT_CONTATO: &str = "SELECT id, lead_id, tipo, valor, da_receita, fontes, status, observacao, atualizado_em FROM lead_contato";

/// Os contatos conferidos dos leads (`lead_contato`).
pub struct ContatosDoLead;

impl ContatosDoLead {
    /// Os contatos do lead: telefone, WhatsApp e e-mail, dos mais confiáveis para os menos.
    pub async fn listar(db: &Db, lead_id: i64) -> Resultado<Vec<ContatoLead>> {
        Ok(sqlx::query_as(
            "SELECT id, lead_id, tipo, valor, da_receita, fontes, status, observacao, atualizado_em FROM lead_contato \
             WHERE lead_id=$1 ORDER BY array_position(ARRAY['telefone', 'whatsapp', 'email']::text[], tipo::text), \
             array_position(ARRAY['confirmado_engenheiro', 'confirmado', 'encontrado', 'so_receita', 'suspeito_contador', 'invalido', 'errado_engenheiro']::text[], status::text), id",
        )
        .bind(lead_id)
        .fetch_all(db)
        .await?)
    }

    /// Um contato pelo id.
    pub async fn buscar(db: &Db, id: i64) -> Resultado<Option<ContatoLead>> {
        Ok(sqlx::query_as(&format!("{SELECT_CONTATO} WHERE id=$1"))
            .bind(id)
            .fetch_optional(db)
            .await?)
    }

    /// Grava os contatos da rodada mantendo os ids (a tela guarda o id) e tira os que não
    /// apareceram, menos os de `manter` (os que o engenheiro decidiu).
    pub(super) async fn trocar(
        db: &Db,
        lead_id: i64,
        novos: &[ContatoNovo<'_>],
        mut manter: Vec<i64>,
    ) -> Resultado<()> {
        let mut tx = db.begin().await?;
        for x in novos {
            let r: i64 = sqlx::query_scalar(
                "INSERT INTO lead_contato (lead_id, tipo, valor, da_receita, fontes, status, observacao) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (lead_id, tipo, valor) DO UPDATE SET \
                 da_receita=EXCLUDED.da_receita, fontes=EXCLUDED.fontes, status=EXCLUDED.status, observacao=EXCLUDED.observacao RETURNING id",
            )
            .bind(lead_id)
            .bind(x.tipo)
            .bind(x.valor.chars().take(200).collect::<String>())
            .bind(x.da_receita)
            .bind(Json(x.fontes))
            .bind(x.status)
            .bind(x.observacao.map(|o| o.chars().take(500).collect::<String>()))
            .fetch_one(&mut *tx)
            .await?;
            manter.push(r);
        }
        sqlx::query("DELETE FROM lead_contato WHERE lead_id=$1 AND NOT (id = ANY($2))")
            .bind(lead_id)
            .bind(&manter)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Troca o status do contato.
    pub async fn marcar(db: &Db, id: i64, status: &str) -> Resultado<()> {
        sqlx::query("UPDATE lead_contato SET status=$1 WHERE id=$2")
            .bind(status)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    /// Contato informado pelo engenheiro (já confirmado; se existia, fica confirmado).
    pub(super) async fn adicionar_confirmado(
        db: &Db,
        lead_id: i64,
        tipo: &str,
        valor: &str,
        fontes: &[FonteContato],
    ) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO lead_contato (lead_id, tipo, valor, da_receita, fontes, status) VALUES ($1, $2, $3, FALSE, $4, 'confirmado_engenheiro') \
             ON CONFLICT (lead_id, tipo, valor) DO UPDATE SET status='confirmado_engenheiro'",
        )
        .bind(lead_id)
        .bind(tipo)
        .bind(valor)
        .bind(Json(fontes))
        .execute(db)
        .await?;
        Ok(())
    }
}

/// Uma fonte que a pesquisa guardou no lead.
#[derive(FromRow)]
pub(super) struct FonteGuardada {
    pub tipo: String,
    pub url: String,
    pub titulo: Option<String>,
    pub texto: Option<String>,
}

/// Leituras de tabelas de outros módulos que a validação usa (só leitura).
pub(super) struct ApoioValidacao;

impl ApoioValidacao {
    /// As fontes que a pesquisa guardou (`lead_fonte`, da campanha).
    pub async fn fontes(db: &Db, lead_id: i64) -> Resultado<Vec<FonteGuardada>> {
        Ok(sqlx::query_as(
            "SELECT tipo, url, titulo, texto FROM lead_fonte WHERE lead_id=$1 ORDER BY ordem, id",
        )
        .bind(lead_id)
        .fetch_all(db)
        .await?)
    }

    /// Em quantas outras empresas (CNPJ básico diferente) um dos telefones aparece na Receita.
    pub async fn empresas_com_telefone(
        db: &Db,
        variacoes: &[String],
        basico: i64,
    ) -> Resultado<i64> {
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(DISTINCT cnpj_basico) FROM (\
             SELECT cnpj_basico FROM receita_estabelecimento WHERE telefone1 = ANY($1) \
             UNION ALL SELECT cnpj_basico FROM receita_estabelecimento WHERE telefone2 = ANY($1)) x \
             WHERE cnpj_basico <> $2",
        )
        .bind(variacoes)
        .bind(basico)
        .fetch_one(db)
        .await?;
        Ok(n)
    }

    /// Em quantas outras empresas o e-mail aparece na Receita.
    pub async fn empresas_com_email(db: &Db, email: &str, basico: i64) -> Resultado<i64> {
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(DISTINCT cnpj_basico) FROM receita_estabelecimento WHERE lower(email)=lower($1) AND cnpj_basico <> $2",
        )
        .bind(email)
        .bind(basico)
        .fetch_one(db)
        .await?;
        Ok(n)
    }

    /// O Maps guardado no lead e quando foi validado (`None` se o lead não existe).
    pub async fn maps_do_lead(
        db: &Db,
        lead_id: i64,
    ) -> Resultado<Option<(Option<Value>, Option<NaiveDateTime>)>> {
        Ok(
            sqlx::query_as("SELECT maps, validado_em FROM campanha_lead WHERE id=$1")
                .bind(lead_id)
                .fetch_optional(db)
                .await?,
        )
    }

    /// Os leads escolhidos da campanha que podem ser validados, com "vale o Maps" (como em
    /// [`Self::leads_da_campanha`]).
    pub async fn leads_escolhidos(
        db: &Db,
        campanha_id: i64,
        ids: &[i64],
        nota_minima: i32,
    ) -> Resultado<Vec<(i64, bool)>> {
        Ok(sqlx::query_as(
            "SELECT id, (etapa IN ('mensagens','aprovado','contatado') OR COALESCE(nota, -1) >= $3) AS vale_maps \
             FROM campanha_lead WHERE etapa NOT IN ('descartado','convertido','pesquisando') AND campanha_id=$1 \
             AND id = ANY($2) ORDER BY prioridade DESC, id",
        )
        .bind(campanha_id)
        .bind(ids)
        .bind(nota_minima)
        .fetch_all(db)
        .await?)
    }

    /// Os leads da campanha a validar, com o direito de consultar o Maps (nota boa ou já adiantado).
    pub async fn leads_da_campanha(
        db: &Db,
        campanha_id: i64,
        so_pendentes: bool,
        etapas: &[&str],
        nota_minima: i32,
    ) -> Resultado<Vec<(i64, bool)>> {
        let mut q = sqlx::QueryBuilder::<sqlx::Postgres>::new(
            "SELECT id, (etapa IN ('mensagens','aprovado','contatado') OR COALESCE(nota, -1) >= ",
        );
        q.push_bind(nota_minima);
        q.push(
            ") AS vale_maps FROM campanha_lead WHERE etapa NOT IN ('descartado','convertido','pesquisando') AND campanha_id=",
        );
        q.push_bind(campanha_id);
        if so_pendentes {
            q.push(" AND validado_em IS NULL");
        }
        if !etapas.is_empty() {
            q.push(" AND etapa IN (");
            let mut s = q.separated(",");
            for e in etapas {
                s.push_bind(*e);
            }
            q.push(")");
        }
        q.push(" ORDER BY prioridade DESC, id");
        Ok(q.build_query_as().fetch_all(db).await?)
    }
}
