//! O que o ERP manda cobrar e o que o complemento devolve (ADR 0041, item 4).
//!
//! **Origem** é algo do ERP que gera um título a receber: a parcela prevista de um contrato
//! (`parcela:<id>`) ou a OS concluída com valor a faturar (`os:<id>`). O ERP manda a lista inteira
//! das que valem e a das canceladas; o complemento cria ou acerta os títulos pela chave e cancela os
//! de origem cancelada — o que já foi recebido (total ou parcial) não muda.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// O cliente de uma origem (para o título e o relatório; o complemento não lê o cadastro do ERP).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
pub struct ClienteOrigem {
    /// O id do cliente no ERP.
    pub id: i64,
    /// Nome (fantasia, se tiver).
    pub nome: String,
    /// CNPJ ou CPF.
    pub documento: Option<String>,
}

/// Uma origem a cobrar.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
pub struct Origem {
    /// A chave que não muda (`parcela:12`, `os:5`).
    pub chave: String,
    /// O código no ERP para mostrar (CTR-2026-0001, OS-2026-0003).
    pub referencia: String,
    /// O que é ("PMOC do bloco B — nov/2026").
    pub descricao: String,
    /// O cliente.
    pub cliente: ClienteOrigem,
    /// O vencimento.
    pub vencimento: NaiveDate,
    /// O valor.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// O % retido na nota pelo cliente (do contrato), para o líquido previsto.
    #[ts(type = "string")]
    pub retencoes_percentual: Decimal,
    /// O mês do serviço (dia 1), quando a origem sabe (a parcela do contrato, ERP 0.7). Sem ele, o
    /// Financeiro usa o mês do vencimento. Campo novo opcional: o Financeiro 1.1 o ignora.
    #[serde(default)]
    #[ts(optional)]
    pub competencia: Option<NaiveDate>,
}

/// O pedido `fin_sincronizar`: as origens que valem e as chaves das canceladas.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Sincronizacao {
    /// As origens que valem.
    pub origens: Vec<Origem>,
    /// As chaves das que deixaram de valer.
    pub canceladas: Vec<String>,
}

/// O que a sincronização fez.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
pub struct ResultadoSincronizacao {
    /// Títulos novos.
    pub criados: usize,
    /// Títulos acertados (valor, vencimento ou descrição mudaram).
    pub atualizados: usize,
    /// Títulos cancelados.
    pub cancelados: usize,
}

/// A situação de uma origem no complemento (`fin_situacao_origens`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
pub struct SituacaoOrigem {
    /// A chave da origem.
    pub chave: String,
    /// `aberto`, `parcial`, `pago` ou `cancelado`.
    pub status: String,
    /// Quanto já entrou.
    #[ts(type = "string")]
    pub recebido: Decimal,
    /// Quando entrou a última baixa.
    pub recebido_em: Option<NaiveDate>,
}

/// A chave da origem de uma parcela de contrato.
pub fn chave_parcela(id: i64) -> String {
    format!("parcela:{id}")
}

/// A chave da origem de uma OS.
pub fn chave_os(id: i64) -> String {
    format!("os:{id}")
}

/// Um título do projeto, como o ERP mostra na aba Financeiro do projeto (`fin_projeto`, 1.3).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
pub struct TituloDoProjeto {
    /// O id no Financeiro.
    pub id: i64,
    /// REC-2026-0001 / PAG-2026-0001.
    pub codigo: String,
    /// `receber` ou `pagar`.
    pub tipo: String,
    /// `aberto`, `parcial` ou `pago`.
    pub status: String,
    /// O que é.
    pub descricao: String,
    /// O cliente ou o fornecedor.
    pub pessoa: String,
    /// O vencimento.
    pub vencimento: NaiveDate,
    /// O valor líquido (valor − retenções).
    #[ts(type = "string")]
    pub valor: Decimal,
    /// O que já foi quitado.
    #[ts(type = "string")]
    pub quitado: Decimal,
    /// Veio do ERP (parcela, OS); vazio = lançado no projeto.
    pub origem: Option<String>,
}

/// O financeiro de um projeto (`fin_projeto`, Financeiro 1.3): os títulos lançados no projeto e os
/// que vieram das origens dele, com as somas.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
pub struct FinanceiroProjeto {
    /// Os títulos (sem os cancelados), pelo vencimento.
    pub titulos: Vec<TituloDoProjeto>,
    /// A receber (líquido), total.
    #[ts(type = "string")]
    pub receber: Decimal,
    /// Já recebido.
    #[ts(type = "string")]
    pub recebido: Decimal,
    /// A pagar (despesas do projeto), total.
    #[ts(type = "string")]
    pub pagar: Decimal,
    /// Já pago.
    #[ts(type = "string")]
    pub pago: Decimal,
}

impl FinanceiroProjeto {
    /// Soma os títulos.
    pub fn de(titulos: Vec<TituloDoProjeto>) -> Self {
        let soma = |tipo: &str, f: fn(&TituloDoProjeto) -> Decimal| {
            titulos
                .iter()
                .filter(|t| t.tipo == tipo)
                .map(f)
                .sum::<Decimal>()
        };
        FinanceiroProjeto {
            receber: soma("receber", |t| t.valor),
            recebido: soma("receber", |t| t.quitado),
            pagar: soma("pagar", |t| t.valor),
            pago: soma("pagar", |t| t.quitado),
            titulos,
        }
    }
}
