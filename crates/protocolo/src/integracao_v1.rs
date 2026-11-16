//! O contrato da conversa entre o Eng Comercial e o Eng ERP, **versão 1** (ADR 0039). Mora aqui, no
//! `eng-protocolo`, porque os dois lados usam os mesmos tipos: o Comercial responde (`eng_crm::integracao`)
//! e o ERP pergunta (`eng-erp-integracao`), sem um carregar o outro. Tudo o que passa pela porta de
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
    /// "Eng CRM" (o antigo Eng Comercial, até a 2.37).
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

/// Os dados da empresa no Eng CRM (`GET /integracao/v1/escritorio`, CRM 2.40): o ERP oferece
/// "Trazer do Eng CRM" em Dados da empresa, para não digitar de novo. Só leitura.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Default)]
#[serde(default)]
pub struct EscritorioV1 {
    /// Razão social.
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// CNPJ (só dígitos).
    pub cnpj: Option<String>,
    /// Registro no CREA.
    pub crea: Option<String>,
    /// Responsável técnico (assina propostas e relatórios).
    pub responsavel: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Endereço.
    pub endereco: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF.
    pub uf: Option<String>,
    /// Dados para pagamento (banco, PIX), que no ERP vão para o rodapé dos documentos.
    pub dados_bancarios: Option<String>,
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

// ---------------------------------------------------------------- Comercial 2.38 / ERP 0.7
// Campos e tipos novos, todos opcionais para quem não os conhece (não quebram a v1).

/// Uma oportunidade que o engenheiro mandou orçar no ERP pelo botão "Orçar no ERP" (aviso
/// `orcar`, Comercial 2.38): o ERP abre um orçamento com o cliente e o serviço pedidos.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct OportunidadeV1 {
    /// Id da oportunidade no Comercial (volta nos avisos `proposta` do ERP).
    pub oportunidade_id_eng: i64,
    /// Código (OP-2026-0057).
    pub oportunidade_codigo: String,
    /// Título.
    pub titulo: String,
    /// O cliente.
    pub cliente: ClienteV1,
    /// O serviço do catálogo pedido, se houver.
    pub servico_id_eng: Option<i64>,
    /// O nome do serviço pedido.
    pub servico_nome: Option<String>,
    /// O valor que o Comercial estimou.
    #[ts(type = "string | null")]
    pub valor_estimado: Option<Decimal>,
    /// O que o cliente pediu (as notas da oportunidade, a mais nova primeiro).
    pub pedido: Option<String>,
    /// Quando o engenheiro pediu o orçamento.
    pub pedido_em: Option<NaiveDateTime>,
}

/// A proposta feita no ERP para uma oportunidade do Comercial (aviso `proposta`, ERP 0.7):
/// `enviada` passa a oportunidade para o estágio Proposta com o valor; `aceita` a ganha (pelo valor
/// aceito); `recusada` a perde, com o motivo.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct PropostaErpV1 {
    /// Id no ERP.
    pub id_erp: String,
    /// Código (ORC-2026-0012).
    pub numero: String,
    /// Cliente e oportunidade.
    #[serde(flatten)]
    pub origem: OrigemErpV1,
    /// `enviada`, `aceita` ou `recusada`.
    pub status: String,
    /// O valor (o da opção aceita, quando aceita).
    #[ts(type = "string | null")]
    pub valor: Option<Decimal>,
    /// O motivo da recusa.
    pub motivo: Option<String>,
    /// O título do orçamento.
    pub descricao: Option<String>,
}

/// Um contrato do antigo Eng Gestão, guardado no banco do Comercial (para o ERP importar).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, sqlx::FromRow)]
pub struct ContratoLegadoV1 {
    /// Id no Comercial.
    pub id_eng: i64,
    /// Código antigo.
    pub codigo: String,
    /// O cliente (id no Comercial).
    pub cliente_id_eng: i64,
    /// O serviço (nome).
    pub servico_nome: Option<String>,
    /// O objeto.
    pub objeto: String,
    /// Valor mensal.
    #[ts(type = "string")]
    pub valor_mensal: Decimal,
    /// Dia do vencimento.
    pub dia_vencimento: i16,
    /// Início.
    pub inicio: NaiveDate,
    /// Fim.
    pub fim: NaiveDate,
    /// Situação no Gestão.
    pub status: String,
    /// Índice de reajuste.
    pub reajuste_indice: String,
    /// Observações.
    pub observacoes: Option<String>,
}

/// Uma conta (a receber ou a pagar) do antigo Eng Gestão.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, sqlx::FromRow)]
pub struct TituloLegadoV1 {
    /// Id no Comercial.
    pub id_eng: i64,
    /// Código antigo.
    pub codigo: String,
    /// `receber` ou `pagar` (como estava no Gestão).
    pub tipo: String,
    /// Descrição.
    pub descricao: String,
    /// Cliente ou fornecedor (texto).
    pub contraparte: Option<String>,
    /// O cliente (id no Comercial), se houver.
    pub cliente_id_eng: Option<i64>,
    /// Competência (AAAA-MM).
    pub competencia: Option<String>,
    /// Valor.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// Vencimento.
    pub vencimento: NaiveDate,
    /// Pago em.
    pub pago_em: Option<NaiveDate>,
    /// Valor pago.
    #[ts(type = "string | null")]
    pub valor_pago: Option<Decimal>,
    /// Situação no Gestão.
    pub status: String,
    /// Número da nota.
    pub nota_numero: Option<String>,
}

/// O que sobrou do antigo Eng Gestão (`GET /integracao/v1/legado`, Comercial 2.38).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Default)]
pub struct LegadoV1 {
    /// Os contratos (os arquivados ficam de fora).
    pub contratos: Vec<ContratoLegadoV1>,
    /// As contas (as arquivadas ficam de fora).
    pub titulos: Vec<TituloLegadoV1>,
    /// Os clientes citados, para o ERP cadastrar.
    pub clientes: Vec<ClienteV1>,
}
