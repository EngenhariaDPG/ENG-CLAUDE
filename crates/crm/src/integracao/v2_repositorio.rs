//! Repositório da v2 da integração no CRM (2.44, fase 5): todo o SQL dos contratos ativos que o Eng ERP
//! manda (`crm.contrato_erp`) e da leitura do último orçamento do ERP de uma oportunidade
//! (`crm.erp_aviso`, tipo `proposta`).

use eng_plataforma::erro::Resultado;
use eng_plataforma::Tx;
use eng_protocolo::integracao_v2::ContratoAtivoV2;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::FromRow;
use ts_rs::TS;

/// Um contrato ativo do ERP, como a carteira mostra (só para ler).
#[derive(Debug, Clone, Serialize, FromRow, TS, PartialEq)]
pub struct ContratoDoErp {
    /// Id no ERP (o atalho "Abrir no Eng ERP" usa).
    pub id_erp: i64,
    /// Número do contrato.
    pub numero: String,
    /// Empresa no CRM (vazio: o CNPJ não está cadastrado aqui).
    pub empresa_id: Option<i64>,
    /// Nome da empresa.
    pub empresa_nome: Option<String>,
    /// O objeto do contrato.
    pub descricao: Option<String>,
    /// Início.
    pub inicio: Option<chrono::NaiveDate>,
    /// Fim (renovação).
    pub fim: Option<chrono::NaiveDate>,
    /// Valor mensal.
    #[ts(type = "string | null")]
    pub valor_mensal: Option<Decimal>,
    /// Valor total.
    #[ts(type = "string | null")]
    pub valor_total: Option<Decimal>,
}

/// O último orçamento do ERP de uma oportunidade (aviso `proposta`).
#[derive(Debug, Clone, Serialize, FromRow, TS, PartialEq)]
pub struct OrcamentoDoErp {
    /// Número do orçamento no ERP.
    pub numero: String,
    /// enviada, aceita ou recusada.
    pub status: String,
    /// Valor.
    #[ts(type = "string | null")]
    pub valor: Option<Decimal>,
    /// Quando o aviso chegou.
    pub recebido_em: chrono::NaiveDateTime,
}

/// Todo o SQL da v2.
pub struct IntegracaoV2;

const SELECT_CONTRATO: &str = "SELECT c.id_erp, c.numero, c.empresa_id, COALESCE(e.nome_fantasia, e.razao_social) AS empresa_nome, \
    c.descricao, c.inicio, c.fim, c.valor_mensal, c.valor_total FROM contrato_erp c LEFT JOIN empresa e ON e.id=c.empresa_id";

impl IntegracaoV2 {
    /// O contrato `id_erp` como está (trava a linha).
    pub async fn contrato(tx: &mut Tx<'_>, id_erp: i64) -> Resultado<Option<ContratoDoErp>> {
        Ok(sqlx::query_as(&format!("{SELECT_CONTRATO} WHERE c.id_erp=$1 AND c.arquivado_em IS NULL FOR UPDATE OF c"))
            .bind(id_erp)
            .fetch_optional(&mut **tx)
            .await?)
    }

    /// Grava o contrato (cria ou atualiza pelo `id_erp`, tirando do arquivo); devolve o id da linha.
    pub async fn gravar_contrato(
        tx: &mut Tx<'_>,
        c: &ContratoAtivoV2,
        empresa: Option<i64>,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO contrato_erp (id_erp, numero, empresa_id, cliente_cnpj, oportunidade_id, descricao, inicio, fim, \
             valor_mensal, valor_total) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) \
             ON CONFLICT (id_erp) DO UPDATE SET numero=EXCLUDED.numero, empresa_id=EXCLUDED.empresa_id, \
             cliente_cnpj=EXCLUDED.cliente_cnpj, oportunidade_id=EXCLUDED.oportunidade_id, descricao=EXCLUDED.descricao, \
             inicio=EXCLUDED.inicio, fim=EXCLUDED.fim, valor_mensal=EXCLUDED.valor_mensal, valor_total=EXCLUDED.valor_total, \
             arquivado_em=NULL RETURNING id",
        )
        .bind(c.id_erp)
        .bind(&c.numero)
        .bind(empresa)
        .bind(&c.origem.cliente_cnpj)
        .bind(c.origem.oportunidade_id_eng)
        .bind(&c.descricao)
        .bind(c.inicio)
        .bind(c.fim)
        .bind(c.valor_mensal)
        .bind(c.valor_total)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Arquiva os contratos que não vieram (deixaram de ser ativos no ERP); devolve os ids.
    pub async fn arquivar_os_que_sumiram(tx: &mut Tx<'_>, vieram: &[i64]) -> Resultado<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "UPDATE contrato_erp SET arquivado_em=LOCALTIMESTAMP(3) WHERE arquivado_em IS NULL AND NOT (id_erp = ANY($1)) RETURNING id",
        )
        .bind(vieram)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Os contratos ativos do ERP (de uma empresa, se pedido), do que vence primeiro.
    pub async fn contratos(db: &Db, empresa: Option<i64>) -> Resultado<Vec<ContratoDoErp>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_CONTRATO} WHERE c.arquivado_em IS NULL AND ($1::BIGINT IS NULL OR c.empresa_id=$1) \
             ORDER BY c.fim NULLS LAST, c.numero"
        ))
        .bind(empresa)
        .fetch_all(db)
        .await?)
    }

    /// O último aviso `proposta` do ERP sobre a oportunidade.
    pub async fn orcamento(db: &Db, oportunidade: i64) -> Resultado<Option<OrcamentoDoErp>> {
        Ok(sqlx::query_as(
            "SELECT dados->>'numero' AS numero, dados->>'status' AS status, (dados->>'valor')::NUMERIC AS valor, recebido_em \
             FROM erp_aviso WHERE tipo='proposta' AND (dados->>'oportunidade_id_eng')::BIGINT=$1 AND erro IS NULL \
             ORDER BY recebido_em DESC, id DESC LIMIT 1",
        )
        .bind(oportunidade)
        .fetch_optional(db)
        .await?)
    }
}
