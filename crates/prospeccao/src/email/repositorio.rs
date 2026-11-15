//! Repositório do e-mail: todo o SQL de `email_envio` (a fila) e `email_recebido` (as respostas), e as
//! leituras de apoio na campanha (lista de não contatar, mensagem de e-mail, leads aprovados).

use super::{Envio, FiltroEnvio, MensagemLida, Resposta};
use chrono::NaiveDateTime;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;

/// As colunas de [`Envio`].
const COLS_ENVIO: &str =
    "id, tipo, lead_id, empresa_id, tarefa_id, para, nome_para, assunto, corpo, message_id, \
    em_resposta_a, estado, tentativas, erro, agendado_para, enviado_em, criado_em";

/// Um e-mail a pôr na fila (já conferido).
pub(super) struct EnvioNovo<'a> {
    pub tipo: &'a str,
    pub lead_id: Option<i64>,
    pub empresa_id: Option<i64>,
    pub tarefa_id: Option<i64>,
    pub para: &'a str,
    pub nome_para: Option<String>,
    pub assunto: &'a str,
    pub corpo: &'a str,
    pub message_id: &'a str,
    pub em_resposta_a: Option<String>,
}

/// A fila de envio (`email_envio`).
pub(super) struct Envios;

impl Envios {
    /// O envio `id`.
    pub async fn buscar(db: &Db, id: i64) -> Resultado<Envio> {
        sqlx::query_as(&format!("SELECT {COLS_ENVIO} FROM email_envio WHERE id=$1"))
            .bind(id)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| eng_plataforma::erro::Erro::NaoEncontrado("E-mail".into()))
    }

    /// O primeiro e-mail do lead já está na fila ou saiu?
    pub async fn tem_primeiro_contato(db: &Db, lead_id: i64) -> Resultado<bool> {
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM email_envio WHERE lead_id=$1 AND tipo='primeiro_contato' AND estado<>'cancelado'",
        )
        .bind(lead_id)
        .fetch_one(db)
        .await?;
        Ok(n > 0)
    }

    /// Põe na fila; devolve o id.
    pub async fn inserir(db: &Db, e: &EnvioNovo<'_>) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO email_envio (tipo, lead_id, empresa_id, tarefa_id, para, nome_para, assunto, corpo, message_id, em_resposta_a, estado) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'fila') RETURNING id",
        )
        .bind(e.tipo)
        .bind(e.lead_id)
        .bind(e.empresa_id)
        .bind(e.tarefa_id)
        .bind(e.para)
        .bind(&e.nome_para)
        .bind(e.assunto.chars().take(300).collect::<String>())
        .bind(e.corpo)
        .bind(e.message_id)
        .bind(&e.em_resposta_a)
        .fetch_one(db)
        .await?)
    }

    /// Cancela o e-mail que ainda não saiu; falso se já saiu.
    pub async fn cancelar(db: &Db, id: i64) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE email_envio SET estado='cancelado' WHERE id=$1 AND estado IN ('fila','erro')",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// Devolve à fila o e-mail que deu erro.
    pub async fn reenviar(db: &Db, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE email_envio SET estado='fila', tentativas=0, erro=NULL, agendado_para=LOCALTIMESTAMP(3) WHERE id=$1 AND estado='erro'")
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    /// Os envios pelo filtro: a fila primeiro, depois os mais recentes.
    pub async fn listar(db: &Db, f: &FiltroEnvio) -> Resultado<Vec<Envio>> {
        let mut q =
            sqlx::QueryBuilder::new(format!("SELECT {COLS_ENVIO} FROM email_envio WHERE 1=1"));
        if let Some(e) = eng_sistema::db::opcional(&f.estado) {
            q.push(" AND estado=").push_bind(e);
        }
        if let Some(l) = f.lead_id {
            q.push(" AND lead_id=").push_bind(l);
        }
        q.push(" ORDER BY estado='fila' DESC, COALESCE(enviado_em, agendado_para) DESC LIMIT ")
            .push_bind(f.limite.unwrap_or(200).clamp(1, 1000));
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// Quando saiu o primeiro "primeiro contato" (o limite diário sobe por semana a partir dele).
    pub async fn primeiro_contato_enviado_em(db: &Db) -> Resultado<Option<NaiveDateTime>> {
        let (p,): (Option<NaiveDateTime>,) = sqlx::query_as(
            "SELECT MIN(enviado_em) FROM email_envio WHERE tipo='primeiro_contato' AND estado='enviado'",
        )
        .fetch_one(db)
        .await?;
        Ok(p)
    }

    /// Na fila, enviados hoje, primeiros contatos hoje e com erro.
    pub async fn contagem(db: &Db) -> Resultado<(i64, i64, i64, i64)> {
        Ok(sqlx::query_as(
            "SELECT CAST(COALESCE(SUM(CASE WHEN estado='fila' THEN 1 ELSE 0 END),0) AS BIGINT), \
             CAST(COALESCE(SUM(CASE WHEN estado='enviado' AND enviado_em >= CURRENT_DATE THEN 1 ELSE 0 END),0) AS BIGINT), \
             CAST(COALESCE(SUM(CASE WHEN estado='enviado' AND enviado_em >= CURRENT_DATE AND tipo='primeiro_contato' THEN 1 ELSE 0 END),0) AS BIGINT), \
             CAST(COALESCE(SUM(CASE WHEN estado='erro' THEN 1 ELSE 0 END),0) AS BIGINT) FROM email_envio",
        )
        .fetch_one(db)
        .await?)
    }

    /// Quando saiu o último e-mail.
    pub async fn ultimo_enviado_em(db: &Db) -> Resultado<Option<NaiveDateTime>> {
        let (u,): (Option<NaiveDateTime>,) =
            sqlx::query_as("SELECT MAX(enviado_em) FROM email_envio WHERE estado='enviado'")
                .fetch_one(db)
                .await?;
        Ok(u)
    }

    /// O próximo da fila já liberado; sem `pode_frio`, pula os primeiros contatos.
    pub async fn proximo_da_fila(
        db: &Db,
        agora: NaiveDateTime,
        pode_frio: bool,
    ) -> Resultado<Option<Envio>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {COLS_ENVIO} FROM email_envio WHERE estado='fila' AND agendado_para <= $1 {} \
             ORDER BY tipo='primeiro_contato', agendado_para, id LIMIT 1",
            if pode_frio {
                ""
            } else {
                "AND tipo<>'primeiro_contato'"
            }
        ))
        .bind(agora)
        .fetch_optional(db)
        .await?)
    }

    /// O e-mail saiu.
    pub async fn marcar_enviado(db: &Db, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE email_envio SET estado='enviado', enviado_em=LOCALTIMESTAMP(3), erro=NULL WHERE id=$1")
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    /// O envio falhou: tenta de novo em 10 minutos; na terceira falha fica com erro.
    pub async fn anotar_falha(db: &Db, id: i64, erro: &str) -> Resultado<()> {
        sqlx::query(
            "UPDATE email_envio SET tentativas=tentativas+1, erro=$1, estado=CASE WHEN tentativas+1>=3 THEN 'erro' ELSE 'fila' END, \
             agendado_para=LOCALTIMESTAMP(3) + INTERVAL '10 minute' WHERE id=$2",
        )
        .bind(erro)
        .bind(id)
        .execute(db)
        .await?;
        Ok(())
    }

    /// O envio com o `Message-ID`.
    pub async fn pelo_message_id(db: &Db, message_id: &str) -> Resultado<Option<Envio>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {COLS_ENVIO} FROM email_envio WHERE message_id=$1"
        ))
        .bind(message_id)
        .fetch_optional(db)
        .await?)
    }

    /// O último e-mail enviado para o endereço.
    pub async fn ultimo_enviado_para(db: &Db, para: &str) -> Resultado<Option<Envio>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {COLS_ENVIO} FROM email_envio WHERE lower(para)=lower($1) AND estado='enviado' ORDER BY enviado_em DESC LIMIT 1"
        ))
        .bind(para)
        .fetch_optional(db)
        .await?)
    }

    /// A pessoa respondeu: cancela o que estava na fila para ela (pelo endereço ou pelo lead).
    pub async fn cancelar_da_pessoa(db: &Db, para: &str, lead_id: Option<i64>) -> Resultado<()> {
        sqlx::query("UPDATE email_envio SET estado='cancelado', erro='A pessoa respondeu' WHERE estado='fila' AND (para=$1 OR (lead_id IS NOT NULL AND lead_id=$2))")
            .bind(para)
            .bind(lead_id)
            .execute(db)
            .await?;
        Ok(())
    }
}

/// Uma resposta a gravar, ligada ao envio que ela responde.
pub(super) struct RecebidoNovo<'a> {
    pub mensagem: &'a MensagemLida,
    /// o texto sem a citação do e-mail original
    pub texto: &'a str,
    pub envio: &'a Envio,
    pub classificacao: &'a str,
    pub classificado_por: &'a str,
    pub estado: &'a str,
}

/// As respostas recebidas (`email_recebido`).
pub(super) struct Recebidos;

impl Recebidos {
    /// Quantas respostas esperam a confirmação do engenheiro.
    pub async fn pendentes(db: &Db) -> Resultado<i64> {
        let (n,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM email_recebido WHERE estado='pendente'")
                .fetch_one(db)
                .await?;
        Ok(n)
    }

    /// O endereço já respondeu pedindo para sair?
    pub async fn pediu_para_sair(db: &Db, para: &str) -> Resultado<bool> {
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM email_recebido WHERE LOWER(de)=$1 AND classificacao='sair'",
        )
        .bind(para)
        .fetch_one(db)
        .await?;
        Ok(n > 0)
    }

    /// A mensagem já foi registrada?
    pub async fn ja_registrado(db: &Db, message_id: &str) -> Resultado<bool> {
        let (n,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM email_recebido WHERE message_id=$1")
                .bind(message_id)
                .fetch_one(db)
                .await?;
        Ok(n > 0)
    }

    /// Registra a resposta; devolve o id.
    pub async fn inserir(db: &Db, r: &RecebidoNovo<'_>) -> Resultado<i64> {
        let m = r.mensagem;
        Ok(sqlx::query_scalar(
            "INSERT INTO email_recebido (uid, message_id, in_reply_to, de, nome_de, assunto, texto, recebido_em, envio_id, lead_id, empresa_id, \
             classificacao, classificado_por, estado) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) RETURNING id",
        )
        .bind(m.uid.map(|u| u as i64))
        .bind(&m.message_id)
        .bind(&m.in_reply_to)
        .bind(&m.de)
        .bind(&m.nome_de)
        .bind(m.assunto.chars().take(300).collect::<String>())
        .bind(r.texto.chars().take(5000).collect::<String>())
        .bind(m.data)
        .bind(r.envio.id)
        .bind(r.envio.lead_id)
        .bind(r.envio.empresa_id)
        .bind(r.classificacao)
        .bind(r.classificado_por)
        .bind(r.estado)
        .fetch_one(db)
        .await?)
    }

    /// Liga a resposta à tarefa de responder.
    pub async fn ligar_tarefa(db: &Db, id: i64, tarefa_id: Option<i64>) -> Resultado<()> {
        sqlx::query("UPDATE email_recebido SET tarefa_id=$1 WHERE id=$2")
            .bind(tarefa_id)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    /// As respostas (as pendentes primeiro), com o nome do lead.
    pub async fn listar(db: &Db, estado: Option<String>) -> Resultado<Vec<Resposta>> {
        let mut q = sqlx::QueryBuilder::new(
            "SELECT r.id, r.de, r.nome_de, r.assunto, r.texto, r.recebido_em, r.envio_id, r.lead_id, \
             COALESCE(NULLIF(l.nome_fantasia,''), l.razao_social) AS lead_nome, r.classificacao, r.classificado_por, r.estado, r.tarefa_id, r.criado_em \
             FROM email_recebido r LEFT JOIN campanha_lead l ON l.id=r.lead_id WHERE 1=1",
        );
        if let Some(e) = estado {
            q.push(" AND r.estado=").push_bind(e);
        }
        q.push(" ORDER BY r.estado='pendente' DESC, r.criado_em DESC LIMIT 200");
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// O lead e o texto da resposta.
    pub async fn lead_e_texto(db: &Db, id: i64) -> Resultado<(Option<i64>, Option<String>)> {
        Ok(
            sqlx::query_as("SELECT lead_id, texto FROM email_recebido WHERE id=$1")
                .bind(id)
                .fetch_one(db)
                .await?,
        )
    }

    /// O estado e a tarefa da resposta (`None` se não existe).
    pub async fn estado_e_tarefa(db: &Db, id: i64) -> Resultado<Option<(String, Option<i64>)>> {
        Ok(
            sqlx::query_as("SELECT estado, tarefa_id FROM email_recebido WHERE id=$1")
                .bind(id)
                .fetch_optional(db)
                .await?,
        )
    }

    /// A classificação confirmada (ou corrigida) pelo engenheiro.
    pub async fn confirmar(db: &Db, id: i64, classificacao: &str, estado: &str) -> Resultado<()> {
        sqlx::query("UPDATE email_recebido SET classificacao=$1, classificado_por='engenheiro', estado=$2 WHERE id=$3")
            .bind(classificacao)
            .bind(estado)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }
}

/// Leituras na campanha que o e-mail usa (só leitura).
pub(super) struct ApoioEmail;

impl ApoioEmail {
    /// O endereço é de um lead cuja empresa está na lista de não contatar?
    pub async fn nao_contatar(db: &Db, para: &str) -> Resultado<bool> {
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM campanha_lead l JOIN nao_contatar n ON n.cnpj=l.cnpj WHERE LOWER(l.email)=$1",
        )
        .bind(para)
        .fetch_one(db)
        .await?;
        Ok(n > 0)
    }

    /// A mensagem de e-mail do lead (assunto, texto).
    pub async fn mensagem_de_email(
        db: &Db,
        lead_id: i64,
    ) -> Resultado<Option<(Option<String>, String)>> {
        Ok(sqlx::query_as(
            "SELECT assunto, conteudo FROM lead_mensagem WHERE lead_id=$1 AND canal='email'",
        )
        .bind(lead_id)
        .fetch_optional(db)
        .await?)
    }

    /// Os leads aprovados da campanha, pela prioridade.
    pub async fn aprovados_da_campanha(db: &Db, campanha_id: i64) -> Resultado<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM campanha_lead WHERE campanha_id=$1 AND etapa='aprovado' ORDER BY prioridade DESC, id",
        )
        .bind(campanha_id)
        .fetch_all(db)
        .await?)
    }
}
