//! Repositório das entradas: todo o SQL de `entrada` e `custo_canal`.

use super::modelo::{
    CustoCanal, DadosEntrada, Entrada, FiltroEntrada, NumerosCanal, SituacaoEntrada,
};
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::{self, Db};
use sqlx::{Postgres, QueryBuilder};

/// Todo o SQL das entradas.
pub struct Entradas;

impl Repositorio for Entradas {
    type Entidade = Entrada;
    const TABELA: &'static str = "entrada";
    const NOME: &'static str = "Contato que chegou";
    const APELIDO: &'static str = "n";
    const SELECT: &'static str = "SELECT n.id, n.recebido_em, n.canal, n.anuncio, n.nome, n.empresa_nome, n.cnpj, n.telefone, \
        n.email, n.cidade, n.mensagem, n.servico_id, s.nome AS servico_nome, n.situacao, n.respondida_em, \
        CAST(EXTRACT(EPOCH FROM (n.respondida_em - n.recebido_em)) / 60 AS BIGINT) AS minutos_resposta, n.empresa_id, \
        n.oportunidade_id, o.codigo AS oportunidade_codigo, o.estagio AS oportunidade_estagio, n.motivo, n.tarefa_id, n.criado_em \
        FROM entrada n LEFT JOIN servico_catalogo s ON s.id=n.servico_id LEFT JOIN oportunidade o ON o.id=n.oportunidade_id";
}

impl Entradas {
    /// Grava o contato; `None` quando o e-mail do formulário já tinha sido registrado.
    pub async fn inserir(tx: &mut Tx<'_>, d: &DadosEntrada) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "INSERT INTO entrada (recebido_em, canal, anuncio, nome, empresa_nome, cnpj, telefone, email, cidade, mensagem, servico_id, \
             email_message_id) VALUES (COALESCE($1, LOCALTIMESTAMP(3)), $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
             ON CONFLICT DO NOTHING RETURNING id",
        )
        .bind(d.recebido_em)
        .bind(d.canal.map(|c| c.as_str()))
        .bind(&d.anuncio)
        .bind(&d.nome)
        .bind(&d.empresa_nome)
        .bind(&d.cnpj)
        .bind(&d.telefone)
        .bind(&d.email)
        .bind(&d.cidade)
        .bind(&d.mensagem)
        .bind(d.servico_id)
        .bind(&d.email_message_id)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// Liga a tarefa "responder".
    pub async fn ligar_tarefa(tx: &mut Tx<'_>, id: i64, tarefa_id: i64) -> Resultado<()> {
        sqlx::query("UPDATE entrada SET tarefa_id=$1 WHERE id=$2")
            .bind(tarefa_id)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava a situação (respondida marca a hora da primeira resposta).
    pub async fn gravar_situacao(
        tx: &mut Tx<'_>,
        id: i64,
        s: SituacaoEntrada,
        motivo: Option<&str>,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE entrada SET situacao=$1, motivo=$2, respondida_em = CASE WHEN $1 IN ('respondida','oportunidade') \
             THEN COALESCE(respondida_em, LOCALTIMESTAMP(3)) ELSE respondida_em END WHERE id=$3",
        )
        .bind(s.as_str())
        .bind(motivo)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Liga a empresa e a oportunidade criadas.
    pub async fn ligar_oportunidade(
        tx: &mut Tx<'_>,
        id: i64,
        empresa_id: i64,
        oportunidade_id: i64,
    ) -> Resultado<()> {
        sqlx::query("UPDATE entrada SET empresa_id=$1, oportunidade_id=$2 WHERE id=$3")
            .bind(empresa_id)
            .bind(oportunidade_id)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Os contatos com filtro (até 1.000), os mais novos primeiro.
    pub async fn listar(db: &Db, f: &FiltroEntrada) -> Resultado<Vec<Entrada>> {
        let mut q = QueryBuilder::new(Self::SELECT);
        filtrar(&mut q, f);
        q.push(" ORDER BY n.recebido_em DESC, n.id DESC LIMIT 1000");
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// Os ids que casam com o filtro (para o lote).
    pub async fn ids(db: &Db, f: &FiltroEntrada) -> Resultado<Vec<i64>> {
        let mut q = QueryBuilder::new("SELECT n.id FROM entrada n");
        filtrar(&mut q, f);
        q.push(" ORDER BY n.id LIMIT 5001");
        Ok(q.build_query_scalar().fetch_all(db).await?)
    }

    /// Contatos novos sem resposta (todos, e os que esperam há mais de 2 horas).
    pub async fn sem_resposta(db: &Db) -> Resultado<(i64, i64)> {
        Ok(sqlx::query_as(
            "SELECT COUNT(*), COUNT(*) FILTER (WHERE recebido_em < LOCALTIMESTAMP(3) - INTERVAL '2 hour') \
             FROM entrada WHERE situacao='nova' AND arquivado_em IS NULL",
        )
        .fetch_one(db)
        .await?)
    }

    /// Os números de cada canal nos últimos `dias` dias, com o custo dos anúncios dos meses do
    /// período.
    pub async fn por_canal(db: &Db, dias: i64) -> Resultado<Vec<NumerosCanal>> {
        Ok(sqlx::query_as(
            "WITH e AS (SELECT n.*, o.estagio, o.valor_estimado FROM entrada n LEFT JOIN oportunidade o ON o.id=n.oportunidade_id \
               WHERE n.arquivado_em IS NULL AND n.recebido_em >= CURRENT_DATE - $1::int), \
             c AS (SELECT canal, SUM(valor) AS custo FROM custo_canal WHERE mes >= date_trunc('month', CURRENT_DATE - $1::int) GROUP BY canal) \
             SELECT k.canal, COUNT(e.id) AS entradas, COUNT(e.respondida_em) AS respondidas, \
             COUNT(*) FILTER (WHERE e.respondida_em <= e.recebido_em + INTERVAL '2 hour') AS rapidas, \
             CAST(AVG(EXTRACT(EPOCH FROM (e.respondida_em - e.recebido_em)) / 60) AS DOUBLE PRECISION) AS minutos_medio, \
             COUNT(e.oportunidade_id) AS oportunidades, COUNT(*) FILTER (WHERE e.estagio='ganha') AS ganhas, \
             COALESCE(SUM(e.valor_estimado) FILTER (WHERE e.estagio='ganha'), 0) AS valor_ganho, COALESCE(MAX(c.custo), 0) AS custo \
             FROM (SELECT canal FROM entrada WHERE recebido_em >= CURRENT_DATE - $1::int UNION SELECT canal FROM c) k \
             LEFT JOIN e ON e.canal=k.canal LEFT JOIN c ON c.canal=k.canal GROUP BY k.canal ORDER BY COUNT(e.id) DESC",
        )
        .bind(dias as i32)
        .fetch_all(db)
        .await?)
    }

    /// Grava (ou troca) o custo de um canal no mês.
    pub async fn gravar_custo(tx: &mut Tx<'_>, c: &CustoCanal) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO custo_canal (mes, canal, anuncio, valor) VALUES ($1, $2, $3, $4) \
             ON CONFLICT (mes, canal, anuncio) DO UPDATE SET valor=EXCLUDED.valor",
        )
        .bind(c.mes)
        .bind(&c.canal)
        .bind(&c.anuncio)
        .bind(c.valor)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Os custos dos últimos 12 meses.
    pub async fn custos(db: &Db) -> Resultado<Vec<CustoCanal>> {
        Ok(sqlx::query_as(
            "SELECT mes, canal, anuncio, valor FROM custo_canal WHERE mes >= date_trunc('month', CURRENT_DATE) - INTERVAL '11 month' \
             ORDER BY mes DESC, canal, anuncio",
        )
        .fetch_all(db)
        .await?)
    }
}

/// O WHERE dos contatos que chegaram.
fn filtrar(q: &mut QueryBuilder<'_, Postgres>, f: &FiltroEntrada) {
    q.push(" WHERE n.arquivado_em IS NULL");
    match f.situacao {
        Some(s) => {
            q.push(" AND n.situacao=").push_bind(s.as_str());
        }
        None => {
            q.push(" AND n.situacao<>'descartada'");
        }
    }
    if let Some(c) = f.canal {
        q.push(" AND n.canal=").push_bind(c.as_str());
    }
    if let Some(ids) = f.ids.as_ref().filter(|v| !v.is_empty()) {
        q.push(" AND n.id = ANY(").push_bind(ids.clone()).push(")");
    }
    let dias = f.dias.unwrap_or(90).clamp(1, 3650) as i32;
    q.push(" AND n.recebido_em >= CURRENT_DATE - ")
        .push_bind(dias);
    if let Some(t) = db::opcional(&f.texto) {
        let like = db::padrao_like(&t);
        // telefone: só quando a busca tem dígitos (senão um padrão que não casa)
        let digitos = Some(eng_plataforma::texto::so_digitos(&t))
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| "§".into());
        q.push(" AND (eng_norm(n.nome) LIKE ")
            .push_bind(like.clone())
            .push(" OR eng_norm(n.empresa_nome) LIKE ")
            .push_bind(like.clone())
            .push(" OR eng_norm(n.mensagem) LIKE ")
            .push_bind(like)
            .push(" OR n.telefone LIKE ")
            .push_bind(format!("%{digitos}%"))
            .push(" OR lower(n.email) LIKE ")
            .push_bind(format!("%{}%", t.to_lowercase()))
            .push(")");
    }
}
