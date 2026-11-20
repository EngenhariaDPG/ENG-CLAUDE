//! Repositório do catálogo do Eng ERP no CRM (2.44, fase 5 do acabamento): todo o SQL da cópia do
//! catálogo do ERP (`servico_catalogo` com `id_erp`), da conferência dos pares e da junção.

use super::modelo::Servico;
use super::repositorio::Servicos;
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_protocolo::integracao_v2::ServicoErpV2;
use eng_sistema::db::Db;
use sqlx::types::Json;

/// Todo o SQL da cópia do catálogo do ERP.
pub struct ServicosDoErp;

/// Os textos de uma lista JSON (o checklist e os documentos vêm como lista de textos).
pub fn textos(v: &serde_json::Value) -> Vec<String> {
    v.as_array()
        .map(|l| {
            l.iter()
                .filter_map(|x| x.as_str().map(str::trim).filter(|t| !t.is_empty()).map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

impl ServicosDoErp {
    /// Há alguma cópia do ERP (ativa ou não)? É o sinal de que o ERP já mandou o catálogo.
    pub async fn tem_copia(db: &Db) -> Resultado<bool> {
        Ok(sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM servico_catalogo WHERE id_erp IS NOT NULL)")
            .fetch_one(db)
            .await?)
    }

    /// A cópia do serviço `id_erp` (trava a linha).
    pub async fn por_id_erp(tx: &mut Tx<'_>, id_erp: i64) -> Resultado<Option<Servico>> {
        Ok(sqlx::query_as(&format!("{} WHERE s.id_erp=$1 FOR UPDATE", Servicos::SELECT))
            .bind(id_erp)
            .fetch_optional(&mut **tx)
            .await?)
    }

    /// O serviço do CRM `id`, se ainda não está ligado a nenhum do ERP (trava a linha).
    pub async fn do_crm_sem_ligacao(tx: &mut Tx<'_>, id: i64) -> Resultado<Option<Servico>> {
        Ok(sqlx::query_as(&format!("{} WHERE s.id=$1 AND s.id_erp IS NULL FOR UPDATE", Servicos::SELECT))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?)
    }

    /// Grava os campos do ERP na linha `id` (cópia nova ou serviço do CRM que o ERP já conhece) e a
    /// tira do arquivo.
    pub async fn gravar(tx: &mut Tx<'_>, id: i64, s: &ServicoErpV2) -> Resultado<()> {
        sqlx::query(
            "UPDATE servico_catalogo SET id_erp=$2, codigo_erp=$3, nome=$4, unidade=$5, preco_base=$6, exige_art=$7, \
             recorrente=$8, validade_meses=$9, descricao_padrao=$10, checklist_padrao=$11, docs_obrigatorios=$12, \
             arquivado_em=NULL WHERE id=$1",
        )
        .bind(id)
        .bind(s.id_erp)
        .bind(&s.codigo)
        .bind(&s.nome)
        .bind(&s.unidade)
        .bind(s.preco_base)
        .bind(s.exige_art)
        .bind(s.recorrente)
        .bind(s.validade_meses)
        .bind(&s.descricao)
        .bind(Json(textos(&s.checklist)))
        .bind(Json(textos(&s.documentos)))
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Cria a cópia do serviço do ERP; devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, s: &ServicoErpV2) -> Resultado<i64> {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO servico_catalogo (nome, checklist_padrao, docs_obrigatorios, id_erp) VALUES ($1, '[]', '[]', $2) RETURNING id",
        )
        .bind(&s.nome)
        .bind(s.id_erp)
        .fetch_one(&mut **tx)
        .await?;
        Self::gravar(tx, id, s).await?;
        Ok(id)
    }

    /// A ligação de cada cópia com o serviço do ERP: (id no ERP, id no CRM).
    pub async fn ligacoes(tx: &mut Tx<'_>) -> Resultado<Vec<(i64, i64)>> {
        Ok(sqlx::query_as("SELECT id_erp, id FROM servico_catalogo WHERE id_erp IS NOT NULL ORDER BY id_erp")
            .fetch_all(&mut **tx)
            .await?)
    }

    /// As cópias ativas que não vieram na lista `vieram` (o ERP arquivou): arquiva; devolve os ids.
    pub async fn arquivar_as_que_sumiram(tx: &mut Tx<'_>, vieram: &[i64]) -> Resultado<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "UPDATE servico_catalogo SET arquivado_em=LOCALTIMESTAMP(3) WHERE id_erp IS NOT NULL AND arquivado_em IS NULL \
             AND NOT (id_erp = ANY($1)) RETURNING id",
        )
        .bind(vieram)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Os pares da conferência (F5-R01): cada serviço ativo do CRM sem ligação com a cópia ativa do ERP
    /// de mesmo nome (normalizado). Devolve (id do CRM, id da cópia do ERP).
    pub async fn pares(db: &Db) -> Resultado<Vec<(i64, i64)>> {
        Ok(sqlx::query_as(
            "SELECT c.id, e.id FROM servico_catalogo c JOIN servico_catalogo e ON eng_norm(e.nome)=eng_norm(c.nome) \
             WHERE c.id_erp IS NULL AND c.arquivado_em IS NULL AND c.substituido_por IS NULL \
             AND e.id_erp IS NOT NULL AND e.arquivado_em IS NULL ORDER BY c.nome",
        )
        .fetch_all(db)
        .await?)
    }

    /// Junta o serviço do CRM `crm` à cópia do ERP `erp` (F5-R01): arquiva o do CRM com a ligação, e a
    /// cópia herda os temas do Raio-X e os motivos de compra dele (as obrigações seguem indicando).
    pub async fn juntar(tx: &mut Tx<'_>, crm: i64, erp: i64) -> Resultado<()> {
        sqlx::query(
            "UPDATE servico_catalogo SET substituido_por=$2, arquivado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(crm)
        .bind(erp)
        .execute(&mut **tx)
        .await?;
        sqlx::query(
            "UPDATE servico_catalogo e SET temas=ARRAY(SELECT DISTINCT unnest(e.temas || c.temas)) \
             FROM servico_catalogo c WHERE e.id=$2 AND c.id=$1",
        )
        .bind(crm)
        .bind(erp)
        .execute(&mut **tx)
        .await?;
        sqlx::query(
            "INSERT INTO servico_motivo (servico_id, motivo_id) SELECT $2, motivo_id FROM servico_motivo WHERE servico_id=$1 \
             ON CONFLICT DO NOTHING",
        )
        .bind(crm)
        .bind(erp)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}
