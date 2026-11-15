//! Repositório de vendas: todo o SQL de `motivo_compra`, `segmento`, `hipotese`,
//! `hipotese_motivo`, `evidencia` e `meta_comercial` (campanhas, oportunidades, propostas,
//! títulos, OS, atividades e tarefas entram só como leitura de apoio).

#![allow(clippy::type_complexity)]

use super::hipoteses::{Evidencia, HipoteseLinha};
use super::metas::ContagemOrigem;
use super::motivos::{Motivo, TipoMotivo};
use crate::campanha::Filtros;
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use sqlx::types::Json;

/// Todo o SQL dos motivos de compra.
pub struct Motivos;

impl Motivos {
    /// Os motivos (os arquivados também, se pedido), dos mais fortes.
    pub async fn listar(db: &Db, incluir_arquivados: bool) -> Resultado<Vec<Motivo>> {
        let filtro = if incluir_arquivados {
            ""
        } else {
            "WHERE arquivado_em IS NULL"
        };
        Ok(sqlx::query_as(&format!(
            "SELECT id, tipo, descricao, referencia, forca, origem, arquivado_em FROM motivo_compra {filtro} ORDER BY forca DESC, tipo, descricao"
        ))
        .fetch_all(db)
        .await?)
    }

    /// As ligações motivo → serviço (leitura do catálogo).
    pub async fn servicos(db: &Db) -> Resultado<Vec<(i64, i64)>> {
        Ok(
            sqlx::query_as("SELECT motivo_id, servico_id FROM servico_motivo")
                .fetch_all(db)
                .await?,
        )
    }

    /// Grava um motivo novo; devolve o id.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        tipo: TipoMotivo,
        descricao: &str,
        referencia: Option<&str>,
        forca: i16,
        origem: &str,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO motivo_compra (tipo, descricao, referencia, forca, origem) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(tipo.as_str())
        .bind(descricao)
        .bind(referencia)
        .bind(forca)
        .bind(origem)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca o motivo (editar um da base ou da IA o torna do engenheiro).
    pub async fn atualizar(
        tx: &mut Tx<'_>,
        id: i64,
        tipo: TipoMotivo,
        descricao: &str,
        referencia: Option<&str>,
        forca: i16,
    ) -> Resultado<()> {
        sqlx::query("UPDATE motivo_compra SET tipo=$1, descricao=$2, referencia=$3, forca=$4, origem='engenheiro' WHERE id=$5")
            .bind(tipo.as_str())
            .bind(descricao)
            .bind(referencia)
            .bind(forca)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}

/// Todo o SQL dos segmentos.
pub struct Segmentos;

impl Segmentos {
    /// Os segmentos ativos, por nome.
    pub async fn listar(db: &Db) -> Resultado<Vec<super::segmentos::Segmento>> {
        Ok(sqlx::query_as(
            "SELECT id, nome, filtros, arquivado_em FROM segmento WHERE arquivado_em IS NULL ORDER BY nome",
        )
        .fetch_all(db)
        .await?)
    }

    /// O segmento `id`.
    pub async fn buscar(db: &Db, id: i64) -> Resultado<Option<super::segmentos::Segmento>> {
        Ok(
            sqlx::query_as("SELECT id, nome, filtros, arquivado_em FROM segmento WHERE id=$1")
                .bind(id)
                .fetch_optional(db)
                .await?,
        )
    }

    /// Grava um segmento novo; devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, nome: &str, filtros: &Filtros) -> Resultado<i64> {
        Ok(
            sqlx::query_scalar("INSERT INTO segmento (nome, filtros) VALUES ($1, $2) RETURNING id")
                .bind(nome)
                .bind(Json(filtros))
                .fetch_one(&mut **tx)
                .await?,
        )
    }

    /// Troca nome e filtros.
    pub async fn atualizar(
        tx: &mut Tx<'_>,
        id: i64,
        nome: &str,
        filtros: &Filtros,
    ) -> Resultado<()> {
        sqlx::query("UPDATE segmento SET nome=$1, filtros=$2 WHERE id=$3")
            .bind(nome)
            .bind(Json(filtros))
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}

/// Todo o SQL das hipóteses, dos motivos delas e das evidências.
pub struct Hipoteses;

impl Repositorio for Hipoteses {
    type Entidade = HipoteseLinha;
    const TABELA: &'static str = "hipotese";
    const NOME: &'static str = "Hipótese";
    const APELIDO: &'static str = "h";
    const SELECT: &'static str = "SELECT h.id, h.codigo, h.nome, h.servico_id, s.nome AS servico_nome, s.preco_base, h.segmento_id, \
        g.nome AS segmento_nome, h.ticket, h.situacao, h.tamanho, h.tamanho_em, h.taxa_real, h.notas, h.decisao, h.origem, \
        h.criado_em, h.arquivado_em FROM hipotese h JOIN servico_catalogo s ON s.id=h.servico_id JOIN segmento g ON g.id=h.segmento_id";
}

/// Os dados da hipótese para gravar.
pub struct HipoteseNova<'a> {
    /// Nome.
    pub nome: &'a str,
    /// Serviço do catálogo (id).
    pub servico_id: i64,
    /// Segmento (id).
    pub segmento_id: i64,
    /// Ticket esperado.
    pub ticket: Option<Decimal>,
    /// Anotações livres.
    pub notas: Option<String>,
}

impl Hipoteses {
    /// As hipóteses não arquivadas (sem as abandonadas, a menos que pedidas).
    pub async fn listar(db: &Db, incluir_abandonadas: bool) -> Resultado<Vec<HipoteseLinha>> {
        let filtro = if incluir_abandonadas {
            ""
        } else {
            "AND h.situacao<>'abandonada'"
        };
        Ok(sqlx::query_as(&format!(
            "{} WHERE h.arquivado_em IS NULL {filtro}",
            Self::SELECT
        ))
        .fetch_all(db)
        .await?)
    }

    /// Os motivos ligados à hipótese, dos mais fortes.
    pub async fn motivos(db: &Db, hipotese_id: i64) -> Resultado<Vec<Motivo>> {
        Ok(sqlx::query_as(
            "SELECT m.id, m.tipo, m.descricao, m.referencia, m.forca, m.origem, m.arquivado_em FROM hipotese_motivo hm \
             JOIN motivo_compra m ON m.id=hm.motivo_id WHERE hm.hipotese_id=$1 ORDER BY m.forca DESC",
        )
        .bind(hipotese_id)
        .fetch_all(db)
        .await?)
    }

    /// As evidências ativas da hipótese, das mais novas.
    pub async fn evidencias(db: &Db, hipotese_id: i64) -> Resultado<Vec<Evidencia>> {
        Ok(sqlx::query_as(
            "SELECT id, hipotese_id, tipo, descricao, link, pontos, origem, criado_em FROM evidencia \
             WHERE hipotese_id=$1 AND arquivado_em IS NULL ORDER BY criado_em DESC",
        )
        .bind(hipotese_id)
        .fetch_all(db)
        .await?)
    }

    /// Tipo e pontos das evidências ativas.
    pub async fn pontos(db: &Db, hipotese_id: i64) -> Resultado<Vec<(String, i32)>> {
        Ok(sqlx::query_as(
            "SELECT tipo, pontos FROM evidencia WHERE hipotese_id=$1 AND arquivado_em IS NULL",
        )
        .bind(hipotese_id)
        .fetch_all(db)
        .await?)
    }

    /// Os pilotos (campanhas) da hipótese, dos mais novos (leitura de apoio).
    pub async fn pilotos(db: &Db, hipotese_id: i64) -> Resultado<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM campanha WHERE hipotese_id=$1 AND piloto ORDER BY id DESC",
        )
        .bind(hipotese_id)
        .fetch_all(db)
        .await?)
    }

    /// Quantos pilotos ativos a hipótese tem (leitura de apoio).
    pub async fn pilotos_ativos(db: &Db, hipotese_id: i64) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COUNT(*) FROM campanha WHERE hipotese_id=$1 AND piloto AND status='ativa' AND arquivado_em IS NULL",
        )
        .bind(hipotese_id)
        .fetch_one(db)
        .await?)
    }

    /// Já há hipótese ativa para o serviço no segmento?
    pub async fn existe(db: &Db, servico_id: i64, segmento_id: i64) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM hipotese WHERE servico_id=$1 AND segmento_id=$2 AND arquivado_em IS NULL)",
        )
        .bind(servico_id)
        .bind(segmento_id)
        .fetch_one(db)
        .await?)
    }

    /// Grava uma hipótese nova (ideia); devolve o id.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        codigo: &str,
        h: &HipoteseNova<'_>,
        origem: &str,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO hipotese (codigo, nome, servico_id, segmento_id, ticket, situacao, notas, origem) VALUES ($1, $2, $3, $4, $5, 'ideia', $6, $7) RETURNING id",
        )
        .bind(codigo)
        .bind(h.nome)
        .bind(h.servico_id)
        .bind(h.segmento_id)
        .bind(h.ticket)
        .bind(&h.notas)
        .bind(origem)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// O segmento atual da hipótese (travada).
    pub async fn segmento_de(tx: &mut Tx<'_>, id: i64) -> Resultado<Option<i64>> {
        Ok(
            sqlx::query_scalar("SELECT segmento_id FROM hipotese WHERE id=$1 FOR UPDATE")
                .bind(id)
                .fetch_optional(&mut **tx)
                .await?,
        )
    }

    /// Troca os dados (vira do engenheiro); trocar o segmento apaga o tamanho medido.
    pub async fn atualizar(
        tx: &mut Tx<'_>,
        id: i64,
        h: &HipoteseNova<'_>,
        mesmo_segmento: bool,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE hipotese SET nome=$1, servico_id=$2, segmento_id=$3, ticket=$4, notas=$5, origem='engenheiro', \
             tamanho=CASE WHEN $6 THEN tamanho ELSE NULL END, tamanho_em=CASE WHEN $6 THEN tamanho_em ELSE NULL END WHERE id=$7",
        )
        .bind(h.nome)
        .bind(h.servico_id)
        .bind(h.segmento_id)
        .bind(h.ticket)
        .bind(&h.notas)
        .bind(mesmo_segmento)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Os motivos da hipótese passam a ser estes.
    pub async fn trocar_motivos(tx: &mut Tx<'_>, id: i64, motivos: &[i64]) -> Resultado<()> {
        sqlx::query("DELETE FROM hipotese_motivo WHERE hipotese_id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        for m in motivos {
            sqlx::query("INSERT INTO hipotese_motivo (hipotese_id, motivo_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
                .bind(id)
                .bind(m)
                .execute(&mut **tx)
                .await?;
        }
        Ok(())
    }

    /// As hipóteses do segmento perdem o tamanho medido.
    pub async fn esquecer_tamanho_do_segmento(tx: &mut Tx<'_>, segmento_id: i64) -> Resultado<()> {
        sqlx::query("UPDATE hipotese SET tamanho=NULL, tamanho_em=NULL WHERE segmento_id=$1")
            .bind(segmento_id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// As hipóteses dos segmentos que usam o setor perdem o tamanho medido.
    pub async fn esquecer_tamanho_do_setor(tx: &mut Tx<'_>, setor_id: i64) -> Resultado<()> {
        sqlx::query(
            "UPDATE hipotese h SET tamanho=NULL, tamanho_em=NULL FROM segmento s \
             WHERE s.id=h.segmento_id AND s.filtros->'setores' @> to_jsonb($1::bigint)",
        )
        .bind(setor_id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// A hipótese ainda em ideia passa a "em piloto".
    pub async fn por_em_piloto(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE hipotese SET situacao='em_piloto' WHERE id=$1 AND situacao='ideia'")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava o tamanho medido agora.
    pub async fn gravar_tamanho(tx: &mut Tx<'_>, id: i64, tamanho: i32) -> Resultado<()> {
        sqlx::query("UPDATE hipotese SET tamanho=$1, tamanho_em=LOCALTIMESTAMP(3) WHERE id=$2")
            .bind(tamanho)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava a situação (e a decisão, se vier).
    pub async fn gravar_situacao(
        tx: &mut Tx<'_>,
        id: i64,
        situacao: &str,
        decisao: Option<String>,
        taxa_real: Option<Decimal>,
    ) -> Resultado<()> {
        sqlx::query("UPDATE hipotese SET situacao=$1, decisao=COALESCE($2, decisao), taxa_real=COALESCE($3, taxa_real) WHERE id=$4")
            .bind(situacao)
            .bind(decisao)
            .bind(taxa_real)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// A sugestão da IA passa a ser do engenheiro; `false` se não existe.
    pub async fn aceitar(tx: &mut Tx<'_>, id: i64) -> Resultado<bool> {
        let r = sqlx::query("UPDATE hipotese SET origem='engenheiro' WHERE id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(r.rows_affected() > 0)
    }

    /// Grava a evidência; devolve o id.
    pub async fn inserir_evidencia(
        tx: &mut Tx<'_>,
        hipotese_id: i64,
        tipo: &str,
        descricao: &str,
        link: Option<String>,
        pontos: i32,
        origem: &str,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO evidencia (hipotese_id, tipo, descricao, link, pontos, origem) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
        )
        .bind(hipotese_id)
        .bind(tipo)
        .bind(descricao)
        .bind(link)
        .bind(pontos)
        .bind(origem)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// A hipótese da evidência (travada).
    pub async fn hipotese_da_evidencia(tx: &mut Tx<'_>, id: i64) -> Resultado<Option<i64>> {
        Ok(
            sqlx::query_scalar("SELECT hipotese_id FROM evidencia WHERE id=$1 FOR UPDATE")
                .bind(id)
                .fetch_optional(&mut **tx)
                .await?,
        )
    }

    /// Arquiva a evidência.
    pub async fn arquivar_evidencia(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE evidencia SET arquivado_em=LOCALTIMESTAMP(3) WHERE id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}

/// O SQL das metas e as leituras dos números comerciais (só leitura nas outras tabelas).
pub struct NumerosComerciais;

impl NumerosComerciais {
    /// Grava (ou troca) a meta do mês.
    pub async fn gravar_meta(tx: &mut Tx<'_>, mes: &str, valor: Decimal) -> Resultado<()> {
        sqlx::query("INSERT INTO meta_comercial (mes, valor) VALUES ($1, $2) ON CONFLICT (mes) DO UPDATE SET valor=EXCLUDED.valor")
            .bind(mes)
            .bind(valor)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// A meta do mês, se definida.
    pub async fn meta(db: &Db, mes: &str) -> Resultado<Option<Decimal>> {
        Ok(
            sqlx::query_scalar("SELECT valor FROM meta_comercial WHERE mes=$1")
                .bind(mes)
                .fetch_optional(db)
                .await?,
        )
    }

    /// O valor das oportunidades ganhas entre as datas.
    pub async fn vendido(db: &Db, inicio: NaiveDate, fim: NaiveDate) -> Resultado<Option<Decimal>> {
        Ok(sqlx::query_scalar(
            "SELECT SUM(valor_estimado) FROM oportunidade WHERE estagio='ganha' AND arquivado_em IS NULL AND fechada_em >= $1 AND fechada_em < $2::date + INTERVAL '1 day'",
        )
        .bind(inicio)
        .bind(fim)
        .fetch_one(db)
        .await?)
    }

    /// Leads, abordadas, responderam, conversas e recusas da campanha.
    pub async fn leads_da_campanha(
        db: &Db,
        campanha_id: i64,
    ) -> Resultado<(i64, Decimal, Decimal, Decimal, Decimal)> {
        Ok(sqlx::query_as(
            "SELECT COUNT(*), COALESCE(SUM(CASE WHEN contatado_em IS NOT NULL THEN 1 ELSE 0 END),0)::numeric, COALESCE(SUM(CASE WHEN respondeu THEN 1 ELSE 0 END),0)::numeric, \
             COALESCE(SUM(CASE WHEN etapa='convertido' OR ultimo_resultado IN ('interessado','retornar') THEN 1 ELSE 0 END),0)::numeric, \
             COALESCE(SUM(CASE WHEN ultimo_resultado IN ('sem_interesse','nao_contatar') THEN 1 ELSE 0 END),0)::numeric FROM campanha_lead WHERE campanha_id=$1",
        )
        .bind(campanha_id)
        .fetch_one(db)
        .await?)
    }

    /// Quantas oportunidades da campanha receberam proposta.
    pub async fn propostas_da_campanha(db: &Db, campanha_id: i64) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COUNT(DISTINCT p.oportunidade_id) FROM proposta p JOIN oportunidade o ON o.id=p.oportunidade_id \
             WHERE o.campanha_id=$1 AND p.enviada_em IS NOT NULL",
        )
        .bind(campanha_id)
        .fetch_one(db)
        .await?)
    }

    /// Ganhas e o valor delas na campanha.
    pub async fn fechadas_da_campanha(
        db: &Db,
        campanha_id: i64,
    ) -> Resultado<(i64, Option<Decimal>)> {
        Ok(sqlx::query_as(
            "SELECT COUNT(*), SUM(valor_estimado) FROM oportunidade WHERE campanha_id=$1 AND estagio='ganha'",
        )
        .bind(campanha_id)
        .fetch_one(db)
        .await?)
    }

    /// Ganhas, perdidas, ticket médio e dias para fechar (últimos 12 meses).
    pub async fn fechamentos(
        db: &Db,
    ) -> Resultado<(Decimal, Decimal, Option<Decimal>, Option<Decimal>)> {
        Ok(sqlx::query_as(
            "SELECT COALESCE(SUM(CASE WHEN estagio='ganha' THEN 1 ELSE 0 END),0)::numeric, COALESCE(SUM(CASE WHEN estagio='perdida' THEN 1 ELSE 0 END),0)::numeric, \
             AVG(CASE WHEN estagio='ganha' AND valor_estimado>0 THEN valor_estimado ELSE NULL END), \
             AVG(CASE WHEN estagio='ganha' THEN (CAST(fechada_em AS DATE) - CAST(criado_em AS DATE)) ELSE NULL END) \
             FROM oportunidade WHERE arquivado_em IS NULL AND fechada_em >= CURRENT_DATE - INTERVAL '12 month'",
        )
        .fetch_one(db)
        .await?)
    }

    /// Propostas aceitas e decididas (últimos 12 meses).
    pub async fn propostas_decididas(db: &Db) -> Resultado<(Decimal, Decimal)> {
        Ok(sqlx::query_as(
            "SELECT COALESCE(SUM(CASE WHEN status='aceita' THEN 1 ELSE 0 END),0)::numeric, COALESCE(SUM(CASE WHEN status IN ('aceita','recusada','expirada') THEN 1 ELSE 0 END),0)::numeric FROM proposta \
             WHERE arquivado_em IS NULL AND enviada_em >= CURRENT_DATE - INTERVAL '12 month'",
        )
        .fetch_one(db)
        .await?)
    }

    /// O preço base médio do catálogo.
    pub async fn preco_medio_do_catalogo(db: &Db) -> Resultado<Option<Decimal>> {
        Ok(sqlx::query_scalar(
            "SELECT AVG(preco_base) FROM servico_catalogo WHERE arquivado_em IS NULL AND preco_base>0",
        )
        .fetch_one(db)
        .await?)
    }

    /// Abordagens e respostas em todas as campanhas.
    pub async fn respostas(db: &Db) -> Resultado<(Decimal, Decimal)> {
        Ok(sqlx::query_as(
            "SELECT COALESCE(SUM(CASE WHEN contatado_em IS NOT NULL THEN 1 ELSE 0 END),0)::numeric, COALESCE(SUM(CASE WHEN respondeu THEN 1 ELSE 0 END),0)::numeric FROM campanha_lead",
        )
        .fetch_one(db)
        .await?)
    }

    /// Oportunidades abertas (probabilidade, valor, criada em).
    pub async fn abertas(db: &Db) -> Resultado<Vec<(Decimal, Decimal, NaiveDateTime)>> {
        Ok(sqlx::query_as(
            "SELECT probabilidade, valor_estimado, criado_em FROM oportunidade WHERE estagio NOT IN ('ganha','perdida') AND arquivado_em IS NULL",
        )
        .fetch_all(db)
        .await?)
    }

    /// Contagens da semana desde `desde`: abordagens, atividades de contato, conversas, propostas,
    /// vendas e tarefas concluídas; e as tarefas atrasadas.
    pub async fn semana(db: &Db, desde: NaiveDate) -> Resultado<[i64; 7]> {
        Ok(sqlx::query_as::<_, (i64, i64, i64, i64, i64, i64, i64)>(
            "SELECT (SELECT COUNT(*) FROM lead_evento WHERE tipo='contato' AND criado_em >= $1), \
             (SELECT COUNT(*) FROM atividade WHERE tipo IN ('ligacao','whatsapp','email','visita','reuniao') AND data >= $1 AND concluida), \
             (SELECT COUNT(*) FROM atividade WHERE tipo IN ('visita','reuniao') AND data >= $1 AND concluida), \
             (SELECT COUNT(*) FROM proposta WHERE enviada_em >= $1), \
             (SELECT COUNT(*) FROM oportunidade WHERE estagio='ganha' AND fechada_em >= $1), \
             (SELECT COUNT(*) FROM tarefa WHERE estado='concluida' AND concluida_em >= $1), \
             (SELECT COUNT(*) FROM tarefa WHERE estado='pendente' AND data < CURRENT_DATE)",
        )
        .bind(desde)
        .fetch_one(db)
        .await
        .map(|(a, b, c, d, e, f, g)| [a, b, c, d, e, f, g])?)
    }

    /// Vendas por origem comercial (90 dias).
    pub async fn vendas_por_origem(db: &Db) -> Resultado<Vec<ContagemOrigem>> {
        Ok(sqlx::query_as(
            "SELECT COALESCE(origem_comercial,'outro') AS chave, COUNT(*) AS quantidade, SUM(valor_estimado) AS valor FROM oportunidade \
             WHERE estagio='ganha' AND arquivado_em IS NULL AND fechada_em >= CURRENT_DATE - INTERVAL '90 day' GROUP BY chave ORDER BY valor DESC",
        )
        .fetch_all(db)
        .await?)
    }

    /// Oportunidades abertas por origem.
    pub async fn abertas_por_origem(db: &Db) -> Resultado<Vec<ContagemOrigem>> {
        Ok(sqlx::query_as(
            "SELECT COALESCE(origem_comercial,'outro') AS chave, COUNT(*) AS quantidade, SUM(valor_estimado) AS valor FROM oportunidade \
             WHERE estagio NOT IN ('ganha','perdida') AND arquivado_em IS NULL GROUP BY chave ORDER BY valor DESC",
        )
        .fetch_all(db)
        .await?)
    }

    /// Motivos de perda (90 dias).
    pub async fn motivos_de_perda(db: &Db) -> Resultado<Vec<ContagemOrigem>> {
        Ok(sqlx::query_as(
            "SELECT motivo_perda AS chave, COUNT(*) AS quantidade, SUM(valor_estimado) AS valor FROM oportunidade \
             WHERE estagio='perdida' AND arquivado_em IS NULL AND fechada_em >= CURRENT_DATE - INTERVAL '90 day' GROUP BY chave ORDER BY quantidade DESC",
        )
        .fetch_all(db)
        .await?)
    }

    /// Os pilotos ativos, pelo prazo.
    pub async fn pilotos_ativos(db: &Db) -> Resultado<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM campanha WHERE piloto AND status='ativa' AND arquivado_em IS NULL ORDER BY prazo",
        )
        .fetch_all(db)
        .await?)
    }
}
