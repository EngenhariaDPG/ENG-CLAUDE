//! Modelo dos dados do escritório (registro único).

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

/// Os dados do próprio escritório: aparecem nas propostas, nos relatórios e nos documentos.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Default, TS)]
#[serde(default)]
pub struct Escritorio {
    /// Razão social.
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// CNPJ.
    pub cnpj: Option<String>,
    /// Registro no CREA do responsável técnico.
    pub crea: Option<String>,
    /// Engenheiro responsável (assina propostas e relatórios)
    pub responsavel: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Endereço (rua, número, complemento).
    pub endereco: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF (sigla do estado).
    pub uf: Option<String>,
    /// Dados para pagamento (banco, agência, conta, PIX), impressos na proposta.
    pub dados_bancarios: Option<String>,
    /// Texto padrão das condições da proposta.
    pub texto_padrao_proposta: Option<String>,
    /// Custo da hora do escritório (para a composição do preço das propostas).
    #[ts(type = "string | null")]
    pub custo_hora: Option<rust_decimal::Decimal>,
}

/// Os dados já conferidos para gravar: CNPJ, UF, e-mail e telefone validados, cidade como o IBGE
/// escreve (com o código do município) e custo da hora só se positivo.
#[derive(Debug, Clone)]
pub struct EscritorioConferido {
    /// Os dados conferidos.
    pub dados: Escritorio,
    /// Código IBGE do município do escritório.
    pub municipio_ibge: Option<i32>,
}
