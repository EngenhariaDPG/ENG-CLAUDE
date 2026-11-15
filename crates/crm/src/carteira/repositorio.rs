//! Repositório da carteira: todo o SQL de `carteira_item` (e as leituras da venda aceita, do
//! catálogo e das oportunidades que a carteira precisa).

use super::modelo::{
    Depoimento, FiltroCarteira, ItemCarteira, OfertaRelacionada, ResumoCarteira, SituacaoItem,
};
use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::{self, Db};
use rust_decimal::Decimal;
use sqlx::{Postgres, QueryBuilder};

/// Todo o SQL da carteira.
pub struct Carteira;

impl Repositorio for Carteira {
    type Entidade = ItemCarteira;
    const TABELA: &'static str = "carteira_item";
    const NOME: &'static str = "Item da carteira";
    const APELIDO: &'static str = "c";
    const SELECT: &'static str = "SELECT c.id, c.empresa_id, COALESCE(NULLIF(e.nome_fantasia,''), e.razao_social) AS empresa_nome, \
        c.oportunidade_id, o.codigo AS oportunidade_codigo, c.proposta_id, c.servico_id, s.nome AS servico_nome, c.descricao, \
        c.valor, c.recorrente, c.valor_mensal, c.validade_meses, c.entregue_em, c.vence_em, c.situacao, c.renovacao_id, \
        r.codigo AS renovacao_codigo, r.estagio AS renovacao_estagio, c.motivo, c.avaliacao, c.avaliacao_obs, c.avaliada_em, \
        c.depoimento_autorizado, c.indicacao_pedida_em, c.criado_em, c.arquivado_em FROM carteira_item c JOIN empresa e ON e.id=c.empresa_id \
        JOIN oportunidade o ON o.id=c.oportunidade_id LEFT JOIN servico_catalogo s ON s.id=c.servico_id \
        LEFT JOIN oportunidade r ON r.id=c.renovacao_id";
}

/// Um item novo, tirado da venda: (proposta, item da proposta, serviço, descrição, valor,
/// recorrente, validade em meses).
pub type ItemDaVenda = (
    Option<i64>,
    Option<i64>,
    Option<i64>,
    String,
    Decimal,
    bool,
    Option<i32>,
);

/// Condição "vencendo": entregue, com vencimento entre hoje e hoje + `dias`.
const VENCENDO: &str =
    "c.situacao='entregue' AND c.vence_em >= CURRENT_DATE AND c.vence_em <= CURRENT_DATE + ";

impl Carteira {
    /// Os itens da venda: os da última proposta aceita da oportunidade (com opções, os comuns e os da
    /// opção escolhida) ou, sem proposta, a própria
    /// oportunidade (serviço, título e valor), com a validade e a recorrência do catálogo.
    pub async fn itens_da_venda(
        tx: &mut Tx<'_>,
        oportunidade_id: i64,
    ) -> Resultado<Vec<ItemDaVenda>> {
        let itens: Vec<ItemDaVenda> = sqlx::query_as(
            "SELECT p.id, i.id, i.servico_id, LEFT(i.descricao, 300), i.subtotal, COALESCE(s.recorrente, FALSE), s.validade_meses \
             FROM proposta_item i JOIN proposta p ON p.id=i.proposta_id LEFT JOIN servico_catalogo s ON s.id=i.servico_id \
             WHERE i.arquivado_em IS NULL AND (i.opcao IS NULL OR i.opcao = p.aceite_opcao) AND p.id = (SELECT x.id FROM proposta x WHERE x.oportunidade_id=$1 AND x.status='aceita' \
             ORDER BY x.revisao DESC, x.id DESC LIMIT 1) ORDER BY i.ordem, i.id",
        )
        .bind(oportunidade_id)
        .fetch_all(&mut **tx)
        .await?;
        if !itens.is_empty() {
            return Ok(itens);
        }
        Ok(sqlx::query_as(
            "SELECT NULL::bigint, NULL::bigint, o.servico_id, LEFT(o.titulo, 300), o.valor_estimado, COALESCE(s.recorrente, FALSE), \
             s.validade_meses FROM oportunidade o LEFT JOIN servico_catalogo s ON s.id=o.servico_id WHERE o.id=$1",
        )
        .bind(oportunidade_id)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Grava o item (uma vez por item da venda: ganhar de novo a mesma venda não repete).
    pub async fn inserir(
        tx: &mut Tx<'_>,
        empresa_id: i64,
        oportunidade_id: i64,
        i: &ItemDaVenda,
    ) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "INSERT INTO carteira_item (empresa_id, oportunidade_id, proposta_id, proposta_item_id, servico_id, descricao, valor, \
             recorrente, validade_meses) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) ON CONFLICT DO NOTHING RETURNING id",
        )
        .bind(empresa_id)
        .bind(oportunidade_id)
        .bind(i.0)
        .bind(i.1)
        .bind(i.2)
        .bind(&i.3)
        .bind(i.4)
        .bind(i.5)
        .bind(i.6)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// Os itens em renovação por esta oportunidade (que acabou de ser ganha).
    pub async fn renovados_por(tx: &mut Tx<'_>, oportunidade_id: i64) -> Resultado<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM carteira_item WHERE renovacao_id=$1 AND situacao='renovacao' AND arquivado_em IS NULL",
        )
        .bind(oportunidade_id)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Grava a situação (e o motivo, quando é "não renova").
    pub async fn gravar_situacao(
        tx: &mut Tx<'_>,
        id: i64,
        s: SituacaoItem,
        motivo: Option<&str>,
    ) -> Resultado<()> {
        sqlx::query("UPDATE carteira_item SET situacao=$1, motivo=$2 WHERE id=$3")
            .bind(s.as_str())
            .bind(motivo)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava a entrega e o vencimento.
    pub async fn gravar_entrega(
        tx: &mut Tx<'_>,
        id: i64,
        entregue_em: Option<NaiveDate>,
        vence_em: Option<NaiveDate>,
    ) -> Resultado<()> {
        sqlx::query("UPDATE carteira_item SET entregue_em=$1, vence_em=$2 WHERE id=$3")
            .bind(entregue_em)
            .bind(vence_em)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava o que a tela edita (descrição, recorrência, valor mensal, validade).
    pub async fn gravar_dados(
        tx: &mut Tx<'_>,
        id: i64,
        descricao: &str,
        recorrente: bool,
        valor_mensal: Option<Decimal>,
        validade_meses: Option<i32>,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE carteira_item SET descricao=$1, recorrente=$2, valor_mensal=$3, validade_meses=$4 WHERE id=$5",
        )
        .bind(descricao)
        .bind(recorrente)
        .bind(valor_mensal)
        .bind(validade_meses)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Liga o item à oportunidade de renovação.
    pub async fn ligar_renovacao(tx: &mut Tx<'_>, id: i64, oportunidade_id: i64) -> Resultado<()> {
        sqlx::query("UPDATE carteira_item SET renovacao_id=$1, situacao='renovacao', motivo=NULL WHERE id=$2")
            .bind(oportunidade_id)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava a avaliação do cliente.
    pub async fn gravar_avaliacao(
        tx: &mut Tx<'_>,
        id: i64,
        nota: i16,
        obs: Option<&str>,
        autorizou: bool,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE carteira_item SET avaliacao=$1, avaliacao_obs=$2, avaliada_em=LOCALTIMESTAMP(3), depoimento_autorizado=$4 WHERE id=$3",
        )
        .bind(nota)
        .bind(obs)
        .bind(id)
        .bind(autorizou)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Anota que o pedido de indicação foi feito agora (a primeira vez fica).
    pub async fn anotar_indicacao(tx: &mut Tx<'_>, id: i64) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE carteira_item SET indicacao_pedida_em=LOCALTIMESTAMP(3) WHERE id=$1 AND indicacao_pedida_em IS NULL",
        )
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// Os itens com filtro (até 2.000), os que vencem antes primeiro.
    pub async fn listar(db: &Db, f: &FiltroCarteira) -> Resultado<Vec<ItemCarteira>> {
        let mut q = QueryBuilder::new(Self::SELECT);
        filtrar(&mut q, f);
        q.push(" ORDER BY c.vence_em NULLS LAST, c.entregue_em NULLS FIRST, c.id DESC LIMIT 2000");
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// Os ids que casam com o filtro (para o lote).
    pub async fn ids(db: &Db, f: &FiltroCarteira) -> Resultado<Vec<i64>> {
        let mut q = QueryBuilder::new(
            "SELECT c.id FROM carteira_item c JOIN empresa e ON e.id=c.empresa_id LEFT JOIN oportunidade r ON r.id=c.renovacao_id",
        );
        filtrar(&mut q, f);
        q.push(" ORDER BY c.id LIMIT 5001");
        Ok(q.build_query_scalar().fetch_all(db).await?)
    }

    /// Quantos itens em cada visão.
    pub async fn contagem(db: &Db, dias: i64) -> Resultado<Vec<(String, i64)>> {
        let mut v = Vec::new();
        for visao in VISOES {
            let mut q = QueryBuilder::new(
                "SELECT COUNT(*) FROM carteira_item c JOIN empresa e ON e.id=c.empresa_id LEFT JOIN oportunidade r ON r.id=c.renovacao_id",
            );
            filtrar(
                &mut q,
                &FiltroCarteira {
                    visao: Some(visao.to_string()),
                    dias: Some(dias),
                    ..Default::default()
                },
            );
            let n: i64 = q.build_query_scalar().fetch_one(db).await?;
            v.push((visao.to_string(), n));
        }
        Ok(v)
    }

    /// Os números da carteira.
    pub async fn resumo(db: &Db) -> Resultado<ResumoCarteira> {
        Ok(sqlx::query_as(&format!(
            "SELECT COUNT(DISTINCT c.empresa_id) AS clientes, \
             COUNT(*) FILTER (WHERE c.situacao='a_entregar') AS a_entregar, \
             COUNT(*) FILTER (WHERE {VENCENDO} 90) AS vencendo, \
             COALESCE(SUM(c.valor) FILTER (WHERE {VENCENDO} 90), 0) AS valor_vencendo, \
             COUNT(*) FILTER (WHERE c.situacao='entregue' AND c.vence_em < CURRENT_DATE) AS vencidos, \
             COALESCE(SUM(c.valor) FILTER (WHERE c.situacao='entregue' AND c.vence_em < CURRENT_DATE), 0) AS valor_vencidos, \
             COUNT(*) FILTER (WHERE c.situacao='renovacao') AS em_renovacao, \
             COALESCE(SUM(c.valor_mensal) FILTER (WHERE c.recorrente AND c.situacao IN ('entregue','renovacao','a_entregar')), 0) AS recorrente_mensal, \
             COALESCE(SUM(c.valor) FILTER (WHERE c.situacao IN ('entregue','renovacao') AND c.vence_em <= CURRENT_DATE + 365), 0) AS renovavel_12m, \
             COUNT(*) FILTER (WHERE c.vence_em BETWEEN CURRENT_DATE - 365 AND CURRENT_DATE - 1) AS venceram_12m, \
             COUNT(*) FILTER (WHERE c.vence_em BETWEEN CURRENT_DATE - 365 AND CURRENT_DATE - 1 AND c.situacao='renovado') AS renovados_12m, \
             COUNT(*) FILTER (WHERE c.situacao <> 'a_entregar' AND c.avaliada_em IS NULL AND c.indicacao_pedida_em IS NULL) AS pos_entrega, \
             CAST(AVG(c.avaliacao) AS DOUBLE PRECISION) AS nota_media, \
             COUNT(c.avaliacao) AS avaliacoes, COUNT(*) FILTER (WHERE c.avaliacao >= 9) AS promotores, \
             COUNT(*) FILTER (WHERE c.avaliacao <= 6) AS detratores, \
             CAST(ROUND(100.0 * (COUNT(*) FILTER (WHERE c.avaliacao >= 9) - COUNT(*) FILTER (WHERE c.avaliacao <= 6)) \
                 / NULLIF(COUNT(c.avaliacao), 0)) AS INTEGER) AS nps \
             FROM carteira_item c WHERE c.arquivado_em IS NULL"
        ))
        .fetch_one(db)
        .await?)
    }

    /// Os depoimentos autorizados, mais recentes primeiro (até 50).
    pub async fn depoimentos(db: &Db) -> Resultado<Vec<Depoimento>> {
        Ok(sqlx::query_as(
            "SELECT c.id AS item_id, COALESCE(NULLIF(e.nome_fantasia,''), e.razao_social) AS empresa_nome, c.descricao, \
             c.avaliacao AS nota, c.avaliacao_obs AS texto, c.avaliada_em AS em FROM carteira_item c JOIN empresa e ON e.id=c.empresa_id \
             WHERE c.arquivado_em IS NULL AND c.depoimento_autorizado AND c.avaliacao IS NOT NULL AND c.avaliacao_obs IS NOT NULL \
             AND c.avaliada_em IS NOT NULL ORDER BY c.avaliada_em DESC LIMIT 50",
        )
        .fetch_all(db)
        .await?)
    }

    /// Serviços relacionados ao que cada cliente comprou e que ele ainda não tem (nem na carteira
    /// nem numa oportunidade aberta), até 300.
    pub async fn ofertas(db: &Db, empresa_id: Option<i64>) -> Resultado<Vec<OfertaRelacionada>> {
        Ok(sqlx::query_as(
            "SELECT DISTINCT ON (c.empresa_id, r.relacionado_id) c.empresa_id, \
             COALESCE(NULLIF(e.nome_fantasia,''), e.razao_social) AS empresa_nome, r.relacionado_id AS servico_id, \
             s2.nome AS servico_nome, s1.nome AS porque, s2.preco_base \
             FROM carteira_item c JOIN servico_relacionado r ON r.servico_id=c.servico_id \
             JOIN servico_catalogo s1 ON s1.id=c.servico_id JOIN servico_catalogo s2 ON s2.id=r.relacionado_id \
             JOIN empresa e ON e.id=c.empresa_id \
             WHERE c.arquivado_em IS NULL AND c.situacao <> 'a_entregar' AND s2.arquivado_em IS NULL AND e.arquivado_em IS NULL \
             AND ($1::bigint IS NULL OR c.empresa_id=$1) \
             AND NOT EXISTS (SELECT 1 FROM carteira_item x WHERE x.empresa_id=c.empresa_id AND x.servico_id=r.relacionado_id AND x.arquivado_em IS NULL) \
             AND NOT EXISTS (SELECT 1 FROM oportunidade o WHERE o.empresa_id=c.empresa_id AND o.servico_id=r.relacionado_id \
                 AND o.arquivado_em IS NULL AND o.estagio NOT IN ('ganha','perdida')) \
             ORDER BY c.empresa_id, r.relacionado_id, c.entregue_em DESC NULLS LAST LIMIT 300",
        )
        .bind(empresa_id)
        .fetch_all(db)
        .await?)
    }
}

/// As visões da tela (as abas), na ordem.
pub const VISOES: [&str; 7] = [
    "a_entregar",
    "vencendo",
    "vencidos",
    "renovacao",
    "pos_entrega",
    "renovados",
    "nao_renova",
];

/// O WHERE da carteira.
fn filtrar(q: &mut QueryBuilder<'_, Postgres>, f: &FiltroCarteira) {
    q.push(" WHERE 1=1");
    if !f.incluir_arquivados {
        q.push(" AND c.arquivado_em IS NULL");
    }
    let dias = f.dias.unwrap_or(90).clamp(1, 3650);
    match f.visao.as_deref() {
        Some("a_entregar") => {
            q.push(" AND c.situacao='a_entregar'");
        }
        Some("vencendo") => {
            q.push(format!(" AND {VENCENDO}")).push_bind(dias as i32);
        }
        Some("vencidos") => {
            q.push(" AND c.situacao='entregue' AND c.vence_em < CURRENT_DATE");
        }
        Some("renovacao") => {
            q.push(" AND c.situacao='renovacao'");
        }
        Some("pos_entrega") => {
            q.push(" AND c.situacao <> 'a_entregar' AND c.avaliada_em IS NULL AND c.indicacao_pedida_em IS NULL");
        }
        Some("renovados") => {
            q.push(" AND c.situacao='renovado'");
        }
        Some("nao_renova") => {
            q.push(" AND c.situacao='nao_renova'");
        }
        _ => {}
    }
    if let Some(ids) = f.ids.as_ref().filter(|v| !v.is_empty()) {
        q.push(" AND c.id = ANY(").push_bind(ids.clone()).push(")");
    }
    if let Some(e) = f.empresa_id {
        q.push(" AND c.empresa_id=").push_bind(e);
    }
    if let Some(s) = f.servico_id {
        q.push(" AND c.servico_id=").push_bind(s);
    }
    if let Some(t) = db::opcional(&f.texto) {
        let like = db::padrao_like(&t);
        q.push(" AND (eng_norm(e.razao_social) LIKE ")
            .push_bind(like.clone())
            .push(" OR eng_norm(e.nome_fantasia) LIKE ")
            .push_bind(like.clone())
            .push(" OR eng_norm(c.descricao) LIKE ")
            .push_bind(like)
            .push(")");
    }
}
