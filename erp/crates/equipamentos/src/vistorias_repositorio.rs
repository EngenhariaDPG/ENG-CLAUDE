//! Repositório da aba Vistorias (fase 31): o SQL da lista das vistorias do período, com o equipamento, o tipo, o
//! cliente (a locadora), a obra, a contagem dos itens e as pendências de cada vistoria. Só leitura.

use crate::vistorias::{FiltroVistorias, VistoriaNaLista};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;

/// As leituras da aba Vistorias.
pub struct Vistorias;

impl Vistorias {
    /// [F31-R01] As vistorias do período e dos filtros, sem as arquivadas, da mais nova para a mais antiga.
    ///
    /// As pendências seguem a regra da ficha da inspeção (`inspecoes::passou`): a que abriu e foi corrigida na
    /// mesma vistoria (a correção desfez a não conformidade) não conta em nenhuma das duas.
    pub async fn listar(db: &Db, f: &FiltroVistorias) -> Resultado<Vec<VistoriaNaLista>> {
        Ok(sqlx::query_as(
            "SELECT i.id, i.codigo, i.data, i.equipamento_id, e.identificacao AS equipamento, t.nome AS tipo, \
               e.parceiro_id, p.nome AS cliente, s.obra_id, o.nome AS obra, i.rt_nome, \
               (SELECT count(*) FROM jsonb_array_elements(i.itens) x WHERE x->>'resposta' = 'conforme') AS conformes, \
               (SELECT count(*) FROM jsonb_array_elements(i.itens) x WHERE x->>'resposta' = 'nao_conforme') \
                 AS nao_conformes, \
               (SELECT count(*) FROM jsonb_array_elements(i.itens) x WHERE x->>'resposta' = 'nao_se_aplica') \
                 AS nao_se_aplica, \
               (SELECT count(*) FROM equipamento.pendencia pd WHERE pd.equipamento_id = i.equipamento_id \
                 AND pd.historico @> jsonb_build_array(jsonb_build_object('inspecao_id', i.id, 'passo', 'aberta')) \
                 AND NOT pd.historico @> jsonb_build_array(jsonb_build_object('inspecao_id', i.id, 'passo', 'corrigida')) \
               ) AS pendencias_abertas, \
               (SELECT count(*) FROM equipamento.pendencia pd WHERE pd.equipamento_id = i.equipamento_id \
                 AND pd.historico @> jsonb_build_array(jsonb_build_object('inspecao_id', i.id, 'passo', 'corrigida')) \
                 AND NOT pd.historico @> jsonb_build_array(jsonb_build_object('inspecao_id', i.id, 'passo', 'aberta')) \
               ) AS pendencias_corrigidas \
             FROM equipamento.inspecao i \
             JOIN equipamento.estadia s ON s.id = i.estadia_id \
             JOIN equipamento.obra o ON o.id = s.obra_id \
             JOIN equipamento.equipamento e ON e.id = i.equipamento_id \
             JOIN equipamento.tipo t ON t.id = e.tipo_id \
             JOIN cadastro.parceiro p ON p.id = e.parceiro_id \
             WHERE i.arquivado_em IS NULL AND i.data BETWEEN $1 AND $2 \
               AND ($3::bigint IS NULL OR e.parceiro_id = $3) \
               AND ($4::bigint IS NULL OR s.obra_id = $4) \
               AND ($5::bigint IS NULL OR i.equipamento_id = $5) \
             ORDER BY i.data DESC, i.id DESC",
        )
        .bind(f.de)
        .bind(f.ate)
        .bind(f.parceiro_id)
        .bind(f.obra_id)
        .bind(f.equipamento_id)
        .fetch_all(db)
        .await?)
    }
}
