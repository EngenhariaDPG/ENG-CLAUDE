//! Repositório do CRM: todo o SQL de `atividade` e `oportunidade`.

use super::modelo::{
    Atividade, DadosOportunidade, Estagio, FiltroAtividade, FiltroOportunidade, MotivoPerda,
    Oportunidade, OrigemComercial, TipoAtividade,
};
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::{limites, opcional, padrao_like, Db};
use rust_decimal::Decimal;
use sqlx::{Postgres, QueryBuilder};

/// Todo o SQL das atividades.
pub struct Atividades;

impl Repositorio for Atividades {
    type Entidade = Atividade;
    const TABELA: &'static str = "atividade";
    const NOME: &'static str = "Atividade";
    const APELIDO: &'static str = "a";
    const SELECT: &'static str =
        "SELECT a.id, a.empresa_id, COALESCE(e.nome_fantasia, e.razao_social) AS empresa_nome, \
        a.oportunidade_id, o.codigo AS oportunidade_codigo, a.projeto_id, p.codigo AS projeto_codigo, \
        a.tipo, a.descricao, a.data, a.concluida \
        FROM atividade a JOIN empresa e ON e.id=a.empresa_id \
        LEFT JOIN oportunidade o ON o.id=a.oportunidade_id LEFT JOIN projeto p ON p.id=a.projeto_id";
}

impl Atividades {
    /// Grava a atividade; devolve o id.
    #[allow(clippy::too_many_arguments)]
    pub async fn inserir(
        tx: &mut Tx<'_>,
        empresa_id: i64,
        oportunidade_id: Option<i64>,
        projeto_id: Option<i64>,
        tipo: TipoAtividade,
        descricao: &str,
        data: NaiveDateTime,
        concluida: bool,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO atividade (empresa_id, oportunidade_id, projeto_id, tipo, descricao, data, concluida) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING id",
        )
        .bind(empresa_id)
        .bind(oportunidade_id)
        .bind(projeto_id)
        .bind(tipo.as_str())
        .bind(descricao)
        .bind(data)
        .bind(concluida)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Marca concluída a atividade agendada; `false` se não existe, está arquivada ou já concluída.
    pub async fn concluir(tx: &mut Tx<'_>, id: i64) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE atividade SET concluida=TRUE WHERE id=$1 AND arquivado_em IS NULL AND concluida=FALSE",
        )
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// A lista com filtro (sem as arquivadas): pendentes até a data em ordem de data, ou todas com as
    /// agendadas primeiro e as mais novas antes.
    pub async fn listar(db: &Db, f: &FiltroAtividade) -> Resultado<Vec<Atividade>> {
        let (lim, _) = limites(f.limite, None);
        let mut q: QueryBuilder<Postgres> =
            QueryBuilder::new(format!("{} WHERE a.arquivado_em IS NULL", Self::SELECT));
        for (coluna, valor) in [
            ("a.empresa_id", f.empresa_id),
            ("a.oportunidade_id", f.oportunidade_id),
            ("a.projeto_id", f.projeto_id),
        ] {
            if let Some(v) = valor {
                q.push(format!(" AND {coluna}=")).push_bind(v);
            }
        }
        if let Some(d) = f.pendentes_ate {
            q.push(" AND a.concluida=FALSE AND CAST(a.data AS DATE) <= ")
                .push_bind(d)
                .push(" ORDER BY a.data ASC");
        } else {
            q.push(" ORDER BY a.concluida ASC, a.data DESC");
        }
        q.push(" LIMIT ").push_bind(lim);
        Ok(q.build_query_as().fetch_all(db).await?)
    }
}

/// Todo o SQL das oportunidades.
pub struct Oportunidades;

impl Repositorio for Oportunidades {
    type Entidade = Oportunidade;
    const TABELA: &'static str = "oportunidade";
    const NOME: &'static str = "Oportunidade";
    const APELIDO: &'static str = "o";
    const SELECT: &'static str = "SELECT o.id, o.codigo, o.empresa_id, COALESCE(e.nome_fantasia, e.razao_social) AS empresa_nome, \
        o.servico_id, s.nome AS servico_nome, o.titulo, o.origem_comercial, o.origem_detalhe, o.campanha_id, o.hipotese_id, o.parceiro_id, \
        pa.nome AS parceiro_nome, o.valor_estimado, o.estagio, o.probabilidade, o.motivo_perda, \
        o.proxima_atividade_em, o.fechada_em, o.criado_em, \
        (SELECT a.descricao FROM atividade a WHERE a.oportunidade_id=o.id AND NOT a.concluida AND a.arquivado_em IS NULL \
         ORDER BY a.data LIMIT 1) AS proximo_passo \
        FROM oportunidade o JOIN empresa e ON e.id=o.empresa_id LEFT JOIN servico_catalogo s ON s.id=o.servico_id \
        LEFT JOIN parceiro pa ON pa.id=o.parceiro_id";
}

impl Oportunidades {
    /// Grava a oportunidade (dados já conferidos); devolve o id.
    #[allow(clippy::too_many_arguments)]
    pub async fn inserir(
        tx: &mut Tx<'_>,
        codigo: &str,
        titulo: &str,
        d: &DadosOportunidade,
        servico_id: i64,
        origem: OrigemComercial,
        valor: Decimal,
        estagio: Estagio,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO oportunidade (codigo, empresa_id, servico_id, titulo, origem_comercial, origem_detalhe, campanha_id, hipotese_id, \
             valor_estimado, estagio, probabilidade, proxima_atividade_em, parceiro_id) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13) RETURNING id",
        )
        .bind(codigo)
        .bind(d.empresa_id)
        .bind(servico_id)
        .bind(titulo)
        .bind(origem.as_str())
        .bind(opcional(&d.origem_detalhe))
        .bind(d.campanha_id)
        .bind(d.hipotese_id)
        .bind(valor)
        .bind(estagio.as_str())
        .bind(estagio.probabilidade())
        .bind(d.proxima_atividade_em)
        .bind(d.parceiro_id)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca os dados editáveis (a origem e a hipótese só se vierem).
    pub async fn atualizar(
        tx: &mut Tx<'_>,
        id: i64,
        titulo: &str,
        d: &DadosOportunidade,
        servico_id: i64,
        valor: Decimal,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE oportunidade SET titulo=$1, servico_id=$2, valor_estimado=$3, proxima_atividade_em=$4, \
             origem_comercial=COALESCE($5, origem_comercial), origem_detalhe=$6, hipotese_id=COALESCE($7, hipotese_id), \
             parceiro_id=COALESCE($9, parceiro_id) WHERE id=$8",
        )
        .bind(titulo)
        .bind(servico_id)
        .bind(valor)
        .bind(d.proxima_atividade_em)
        .bind(d.origem_comercial.map(|o| o.as_str()))
        .bind(opcional(&d.origem_detalhe))
        .bind(d.hipotese_id)
        .bind(id)
        .bind(d.parceiro_id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Grava a nota da qualificação e a probabilidade que ela dá no estágio atual.
    pub async fn gravar_nota(tx: &mut Tx<'_>, id: i64, nota: i32) -> Resultado<()> {
        let estagio: String = sqlx::query_scalar("SELECT estagio FROM oportunidade WHERE id=$1")
            .bind(id)
            .fetch_one(&mut **tx)
            .await?;
        let prob = Estagio::de_texto(&estagio)?.probabilidade_com_nota(Some(nota));
        sqlx::query("UPDATE oportunidade SET nota_qualificacao=$1, probabilidade=$2 WHERE id=$3")
            .bind(nota.clamp(0, 100) as i16)
            .bind(prob)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava o estágio (com a probabilidade dele, o motivo da perda e a data de fechamento).
    pub async fn gravar_estagio(
        tx: &mut Tx<'_>,
        id: i64,
        para: Estagio,
        motivo: Option<MotivoPerda>,
    ) -> Resultado<()> {
        let nota: Option<i16> =
            sqlx::query_scalar("SELECT nota_qualificacao FROM oportunidade WHERE id=$1")
                .bind(id)
                .fetch_one(&mut **tx)
                .await?;
        sqlx::query(
            "UPDATE oportunidade SET estagio=$1, probabilidade=$2, motivo_perda=$3, \
             fechada_em=CASE WHEN $4 THEN LOCALTIMESTAMP(3) ELSE NULL END WHERE id=$5",
        )
        .bind(para.as_str())
        .bind(para.probabilidade_com_nota(nota.map(i32::from)))
        .bind(motivo.map(|m| m.as_str()))
        .bind(!para.aberto())
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Grava o valor estimado (o da proposta enviada ou o fechado no aceite).
    pub async fn gravar_valor_estimado(tx: &mut Tx<'_>, id: i64, valor: Decimal) -> Resultado<()> {
        sqlx::query("UPDATE oportunidade SET valor_estimado=$1 WHERE id=$2")
            .bind(valor)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Marca a data do próximo contato.
    pub async fn marcar_proxima_atividade(
        tx: &mut Tx<'_>,
        id: i64,
        data: NaiveDate,
    ) -> Resultado<()> {
        sqlx::query("UPDATE oportunidade SET proxima_atividade_em=$1 WHERE id=$2")
            .bind(data)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// A lista com filtro (sem as arquivadas), das mais novas.
    pub async fn listar(db: &Db, f: &FiltroOportunidade) -> Resultado<Vec<Oportunidade>> {
        let (lim, _) = limites(f.limite.or(Some(500)), None);
        let mut q: QueryBuilder<Postgres> =
            QueryBuilder::new(format!("{} WHERE o.arquivado_em IS NULL", Self::SELECT));
        if let Some(e) = f.empresa_id {
            q.push(" AND o.empresa_id=").push_bind(e);
        }
        if let Some(p) = f.parceiro_id {
            q.push(" AND o.parceiro_id=").push_bind(p);
        }
        if let Some(s) = f.estagio {
            q.push(" AND o.estagio=").push_bind(s.as_str());
        }
        if f.abertas {
            q.push(" AND o.estagio NOT IN ('ganha','perdida')");
        }
        if let Some(t) = opcional(&f.texto) {
            let p = padrao_like(&t);
            q.push(" AND (eng_norm(o.titulo) LIKE ")
                .push_bind(p.clone())
                .push(" OR eng_norm(o.codigo) LIKE ")
                .push_bind(p.clone())
                .push(" OR eng_norm(e.razao_social) LIKE ")
                .push_bind(p.clone())
                .push(" OR eng_norm(e.nome_fantasia) LIKE ")
                .push_bind(p)
                .push(")");
        }
        q.push(" ORDER BY o.criado_em DESC LIMIT ").push_bind(lim);
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// As do funil: abertas e as fechadas nos últimos 90 dias, pelo próximo contato.
    pub async fn do_funil(db: &Db) -> Resultado<Vec<Oportunidade>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE o.arquivado_em IS NULL AND (o.estagio NOT IN ('ganha','perdida') \
             OR o.fechada_em >= CURRENT_DATE - INTERVAL '90 day') ORDER BY o.proxima_atividade_em IS NULL, o.proxima_atividade_em, o.criado_em",
            Self::SELECT
        ))
        .fetch_all(db)
        .await?)
    }
}
