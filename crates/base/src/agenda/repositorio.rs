//! Repositório da agenda: todo o SQL da tabela `tarefa`, e as leituras de apoio do resumo do dia
//! (títulos vencidos e leads aprovados, de módulos de cima que o Base não pode chamar).

use super::modelo::{FiltroTarefa, NovaTarefa, Tarefa};
use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::{opcional, Db};
use sqlx::types::Json;
use sqlx::{Postgres, QueryBuilder};

/// Todo o SQL das tarefas.
pub struct Tarefas;

impl Repositorio for Tarefas {
    type Entidade = Tarefa;
    const TABELA: &'static str = "tarefa";
    const NOME: &'static str = "Tarefa";
    const APELIDO: &'static str = "t";
    const SELECT: &'static str = "SELECT t.id, t.tipo, t.titulo, t.descricao, t.data, t.prioridade, t.estado, t.origem_tipo, \
        t.origem_id, t.empresa_id, COALESCE(e.nome_fantasia, e.razao_social) AS empresa_nome, t.oportunidade_id, \
        o.codigo AS oportunidade_codigo, t.lead_id, t.contexto, t.resultado, t.adiamentos, t.criado_por, t.concluida_em, t.criado_em \
        FROM tarefa t LEFT JOIN empresa e ON e.id=t.empresa_id LEFT JOIN oportunidade o ON o.id=t.oportunidade_id";
}

impl Tarefas {
    /// Quantas tarefas automáticas não urgentes estão pendentes no dia (para o limite diário).
    pub async fn automaticas_no_dia(tx: &mut Tx<'_>, d: NaiveDate) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COUNT(*) FROM tarefa WHERE estado='pendente' AND data=$1 AND prioridade>1 AND criado_por='sistema'",
        )
        .bind(d)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Grava a tarefa pendente na data; `None` se a `chave_unica` já existia.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        t: &NovaTarefa,
        data: NaiveDate,
    ) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "INSERT INTO tarefa (tipo, titulo, descricao, data, prioridade, estado, origem_tipo, origem_id, empresa_id, \
             oportunidade_id, lead_id, contexto, chave_unica, criado_por) VALUES ($1, $2, $3, $4, $5, 'pendente', $6, $7, $8, $9, $10, $11, $12, $13) \
             ON CONFLICT DO NOTHING RETURNING id",
        )
        .bind(t.tipo.chars().take(30).collect::<String>())
        .bind(t.titulo.chars().take(250).collect::<String>())
        .bind(&t.descricao)
        .bind(data)
        .bind(t.prioridade.clamp(1, 3))
        .bind(&t.origem_tipo)
        .bind(t.origem_id)
        .bind(t.empresa_id)
        .bind(t.oportunidade_id)
        .bind(t.lead_id)
        .bind(t.contexto.as_ref().map(Json))
        .bind(&t.chave_unica)
        .bind(&t.criado_por)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// Já existe tarefa com essa `chave_unica` (pendente ou não)?
    pub async fn existe_chave(tx: &mut Tx<'_>, chave: &str) -> Resultado<bool> {
        let r: Option<i64> = sqlx::query_scalar("SELECT id FROM tarefa WHERE chave_unica=$1")
            .bind(chave)
            .fetch_optional(&mut **tx)
            .await?;
        Ok(r.is_some())
    }

    /// Troca título e descrição; data e prioridade só se vierem.
    pub async fn atualizar(
        tx: &mut Tx<'_>,
        id: i64,
        titulo: &str,
        descricao: Option<&str>,
        data: Option<NaiveDate>,
        prioridade: Option<i16>,
    ) -> Resultado<()> {
        sqlx::query("UPDATE tarefa SET titulo=$1, descricao=$2, data=COALESCE($3, data), prioridade=COALESCE($4, prioridade) WHERE id=$5")
            .bind(titulo)
            .bind(descricao)
            .bind(data)
            .bind(prioridade)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Fecha a tarefa como concluída ou descartada, com o resultado (ou o motivo).
    pub async fn fechar(
        tx: &mut Tx<'_>,
        id: i64,
        estado: &str,
        resultado: Option<&str>,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE tarefa SET estado=$1, resultado=$2, concluida_em=LOCALTIMESTAMP(3) WHERE id=$3",
        )
        .bind(estado)
        .bind(resultado)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Os modelos de mensagem personalizados (tipo, assunto, texto).
    pub async fn modelos(db: &Db) -> Resultado<Vec<(String, Option<String>, String)>> {
        Ok(
            sqlx::query_as("SELECT tipo, assunto, texto FROM modelo_tarefa")
                .fetch_all(db)
                .await?,
        )
    }

    /// Grava (ou troca) o modelo de mensagem do tipo.
    pub async fn gravar_modelo(
        db: &Db,
        tipo: &str,
        assunto: Option<String>,
        texto: &str,
    ) -> Resultado<()> {
        sqlx::query("INSERT INTO modelo_tarefa (tipo, assunto, texto) VALUES ($1, $2, $3) ON CONFLICT (tipo) DO UPDATE SET assunto=EXCLUDED.assunto, texto=EXCLUDED.texto")
            .bind(tipo)
            .bind(assunto)
            .bind(texto)
            .execute(db)
            .await?;
        Ok(())
    }

    /// Tira a personalização do tipo (volta o modelo padrão).
    pub async fn restaurar_modelo(db: &Db, tipo: &str) -> Resultado<()> {
        sqlx::query("DELETE FROM modelo_tarefa WHERE tipo=$1")
            .bind(tipo)
            .execute(db)
            .await?;
        Ok(())
    }

    /// Conclui as tarefas pendentes da lista com o resultado; devolve quantas.
    pub async fn concluir_varias(tx: &mut Tx<'_>, ids: &[i64], resultado: &str) -> Resultado<u64> {
        let r = sqlx::query(
            "UPDATE tarefa SET estado='concluida', resultado=$1, concluida_em=LOCALTIMESTAMP(3) \
             WHERE id = ANY($2) AND estado='pendente'",
        )
        .bind(resultado)
        .bind(ids)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected())
    }

    /// Conclui as pendentes que nasceram do registro (`origem_tipo` + `origem_id`) com o resultado;
    /// devolve quantas.
    pub async fn concluir_da_origem(
        tx: &mut Tx<'_>,
        origem_tipo: &str,
        origem_id: i64,
        resultado: &str,
    ) -> Resultado<u64> {
        let r = sqlx::query(
            "UPDATE tarefa SET estado='concluida', resultado=$1, concluida_em=LOCALTIMESTAMP(3) \
             WHERE origem_tipo=$2 AND origem_id=$3 AND estado='pendente'",
        )
        .bind(resultado)
        .bind(origem_tipo)
        .bind(origem_id)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected())
    }

    /// Descarta as pendentes que nasceram do registro (`origem_tipo` + `origem_id`) com o motivo;
    /// devolve quantas.
    pub async fn descartar_da_origem(
        tx: &mut Tx<'_>,
        origem_tipo: &str,
        origem_id: i64,
        motivo: &str,
    ) -> Resultado<u64> {
        let r = sqlx::query(
            "UPDATE tarefa SET estado='descartada', resultado=$1, concluida_em=LOCALTIMESTAMP(3) \
             WHERE origem_tipo=$2 AND origem_id=$3 AND estado='pendente'",
        )
        .bind(motivo)
        .bind(origem_tipo)
        .bind(origem_id)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected())
    }

    /// Muda a data (adiamento), contando quantas vezes foi adiada.
    pub async fn adiar(tx: &mut Tx<'_>, id: i64, data: NaiveDate) -> Resultado<()> {
        sqlx::query("UPDATE tarefa SET data=$1, adiamentos=adiamentos+1 WHERE id=$2")
            .bind(data)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// A lista com filtro: pendentes primeiro, por data e prioridade.
    pub async fn listar(db: &Db, f: &FiltroTarefa) -> Resultado<Vec<Tarefa>> {
        let mut q: QueryBuilder<Postgres> =
            QueryBuilder::new(format!("{} WHERE 1=1", Self::SELECT));
        if let Some(e) = f.estado {
            q.push(" AND t.estado=").push_bind(e.as_str());
        }
        if let Some(t) = opcional(&f.tipo) {
            q.push(" AND t.tipo=").push_bind(t);
        }
        if let Some(d) = f.de {
            q.push(" AND t.data>=").push_bind(d);
        }
        if let Some(d) = f.ate {
            q.push(" AND t.data<=").push_bind(d);
        }
        for (coluna, valor) in [
            ("t.empresa_id", f.empresa_id),
            ("t.oportunidade_id", f.oportunidade_id),
            ("t.lead_id", f.lead_id),
        ] {
            if let Some(v) = valor {
                q.push(format!(" AND {coluna}=")).push_bind(v);
            }
        }
        q.push(" ORDER BY t.estado='pendente' DESC, t.data, t.prioridade, t.id LIMIT ")
            .push_bind(f.limite.unwrap_or(300).clamp(1, 2000));
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// As pendentes até a data, por data e prioridade.
    pub async fn pendentes_ate(db: &Db, ate: NaiveDate) -> Resultado<Vec<Tarefa>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE t.estado='pendente' AND t.data <= $1 ORDER BY t.data, t.prioridade, t.id",
            Self::SELECT
        ))
        .bind(ate)
        .fetch_all(db)
        .await?)
    }

    /// Quantas foram concluídas hoje.
    pub async fn concluidas_hoje(db: &Db) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COUNT(*) FROM tarefa WHERE estado='concluida' AND concluida_em >= CURRENT_DATE",
        )
        .fetch_one(db)
        .await?)
    }
}

/// Leituras de apoio a tabelas de módulos de cima (CRM, Financeiro, Prospecção), só de leitura.
pub struct ApoioAgenda;

impl ApoioAgenda {
    /// A empresa da oportunidade.
    pub async fn empresa_da_oportunidade(db: &Db, oportunidade_id: i64) -> Resultado<Option<i64>> {
        Ok(
            sqlx::query_scalar("SELECT empresa_id FROM oportunidade WHERE id=$1")
                .bind(oportunidade_id)
                .fetch_optional(db)
                .await?,
        )
    }

    /// Leads com mensagens aprovadas esperando o primeiro contato.
    pub async fn leads_aprovados(db: &Db) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COUNT(*) FROM campanha_lead l JOIN campanha c ON c.id=l.campanha_id WHERE l.etapa='aprovado' AND c.arquivado_em IS NULL",
        )
        .fetch_one(db)
        .await?)
    }
}
