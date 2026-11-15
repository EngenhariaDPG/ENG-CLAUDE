//! O contrato da conversa com o Eng ERP, **versão 1** (ADR 0039). Tudo o que passa pela porta de
//! integração tem a forma destes tipos; o documento `docs/integracao/eng-erp-v1.md` explica cada
//! um com exemplos. Mudança que quebra o ERP = versão 2 (as rotas mudam de `/v1` para `/v2`);
//! campo novo opcional não quebra.

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Versão do contrato.
pub const VERSAO_CONTRATO: &str = "1";

/// O que o Comercial diz de si (`GET /integracao/v1/info`).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct InfoV1 {
    /// "Eng Comercial".
    pub produto: String,
    /// Versão do Eng (2.37.0…).
    pub versao: String,
    /// Versão do contrato ("1").
    pub contrato: String,
    /// Nome do escritório.
    pub escritorio: String,
    /// CNPJ do escritório (só dígitos).
    pub cnpj: Option<String>,
    /// O último número de aviso que já existe (para começar a ouvir depois da carga inicial).
    pub ultimo_seq: i64,
}

/// Um aviso do Comercial para o ERP (`GET /integracao/v1/eventos`). Os dados são o estado
/// **atual** do que mudou (o ERP grava por cima: receber o mesmo aviso duas vezes não faz mal).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct EventoV1 {
    /// Número crescente (use o maior recebido em `depois` na próxima busca).
    pub seq: i64,
    /// "cliente", "servico", "venda" ou "oportunidade_perdida".
    pub tipo: String,
    /// Quando aconteceu.
    pub ocorrido_em: NaiveDateTime,
    /// O id no Comercial do que mudou.
    pub id_eng: i64,
    /// [`ClienteV1`], [`ServicoV1`], [`VendaV1`] ou [`PerdaV1`]; vazio se não existe mais.
    #[ts(type = "unknown")]
    pub dados: Option<Value>,
}

/// Página de avisos.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct EventosV1 {
    /// Os avisos, em ordem de `seq`.
    pub eventos: Vec<EventoV1>,
    /// O maior `seq` olhado (pode ser maior que o do último aviso: mudanças que não interessam ao
    /// ERP são puladas). Use em `depois` na próxima busca.
    pub ate_seq: i64,
    /// Tem mais depois destes.
    pub mais: bool,
}

/// Uma pessoa de contato do cliente.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, sqlx::FromRow)]
pub struct ContatoV1 {
    /// Id no Comercial.
    pub id_eng: i64,
    /// Nome.
    pub nome: String,
    /// Cargo.
    pub cargo: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// WhatsApp.
    pub whatsapp: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Contato principal.
    pub principal: bool,
}

/// Um cliente (empresa) do Comercial.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, sqlx::FromRow)]
pub struct ClienteV1 {
    /// Id no Comercial (guarde: os avisos e as vendas apontam para ele).
    pub id_eng: i64,
    /// Código no Comercial (EMP-0001).
    pub codigo: String,
    /// CNPJ (só dígitos), se houver.
    pub cnpj: Option<String>,
    /// Razão social.
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// Endereço.
    pub endereco: Option<String>,
    /// Bairro.
    pub bairro: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF.
    pub uf: Option<String>,
    /// CEP.
    pub cep: Option<String>,
    /// Código IBGE do município.
    pub municipio_ibge: Option<i32>,
    /// Telefone.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// É cliente (já comprou ou está em negociação).
    pub cliente: bool,
    /// É fornecedor.
    pub fornecedor: bool,
    /// Arquivada no Comercial.
    pub arquivado: bool,
    /// Contatos.
    #[sqlx(skip)]
    pub contatos: Vec<ContatoV1>,
}

/// Um serviço do catálogo.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, sqlx::FromRow)]
pub struct ServicoV1 {
    /// Id no Comercial.
    pub id_eng: i64,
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
    /// Validade em meses (laudo de 12 meses…).
    pub validade_meses: Option<i32>,
    /// Descrição padrão.
    pub descricao: Option<String>,
    /// Checklist padrão (lista de itens).
    #[ts(type = "unknown")]
    pub checklist: Value,
    /// Documentos obrigatórios.
    #[ts(type = "unknown")]
    pub documentos: Value,
    /// Arquivado no Comercial.
    pub arquivado: bool,
}

/// Um item vendido.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, sqlx::FromRow)]
pub struct ItemVendaV1 {
    /// Serviço do catálogo (id no Comercial), se houver.
    pub servico_id_eng: Option<i64>,
    /// Nome do serviço no catálogo.
    pub servico_nome: Option<String>,
    /// Descrição na proposta.
    pub descricao: String,
    /// Quantidade.
    #[ts(type = "string")]
    pub quantidade: Decimal,
    /// Valor unitário.
    #[ts(type = "string")]
    pub valor_unitario: Decimal,
    /// Subtotal.
    #[ts(type = "string")]
    pub subtotal: Decimal,
    /// Recorrente (do catálogo).
    pub recorrente: bool,
    /// Validade em meses (do catálogo).
    pub validade_meses: Option<i32>,
}

/// Como o cliente aceitou.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct AceiteV1 {
    /// Data do aceite.
    pub em: Option<NaiveDate>,
    /// Quem aceitou.
    pub por: Option<String>,
    /// assinatura, whatsapp, email, verbal, pedido_compra, contrato, outro.
    pub canal: Option<String>,
    /// Referência (número do pedido de compra…).
    pub referencia: Option<String>,
    /// Observações do aceite.
    pub obs: Option<String>,
}

/// Uma venda fechada: a oportunidade ganha e a proposta aceita (o ERP abre contrato e OS a partir
/// daqui).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct VendaV1 {
    /// Oportunidade (id no Comercial).
    pub oportunidade_id_eng: i64,
    /// Código da oportunidade (OP-0012).
    pub oportunidade_codigo: String,
    /// Título.
    pub titulo: String,
    /// O cliente.
    pub cliente: ClienteV1,
    /// Valor fechado.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// Quando fechou.
    pub fechada_em: Option<NaiveDateTime>,
    /// Código da proposta aceita (PR-0012), se a venda veio de proposta.
    pub proposta_codigo: Option<String>,
    /// Revisão da proposta.
    pub proposta_revisao: Option<i32>,
    /// Condições de pagamento.
    pub condicoes_pagamento: Option<String>,
    /// Prazo de execução.
    pub prazo_execucao: Option<String>,
    /// Observações da proposta.
    pub observacoes: Option<String>,
    /// Os itens vendidos (da opção escolhida, quando a proposta tinha opções).
    pub itens: Vec<ItemVendaV1>,
    /// O aceite.
    pub aceite: Option<AceiteV1>,
}

/// Uma oportunidade perdida (o ERP cancela o que tiver adiantado).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, sqlx::FromRow)]
pub struct PerdaV1 {
    /// Oportunidade (id no Comercial).
    pub oportunidade_id_eng: i64,
    /// Código.
    pub oportunidade_codigo: String,
    /// Cliente (id no Comercial).
    pub cliente_id_eng: i64,
    /// Motivo da perda.
    pub motivo: Option<String>,
}

/// Um aviso do ERP para o Comercial (`POST /integracao/v1/avisos`).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct AvisoErpV1 {
    /// Id único do aviso no ERP (o Comercial ignora repetidos).
    pub id: String,
    /// "contrato", "os" ou "fatura" (tipo desconhecido fica guardado sem efeito).
    pub tipo: String,
    /// Quando aconteceu no ERP.
    pub ocorrido_em: Option<NaiveDateTime>,
    /// [`ContratoErpV1`], [`OsErpV1`] ou [`FaturaErpV1`].
    #[ts(type = "unknown")]
    pub dados: Value,
}

/// De quem é: o cliente pelo id no Comercial ou pelo CNPJ, e a venda de origem, se houver.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Default)]
#[serde(default)]
pub struct OrigemErpV1 {
    /// Cliente (id no Comercial).
    pub cliente_id_eng: Option<i64>,
    /// CNPJ do cliente (só dígitos), se não tiver o id.
    pub cliente_cnpj: Option<String>,
    /// Oportunidade de origem (id no Comercial).
    pub oportunidade_id_eng: Option<i64>,
}

/// Um contrato no ERP.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ContratoErpV1 {
    /// Id no ERP.
    pub id_erp: String,
    /// Número do contrato.
    pub numero: String,
    /// De quem é.
    #[serde(flatten)]
    pub origem: OrigemErpV1,
    /// ativo, encerrado ou cancelado.
    pub status: String,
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
    /// Descrição.
    pub descricao: Option<String>,
}

/// Uma ordem de serviço no ERP.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct OsErpV1 {
    /// Id no ERP.
    pub id_erp: String,
    /// Número da OS.
    pub numero: String,
    /// De quem é.
    #[serde(flatten)]
    pub origem: OrigemErpV1,
    /// aberta, em_execucao, concluida ou cancelada.
    pub status: String,
    /// Quando foi concluída.
    pub concluida_em: Option<NaiveDate>,
    /// Descrição.
    pub descricao: Option<String>,
}

/// Uma fatura (conta a receber) no ERP.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct FaturaErpV1 {
    /// Id no ERP.
    pub id_erp: String,
    /// Número (nota fiscal ou título).
    pub numero: String,
    /// De quem é.
    #[serde(flatten)]
    pub origem: OrigemErpV1,
    /// emitida, paga, atrasada ou cancelada.
    pub status: String,
    /// Valor.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// Vencimento.
    pub vencimento: Option<NaiveDate>,
    /// Quando foi paga.
    pub pago_em: Option<NaiveDate>,
}

/// O que aconteceu com cada aviso recebido.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct RecebimentoV1 {
    /// Id do aviso no ERP.
    pub id: String,
    /// recebido (novo), repetido (já tinha) ou erro.
    pub situacao: String,
    /// O que o Comercial fez, ou o erro.
    pub texto: String,
}
