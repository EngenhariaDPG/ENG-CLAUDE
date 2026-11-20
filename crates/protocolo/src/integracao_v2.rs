//! O contrato da conversa entre o Eng CRM e o Eng ERP, **versão 2** (ERP 1.6 / CRM 2.44, fase 5 do
//! acabamento, `docs/acabamento/fase-5.md`). A v2 não troca a v1: só acrescenta o que vai do ERP para o
//! CRM agora que o **ERP é o dono do catálogo e do preço** (decisão do Denys, 16/11):
//!
//! - `PUT /integracao/v2/catalogo` — o catálogo inteiro do ERP ([`CatalogoV2`]); o CRM guarda uma cópia
//!   só para ler (F5-R02).
//! - `PUT /integracao/v2/contratos` — os contratos ativos do ERP ([`ContratosV2`]); a carteira do CRM
//!   mostra, só para ler (F5-R05).
//!
//! O ERP manda os dois a cada conversa. Um CRM 2.43 ou mais velho responde 404: o ERP segue sem eles.
//! Os dois programas usam estes mesmos tipos (um campo trocado num lado é erro de compilação no outro).

use crate::integracao_v1::OrigemErpV1;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Um serviço do catálogo do ERP.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ServicoErpV2 {
    /// Id no ERP.
    pub id_erp: i64,
    /// Código no ERP (o que as obrigações do CRM guardam, F5-R03).
    pub codigo: String,
    /// Nome.
    pub nome: String,
    /// Unidade (serviço, m², ponto…).
    pub unidade: String,
    /// Preço base.
    #[ts(type = "string")]
    pub preco_base: Decimal,
    /// Exige ART.
    pub exige_art: bool,
    /// Recorrente (contrato mensal, como PMOC).
    pub recorrente: bool,
    /// Validade em meses.
    pub validade_meses: Option<i32>,
    /// Descrição padrão.
    pub descricao: Option<String>,
    /// Checklist padrão (lista de textos).
    #[ts(type = "unknown")]
    pub checklist: Value,
    /// Documentos obrigatórios (lista de textos).
    #[ts(type = "unknown")]
    pub documentos: Value,
    /// O serviço do CRM de onde este veio (o ERP guarda o vínculo), se veio de lá.
    pub id_eng: Option<i64>,
}

/// O catálogo inteiro do ERP (só os ativos: o que não vem fica arquivado no CRM).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Default)]
pub struct CatalogoV2 {
    /// Os serviços ativos.
    pub servicos: Vec<ServicoErpV2>,
}

/// Um contrato ativo no ERP.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ContratoAtivoV2 {
    /// Id no ERP.
    pub id_erp: i64,
    /// Número do contrato.
    pub numero: String,
    /// De quem é (o cliente pelo id no CRM ou pelo CNPJ).
    #[serde(flatten)]
    pub origem: OrigemErpV1,
    /// Descrição (o objeto do contrato).
    pub descricao: Option<String>,
    /// Início.
    pub inicio: Option<NaiveDate>,
    /// Fim (renovação).
    pub fim: Option<NaiveDate>,
    /// Valor mensal (recorrente).
    #[ts(type = "string | null")]
    pub valor_mensal: Option<Decimal>,
    /// Valor total.
    #[ts(type = "string | null")]
    pub valor_total: Option<Decimal>,
}

/// Os contratos ativos do ERP (o que não vem deixou de ser ativo).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Default)]
pub struct ContratosV2 {
    /// Os contratos ativos.
    pub contratos: Vec<ContratoAtivoV2>,
}

/// A ligação entre o serviço do ERP e a cópia dele no CRM: o ERP guarda, e daí em diante entende o
/// `servico_id_eng` das vendas e dos pedidos de orçamento que citam a cópia.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct LigacaoV2 {
    /// Id no ERP.
    pub id_erp: i64,
    /// Id da cópia no CRM.
    pub id_eng: i64,
}

/// O que o CRM fez com o que recebeu.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Default)]
#[serde(default)]
pub struct RecebidoV2 {
    /// Quantos vieram.
    pub recebidos: usize,
    /// Quantos mudaram alguma coisa no CRM.
    pub mudaram: usize,
    /// Quantos o CRM arquivou (sumiram da lista).
    pub arquivados: usize,
    /// No catálogo: a ligação de cada serviço do ERP com a cópia no CRM.
    pub ligacoes: Vec<LigacaoV2>,
}
