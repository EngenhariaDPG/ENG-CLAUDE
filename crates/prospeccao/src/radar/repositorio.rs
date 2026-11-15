//! Repositório do radar: todo o SQL de `radar_fonte`, `radar_noticia` e `radar_sugestao`, e as
//! leituras de apoio em tabelas de outros módulos (clientes, projetos, leads, Raio-X, municípios).

#![allow(clippy::type_complexity)]

use super::{Fonte, ItemFeed, Noticia, Sugestao};
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::Db;
use sqlx::types::Json;

/// Uma sugestão a gravar (a chave impede a mesma sugestão duas vezes).
#[derive(Debug, Clone)]
pub(super) struct NovaSugestao {
    pub origem: &'static str,
    pub chave: String,
    pub noticia_id: Option<i64>,
    pub titulo: String,
    pub motivo: String,
    pub primeiro_passo: Option<String>,
    pub servico_id: Option<i64>,
    pub empresa_id: Option<i64>,
    pub lead_id: Option<i64>,
    pub tema: Option<String>,
    pub aderencia: i32,
    pub feita_por: &'static str,
}

/// As sugestões do radar (`radar_sugestao`).
pub(super) struct Sugestoes;

impl Repositorio for Sugestoes {
    type Entidade = Sugestao;
    const TABELA: &'static str = "radar_sugestao";
    const NOME: &'static str = "Sugestão";
    const APELIDO: &'static str = "s";
    const SELECT: &'static str = "SELECT s.id, s.origem, s.titulo, s.motivo, s.primeiro_passo, s.servico_id, sc.nome AS servico_nome, \
     s.empresa_id, COALESCE(NULLIF(e.nome_fantasia,''), e.razao_social) AS empresa_nome, s.lead_id, \
     COALESCE(NULLIF(l.nome_fantasia,''), l.razao_social) AS lead_nome, s.tema, s.aderencia, s.feita_por, s.situacao, \
     s.motivo_descarte, s.oportunidade_id, s.tarefa_id, s.noticia_id, n.titulo AS noticia_titulo, n.url AS noticia_url, \
     n.veiculo AS noticia_veiculo, n.publicada_em AS noticia_data, s.criado_em \
     FROM radar_sugestao s LEFT JOIN servico_catalogo sc ON sc.id=s.servico_id LEFT JOIN empresa e ON e.id=s.empresa_id \
     LEFT JOIN campanha_lead l ON l.id=s.lead_id LEFT JOIN radar_noticia n ON n.id=s.noticia_id";
}

impl Sugestoes {
    /// As sugestões na situação; as novas pela aderência, as decididas pelas mais recentes.
    pub async fn listar(db: &Db, situacao: &str, limite: i64) -> Resultado<Vec<Sugestao>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE s.situacao=$1 ORDER BY CASE WHEN s.situacao='nova' THEN s.aderencia ELSE 0 END DESC, \
             COALESCE(s.decidido_em, s.criado_em) DESC LIMIT $2",
            Self::SELECT
        ))
        .bind(situacao)
        .bind(limite)
        .fetch_all(db)
        .await?)
    }

    /// Grava a sugestão; falso se a chave já existia.
    pub async fn inserir(db: &Db, s: &NovaSugestao) -> Resultado<bool> {
        let n = sqlx::query(
            "INSERT INTO radar_sugestao (origem, chave, noticia_id, titulo, motivo, primeiro_passo, servico_id, empresa_id, lead_id, \
             tema, aderencia, feita_por) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12) ON CONFLICT (chave) DO NOTHING",
        )
        .bind(s.origem)
        .bind(s.chave.chars().take(200).collect::<String>())
        .bind(s.noticia_id)
        .bind(s.titulo.chars().take(300).collect::<String>())
        .bind(&s.motivo)
        .bind(s.primeiro_passo.as_ref().map(|p| p.chars().take(300).collect::<String>()))
        .bind(s.servico_id)
        .bind(s.empresa_id)
        .bind(s.lead_id)
        .bind(&s.tema)
        .bind(s.aderencia.clamp(0, 100))
        .bind(s.feita_por)
        .execute(db)
        .await?
        .rows_affected();
        Ok(n > 0)
    }

    /// Reserva a sugestão nova como aceita (dois cliques não criam duas oportunidades); falso se já decidida.
    pub async fn reservar(db: &Db, id: i64) -> Resultado<bool> {
        let n = sqlx::query("UPDATE radar_sugestao SET situacao='aceita', decidido_em=LOCALTIMESTAMP(3) WHERE id=$1 AND situacao='nova'")
            .bind(id)
            .execute(db)
            .await?
            .rows_affected();
        Ok(n > 0)
    }

    /// Desfaz a reserva (a criação da oportunidade ou tarefa falhou).
    pub async fn devolver(db: &Db, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE radar_sugestao SET situacao='nova', decidido_em=NULL WHERE id=$1")
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    /// Liga a sugestão aceita à oportunidade ou à tarefa criada.
    pub async fn ligar_criados(
        tx: &mut Tx<'_>,
        id: i64,
        oportunidade_id: Option<i64>,
        tarefa_id: Option<i64>,
    ) -> Resultado<()> {
        sqlx::query("UPDATE radar_sugestao SET oportunidade_id=$1, tarefa_id=$2 WHERE id=$3")
            .bind(oportunidade_id)
            .bind(tarefa_id)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Descarta a sugestão nova; falso se já decidida.
    pub async fn descartar(tx: &mut Tx<'_>, id: i64, motivo: Option<&str>) -> Resultado<bool> {
        let n = sqlx::query(
            "UPDATE radar_sugestao SET situacao='descartada', decidido_em=LOCALTIMESTAMP(3), motivo_descarte=$1 WHERE id=$2 AND situacao='nova'",
        )
        .bind(motivo)
        .bind(id)
        .execute(&mut **tx)
        .await?
        .rows_affected();
        Ok(n > 0)
    }

    /// Quantas sugestões de cada tema foram aceitas ou descartadas (tema, situação, quantas).
    pub async fn decididas_por_tema(db: &Db) -> Resultado<Vec<(String, String, i64)>> {
        Ok(sqlx::query_as(
            "SELECT tema, situacao, COUNT(*) FROM radar_sugestao WHERE tema IS NOT NULL AND situacao<>'nova' GROUP BY 1,2",
        )
        .fetch_all(db)
        .await?)
    }
}

/// As notícias guardadas (`radar_noticia`).
pub(super) struct Noticias;

impl Noticias {
    /// Já entrou uma notícia com o mesmo título nos últimos 20 dias?
    pub async fn repetida(db: &Db, titulo: &str) -> Resultado<bool> {
        let r: Option<(i64,)> = sqlx::query_as(
            "SELECT id FROM radar_noticia WHERE lower(titulo)=lower($1) AND coletada_em > LOCALTIMESTAMP - INTERVAL '20 days' LIMIT 1",
        )
        .bind(titulo)
        .fetch_optional(db)
        .await?;
        Ok(r.is_some())
    }

    /// Guarda a notícia; falso se a URL já existia.
    pub async fn inserir(db: &Db, it: &ItemFeed, origem: &str) -> Resultado<bool> {
        let n = sqlx::query(
            "INSERT INTO radar_noticia (url, titulo, resumo, veiculo, origem, publicada_em) VALUES ($1,$2,$3,$4,$5,$6) \
             ON CONFLICT (url) DO NOTHING",
        )
        .bind(it.url.chars().take(1000).collect::<String>())
        .bind(it.titulo.chars().take(500).collect::<String>())
        .bind(Some(it.resumo.clone()).filter(|r| !r.is_empty()))
        .bind(it.veiculo.as_ref().map(|v| v.chars().take(200).collect::<String>()))
        .bind(origem.chars().take(200).collect::<String>())
        .bind(it.publicada)
        .execute(db)
        .await?
        .rows_affected();
        Ok(n > 0)
    }

    /// As notícias ainda não analisadas, das mais novas (até 1500).
    pub async fn nao_analisadas(db: &Db) -> Resultado<Vec<Noticia>> {
        Ok(sqlx::query_as(
            "SELECT id, url, titulo, resumo, veiculo, origem, publicada_em, coletada_em, analisada_em, temas, pontos \
             FROM radar_noticia WHERE analisada_em IS NULL ORDER BY coletada_em DESC LIMIT 1500",
        )
        .fetch_all(db)
        .await?)
    }

    /// Anota a análise das regras (temas e pontos).
    pub async fn marcar_analisada(
        db: &Db,
        id: i64,
        temas: &[String],
        pontos: i32,
    ) -> Resultado<()> {
        sqlx::query("UPDATE radar_noticia SET analisada_em=LOCALTIMESTAMP(3), temas=$1, pontos=$2 WHERE id=$3")
            .bind(Json(temas))
            .bind(pontos)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    /// As últimas notícias coletadas.
    pub async fn recentes(db: &Db, limite: i64) -> Resultado<Vec<Noticia>> {
        Ok(sqlx::query_as(
            "SELECT id, url, titulo, resumo, veiculo, origem, publicada_em, coletada_em, analisada_em, temas, pontos \
             FROM radar_noticia ORDER BY coletada_em DESC, pontos DESC LIMIT $1",
        )
        .bind(limite)
        .fetch_all(db)
        .await?)
    }

    /// Quantas notícias estão guardadas e quantas entraram nos últimos 7 dias.
    pub async fn totais(db: &Db) -> Resultado<(i64, i64)> {
        Ok(sqlx::query_as(
            "SELECT (SELECT COUNT(*) FROM radar_noticia), (SELECT COUNT(*) FROM radar_noticia WHERE coletada_em > LOCALTIMESTAMP - INTERVAL '7 days')",
        )
        .fetch_one(db)
        .await?)
    }
}

/// As fontes de notícias cadastradas (`radar_fonte`).
pub(super) struct FontesDoRadar;

impl Repositorio for FontesDoRadar {
    type Entidade = Fonte;
    const TABELA: &'static str = "radar_fonte";
    const NOME: &'static str = "Fonte";
    const APELIDO: &'static str = "f";
    const SELECT: &'static str =
        "SELECT f.id, f.nome, f.tipo, f.endereco, f.ativo FROM radar_fonte f";
}

impl FontesDoRadar {
    /// As fontes não arquivadas, pelo nome.
    pub async fn listar(db: &Db) -> Resultado<Vec<Fonte>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE f.arquivado_em IS NULL ORDER BY f.nome",
            Self::SELECT
        ))
        .fetch_all(db)
        .await?)
    }

    /// Troca os dados da fonte.
    pub async fn atualizar(
        tx: &mut Tx<'_>,
        id: i64,
        nome: &str,
        tipo: &str,
        endereco: &str,
        ativo: bool,
    ) -> Resultado<()> {
        sqlx::query("UPDATE radar_fonte SET nome=$1, tipo=$2, endereco=$3, ativo=$4 WHERE id=$5 AND arquivado_em IS NULL")
            .bind(nome)
            .bind(tipo)
            .bind(endereco)
            .bind(ativo)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Cadastra a fonte; devolve o id.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        nome: &str,
        tipo: &str,
        endereco: &str,
        ativo: bool,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar("INSERT INTO radar_fonte (nome, tipo, endereco, ativo) VALUES ($1,$2,$3,$4) RETURNING id")
            .bind(nome)
            .bind(tipo)
            .bind(endereco)
            .bind(ativo)
            .fetch_one(&mut **tx)
            .await?)
    }
}

/// Empresa ou lead que a análise procura nas notícias: (empresa_id, lead_id, razão social,
/// nome fantasia, cidade, Raio-X).
pub(super) type LinhaAlvo = (
    Option<i64>,
    Option<i64>,
    String,
    Option<String>,
    Option<String>,
    Option<Json<crate::raio_x::RaioX>>,
);

/// Leituras de outros módulos que o radar usa (só leitura).
pub(super) struct ApoioRadar;

impl ApoioRadar {
    /// Os oito principais clientes (mais oportunidades no último ano): nome e cidade.
    pub async fn principais_clientes(db: &Db) -> Resultado<Vec<(String, Option<String>)>> {
        Ok(sqlx::query_as(
            "SELECT COALESCE(NULLIF(e.nome_fantasia,''), e.razao_social), NULLIF(e.cidade,'') FROM empresa e \
             WHERE e.arquivado_em IS NULL AND (e.cliente OR EXISTS (SELECT 1 FROM oportunidade o WHERE o.empresa_id=e.id)) \
             ORDER BY (SELECT COUNT(*) FROM oportunidade o WHERE o.empresa_id=e.id AND o.criado_em > LOCALTIMESTAMP - INTERVAL '1 year') DESC, e.id \
             LIMIT 8",
        )
        .fetch_all(db)
        .await?)
    }

    /// As empresas e os leads em aberto, com o Raio-X de cada um (até 5000).
    pub async fn alvos(db: &Db) -> Resultado<Vec<LinhaAlvo>> {
        Ok(sqlx::query_as(
            "SELECT e.id, NULL::bigint, e.razao_social, NULLIF(e.nome_fantasia,''), e.cidade, r.dados \
             FROM empresa e LEFT JOIN raio_x r ON r.empresa_id=e.id WHERE e.arquivado_em IS NULL \
             UNION ALL \
             SELECT NULL::bigint, l.id, l.razao_social, NULLIF(l.nome_fantasia,''), l.cidade, r.dados \
             FROM campanha_lead l LEFT JOIN raio_x r ON r.lead_id=l.id \
             WHERE l.etapa NOT IN ('descartado','convertido') LIMIT 5000",
        )
        .fetch_all(db)
        .await?)
    }

    /// Os nomes dos municípios cadastrados.
    pub async fn municipios(db: &Db) -> Resultado<Vec<String>> {
        Ok(sqlx::query_scalar("SELECT nome FROM municipio")
            .fetch_all(db)
            .await?)
    }

    /// Cliente que comprou um serviço (oportunidade ganha) cujo relacionado ainda não comprou nem foi oferecido:
    /// (empresa, nome, serviço comprado, nome, relacionado, nome).
    pub async fn servicos_relacionados(
        db: &Db,
    ) -> Resultado<Vec<(i64, String, i64, String, i64, String)>> {
        Ok(sqlx::query_as(
            "SELECT DISTINCT e.id, COALESCE(NULLIF(e.nome_fantasia,''), e.razao_social), sx.id, sx.nome, sy.id, sy.nome \
             FROM oportunidade g JOIN empresa e ON e.id=g.empresa_id \
             JOIN servico_relacionado r ON r.servico_id=g.servico_id \
             JOIN servico_catalogo sx ON sx.id=g.servico_id JOIN servico_catalogo sy ON sy.id=r.relacionado_id \
             WHERE g.estagio='ganha' AND g.arquivado_em IS NULL AND e.arquivado_em IS NULL AND sy.arquivado_em IS NULL \
               AND g.criado_em > LOCALTIMESTAMP - INTERVAL '2 years' \
               AND NOT EXISTS (SELECT 1 FROM oportunidade g2 WHERE g2.empresa_id=e.id AND g2.servico_id=sy.id \
                               AND g2.estagio='ganha') \
               AND NOT EXISTS (SELECT 1 FROM oportunidade o WHERE o.empresa_id=e.id AND o.servico_id=sy.id \
                               AND o.criado_em > LOCALTIMESTAMP - INTERVAL '1 year') \
             LIMIT 50",
        )
        .fetch_all(db)
        .await?)
    }

    /// Leads com aderência de 75 ou mais ainda sem contato: (lead, nome, aderência, resumo do Raio-X).
    pub async fn leads_quentes(db: &Db) -> Resultado<Vec<(i64, String, i32, Option<String>)>> {
        Ok(sqlx::query_as(
            "SELECT l.id, COALESCE(NULLIF(l.nome_fantasia,''), l.razao_social), \
                    COALESCE(l.aderencia_ia, (r.dados->>'aderencia')::int, l.nota, 0), r.dados->>'resumo' \
             FROM campanha_lead l LEFT JOIN raio_x r ON r.lead_id=l.id \
             WHERE l.etapa IN ('pesquisado','mensagens','aprovado') AND l.contatado_em IS NULL \
               AND COALESCE(l.aderencia_ia, (r.dados->>'aderencia')::int, l.nota, 0) >= 75 \
             ORDER BY 3 DESC LIMIT 20",
        )
        .fetch_all(db)
        .await?)
    }

    /// Clientes com a última venda (oportunidade ganha) há mais de um ano e nada em aberto: (empresa, nome, última venda).
    pub async fn clientes_parados(db: &Db) -> Resultado<Vec<(i64, String, chrono::NaiveDate)>> {
        Ok(sqlx::query_as(
            "SELECT e.id, COALESCE(NULLIF(e.nome_fantasia,''), e.razao_social), MAX(g.criado_em)::date \
             FROM empresa e JOIN oportunidade g ON g.empresa_id=e.id AND g.estagio='ganha' AND g.arquivado_em IS NULL \
             WHERE e.cliente AND e.arquivado_em IS NULL \
               AND NOT EXISTS (SELECT 1 FROM oportunidade o WHERE o.empresa_id=e.id AND o.estagio NOT IN ('ganha','perdida') AND o.arquivado_em IS NULL) \
             GROUP BY e.id HAVING MAX(g.criado_em) < LOCALTIMESTAMP - INTERVAL '1 year' LIMIT 20",
        )
        .fetch_all(db)
        .await?)
    }
}
