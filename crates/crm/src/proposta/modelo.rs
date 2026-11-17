//! Modelo da proposta: o documento (seções, parcelas), estados, itens, modelos de proposta e as
//! regras sem banco.

use super::inicio::PassoInicio;
use super::opcoes::{validar_opcoes, OpcaoProposta, TotalOpcao};
use crate::precificacao::{Composicao, Precificacao};
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::dinheiro::{arredondar, reais as moeda};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Estado;
use eng_sistema::db::{obrigatorio, opcional};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::FromRow;
use ts_rs::TS;

/// Condições de pagamento de uma proposta nova.
pub const CONDICOES_PADRAO: &str = "50% no aceite e 50% na entrega";

/// Seção do documento da proposta (escopo, premissas, exclusões… o que o engenheiro quiser).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Secao {
    /// Título da seção.
    pub titulo: String,
    /// Texto da seção.
    pub texto: String,
}

/// Parcela combinada: valor fixo ou % do total, e quando vence (texto livre).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct ParcelaProposta {
    /// O que a parcela paga.
    pub descricao: String,
    /// Percentual do total (ou `valor`)
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub percentual: Option<Decimal>,
    /// Valor fixo (ou `percentual`)
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub valor: Option<Decimal>,
    /// Quando vence (texto livre)
    pub quando: Option<String>,
}

/// Por onde chegou o pedido.
pub const CANAIS_DEMANDA: &[&str] = &[
    "whatsapp",
    "visita",
    "reuniao",
    "ligacao",
    "email",
    "indicacao",
    "outro",
];
/// Por que a proposta foi revisada.
pub const MOTIVOS_REVISAO: &[&str] = &[
    "desconto",
    "escopo",
    "prazo",
    "pagamento",
    "correcao",
    "outro",
];

/// `None` se vazio; erro se não é uma das opções.
pub fn validar_escolha(
    campo: &str,
    v: &Option<String>,
    opcoes: &[&str],
) -> Resultado<Option<String>> {
    match opcional(v) {
        None => Ok(None),
        Some(x) if opcoes.contains(&x.as_str()) => Ok(Some(x)),
        Some(_) => Err(Erro::validacao(campo, "Opção inválida")),
    }
}

/// Limpa e confere as seções do documento.
pub fn validar_secoes(l: &[Secao]) -> Resultado<Vec<Secao>> {
    let l: Vec<Secao> = l
        .iter()
        .map(|s| Secao {
            titulo: s.titulo.trim().chars().take(120).collect(),
            texto: s.texto.trim_end().to_string(),
        })
        .filter(|s| !s.titulo.is_empty() || !s.texto.trim().is_empty())
        .collect();
    if l.len() > 40 {
        return Err(Erro::validacao("secoes", "Seções demais (máximo 40)"));
    }
    if l.iter().any(|s| s.titulo.is_empty()) {
        return Err(Erro::validacao("secoes", "Toda seção precisa de um título"));
    }
    if l.iter().any(|s| s.texto.chars().count() > 20_000) {
        return Err(Erro::validacao("secoes", "Texto de seção longo demais"));
    }
    Ok(l)
}

/// Limpa e confere as parcelas (soma dos percentuais até 100%).
pub fn validar_parcelas(l: &[ParcelaProposta]) -> Resultado<Vec<ParcelaProposta>> {
    let cem = Decimal::from(100);
    let l: Vec<ParcelaProposta> = l
        .iter()
        .map(|p| ParcelaProposta {
            descricao: p.descricao.trim().chars().take(200).collect(),
            percentual: p.percentual.filter(|v| *v > Decimal::ZERO),
            valor: p.valor.filter(|v| *v > Decimal::ZERO).map(arredondar),
            quando: p
                .quando
                .as_deref()
                .map(str::trim)
                .filter(|q| !q.is_empty())
                .map(|q| q.chars().take(200).collect()),
        })
        .filter(|p| !p.descricao.is_empty() || p.percentual.is_some() || p.valor.is_some())
        .collect();
    if l.len() > 60 {
        return Err(Erro::validacao("parcelas", "Parcelas demais (máximo 60)"));
    }
    for (i, p) in l.iter().enumerate() {
        if p.descricao.is_empty() {
            return Err(Erro::validacao(
                "parcelas",
                format!("Parcela {}: descreva a parcela", i + 1),
            ));
        }
        if p.percentual.is_some() && p.valor.is_some() {
            return Err(Erro::validacao(
                "parcelas",
                format!("Parcela {}: use % ou valor, não os dois", i + 1),
            ));
        }
        if p.percentual.is_some_and(|v| v > cem) {
            return Err(Erro::validacao(
                "parcelas",
                format!("Parcela {}: percentual acima de 100%", i + 1),
            ));
        }
    }
    let soma: Decimal = l.iter().filter_map(|p| p.percentual).sum();
    if soma > cem {
        return Err(Erro::validacao(
            "parcelas",
            format!("Os percentuais somam {}%, mais que 100%", soma.normalize()),
        ));
    }
    Ok(l)
}

/// Valor de cada parcela para um total: % é sempre do total; se todas forem % e somarem 100%, a
/// última leva a diferença do arredondamento.
pub fn parcelas_em_valores(
    l: &[ParcelaProposta],
    total: Decimal,
) -> Vec<(String, Decimal, Option<String>)> {
    let cem = Decimal::from(100);
    let mut v: Vec<(String, Decimal, Option<String>)> = l
        .iter()
        .map(|p| {
            let valor = match (p.valor, p.percentual) {
                (Some(x), _) => x,
                (None, Some(pc)) => arredondar(total * pc / cem),
                _ => Decimal::ZERO,
            };
            (p.descricao.clone(), valor, p.quando.clone())
        })
        .collect();
    let todas_pct = !l.is_empty() && l.iter().all(|p| p.percentual.is_some());
    let soma_pct: Decimal = l.iter().filter_map(|p| p.percentual).sum();
    if todas_pct && soma_pct == cem {
        let resto = total - v.iter().map(|x| x.1).sum::<Decimal>();
        if let Some(u) = v.last_mut() {
            u.1 += resto;
        }
    }
    v.retain(|x| x.1 > Decimal::ZERO);
    v
}

enum_texto!(
    /// Situação da proposta: rascunho, enviada, aceita, recusada ou substituída.
    StatusProposta {
        Rascunho => "rascunho",
        Enviada => "enviada",
        Aceita => "aceita",
        Recusada => "recusada",
        Expirada => "expirada",
        Substituida => "substituida",
    }
);

/// Passagens permitidas entre os estados (o resto da conferência vem do trait [`Estado`]).
impl Estado for StatusProposta {
    fn pode_ir_para(&self, para: Self) -> bool {
        use StatusProposta::*;
        matches!(
            (self, para),
            (Rascunho, Enviada)
                | (Enviada, Aceita)
                | (Enviada, Recusada)
                | (Enviada, Expirada)
                | (Enviada, Substituida)
                | (Recusada, Substituida)
                | (Expirada, Substituida)
                | (Expirada, Enviada)
        )
    }
}

/// A proposta (uma revisão), com a oportunidade e o cliente.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
pub struct Proposta {
    /// Identificador no banco.
    pub id: i64,
    /// Código legível (o que aparece nas telas e documentos).
    pub codigo: String,
    /// Número da revisão (0 = R00)
    pub revisao: i32,
    /// Oportunidade (id).
    pub oportunidade_id: i64,
    /// Código da oportunidade (para mostrar).
    pub oportunidade_codigo: String,
    /// Título da proposta.
    pub titulo: String,
    /// Empresa (id).
    pub empresa_id: i64,
    /// Nome da empresa (para mostrar).
    pub empresa_nome: Option<String>,
    /// Rascunho, enviada, aceita, recusada ou substituída.
    pub status: String,
    /// Validade da proposta.
    pub validade: Option<NaiveDate>,
    /// Condições de pagamento.
    pub condicoes_pagamento: Option<String>,
    /// Prazo de execução.
    pub prazo_execucao: Option<String>,
    /// Observações livres.
    pub observacoes: Option<String>,
    /// Total (itens menos desconto)
    #[ts(type = "string")]
    pub total: Decimal,
    /// Quando foi enviada ao cliente.
    pub enviada_em: Option<NaiveDateTime>,
    /// Quando o cliente respondeu.
    pub respondida_em: Option<NaiveDateTime>,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
    // 2.9: o documento
    /// Seções do documento.
    #[ts(as = "Vec<Secao>")]
    pub secoes: Json<Vec<Secao>>,
    /// Parcelas combinadas.
    #[ts(as = "Vec<ParcelaProposta>")]
    pub parcelas: Json<Vec<ParcelaProposta>>,
    /// O documento mostra os itens com preço (ou só o total)
    pub mostrar_itens: bool,
    /// Desconto em reais.
    #[ts(type = "string")]
    pub desconto: Decimal,
    /// Composição do preço (horas, despesas, impostos e margem)
    #[ts(as = "Option<Composicao>")]
    pub composicao: Option<Json<Composicao>>,
    /// Por que foi revisada.
    pub motivo_revisao: Option<String>,
    /// Nota da revisão para o cliente.
    pub nota_revisao: Option<String>,
    /// Como o pedido chegou (e-mail, WhatsApp, visita…)
    pub demanda_canal: Option<String>,
    /// Quando o pedido chegou.
    pub demanda_data: Option<NaiveDate>,
    /// O que o cliente pediu.
    pub demanda_resumo: Option<String>,
    /// Como o cliente aceitou.
    pub aceite_canal: Option<String>,
    /// Data do aceite.
    pub aceite_em: Option<NaiveDate>,
    /// Quem aceitou.
    pub aceite_por: Option<String>,
    /// Referência do aceite (número do pedido, e-mail…)
    pub aceite_referencia: Option<String>,
    /// Valor aceito.
    #[ts(type = "string | null")]
    pub aceite_valor: Option<Decimal>,
    /// Observação sobre o aceite.
    pub aceite_obs: Option<String>,
    /// Arquivo do aceite no cofre (id)
    pub aceite_arquivo_id: Option<i64>,
    /// As opções oferecidas (vazio: proposta sem opções).
    #[ts(as = "Vec<OpcaoProposta>")]
    pub opcoes: Json<Vec<OpcaoProposta>>,
    /// A opção que o cliente escolheu no aceite.
    pub aceite_opcao: Option<i16>,
    /// O checklist de início, gravado (nasce no aceite).
    #[ts(as = "Option<Vec<PassoInicio>>")]
    pub inicio: Option<Json<Vec<PassoInicio>>>,
}

/// Mesmo formato da proposta; alias usado nas listas.
pub type PropostaLista = Proposta;

impl Proposta {
    /// A situação como enum.
    pub fn status(&self) -> Resultado<StatusProposta> {
        StatusProposta::de_texto(&self.status)
    }

    /// Só o rascunho se altera; o resto pede revisão.
    pub fn exigir_rascunho(&self) -> Resultado<()> {
        if self.status != StatusProposta::Rascunho.as_str() {
            return Err(Erro::Regra(format!(
                "A proposta {} Rev.{} está \"{}\" e não pode ser alterada. Gere uma nova revisão.",
                self.codigo, self.revisao, self.status
            )));
        }
        Ok(())
    }

    /// Para enviar: ao menos um item, total positivo e (no rascunho) validade não vencida.
    pub fn conferir_envio(&self, itens: i64, hoje: NaiveDate) -> Resultado<()> {
        if itens == 0 {
            return Err(Erro::Regra(
                "Adicione ao menos um item antes de enviar".into(),
            ));
        }
        if self.total <= Decimal::ZERO {
            return Err(Erro::Regra(
                "O total da proposta deve ser maior que zero".into(),
            ));
        }
        if self.status == StatusProposta::Rascunho.as_str()
            && self.validade.is_some_and(|v| v < hoje)
        {
            return Err(Erro::validacao(
                "validade",
                "A validade já passou; ajuste a data",
            ));
        }
        Ok(())
    }

    /// Horas da composição do preço (zero se não há composição).
    pub fn horas_da_composicao(&self) -> Decimal {
        self.composicao
            .as_ref()
            .map(|c| c.0.horas.iter().map(|h| h.horas).sum())
            .unwrap_or_default()
    }
}

/// Um item da proposta (serviço do catálogo, quantidade e preço).
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
pub struct ItemProposta {
    /// Identificador no banco.
    pub id: i64,
    /// Proposta (id).
    pub proposta_id: i64,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Nome do serviço (para mostrar).
    pub servico_nome: Option<String>,
    /// Descrição do item.
    pub descricao: String,
    /// Quantidade.
    #[ts(type = "string")]
    pub qtd: Decimal,
    /// Valor unitário.
    #[ts(type = "string")]
    pub valor_unitario: Decimal,
    /// Quantidade × valor unitário.
    #[ts(type = "string")]
    pub subtotal: Decimal,
    /// Posição na lista.
    pub ordem: i32,
    /// A opção do item (vazio: comum a todas).
    pub opcao: Option<i16>,
}

/// Uma revisão da proposta, para o histórico.
#[derive(Debug, Serialize, FromRow, TS)]
pub struct RevisaoResumo {
    /// Identificador no banco.
    pub id: i64,
    /// Número da revisão.
    pub revisao: i32,
    /// Situação da revisão.
    pub status: String,
    /// Total da revisão.
    #[ts(type = "string")]
    pub total: Decimal,
    /// Por que foi revisada.
    pub motivo_revisao: Option<String>,
    /// Nota da revisão para o cliente.
    pub nota_revisao: Option<String>,
    /// Quando foi enviada.
    pub enviada_em: Option<NaiveDateTime>,
}

/// A proposta com itens, revisões e a composição do preço calculada.
#[derive(Debug, Serialize, TS)]
pub struct PropostaCompleta {
    /// A proposta.
    pub proposta: Proposta,
    /// Os itens.
    pub itens: Vec<ItemProposta>,
    /// As revisões.
    pub revisoes: Vec<RevisaoResumo>,
    /// Ainda é rascunho (pode editar)
    pub editavel: bool,
    /// Soma dos itens (antes do desconto).
    #[ts(type = "string")]
    pub soma_itens: Decimal,
    /// Composição do preço calculada (interna).
    pub preco: Option<Precificacao>,
    /// O total de cada opção (vazio sem opções).
    pub opcoes: Vec<TotalOpcao>,
    /// O checklist de início (proposta aceita): o gravado ou os passos padrão.
    pub inicio: Option<Vec<PassoInicio>>,
}

/// O que a tela manda para editar o rascunho.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosProposta {
    /// Validade da proposta.
    pub validade: Option<NaiveDate>,
    /// Condições de pagamento.
    pub condicoes_pagamento: Option<String>,
    /// Prazo de execução.
    pub prazo_execucao: Option<String>,
    /// Observações livres.
    pub observacoes: Option<String>,
    /// 2.9 — ausentes mantêm o que está.
    pub secoes: Option<Vec<Secao>>,
    /// Parcelas combinadas.
    pub parcelas: Option<Vec<ParcelaProposta>>,
    /// O documento mostra os itens com preço.
    pub mostrar_itens: Option<bool>,
    /// Desconto em reais.
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub desconto: Option<Decimal>,
    /// As opções (duas ou três; lista vazia tira as opções).
    pub opcoes: Option<Vec<OpcaoProposta>>,
}

/// Os dados do rascunho conferidos, para gravar.
pub struct PropostaConferida {
    /// Validade da proposta.
    pub validade: Option<NaiveDate>,
    /// Condições de pagamento.
    pub condicoes_pagamento: Option<String>,
    /// Prazo de execução.
    pub prazo_execucao: Option<String>,
    /// Observações livres.
    pub observacoes: Option<String>,
    /// Seções do documento.
    pub secoes: Option<Vec<Secao>>,
    /// Parcelas combinadas.
    pub parcelas: Option<Vec<ParcelaProposta>>,
    /// Mostra os itens com preço.
    pub mostrar_itens: Option<bool>,
    /// Desconto em reais.
    pub desconto: Option<Decimal>,
    /// As opções.
    pub opcoes: Option<Vec<OpcaoProposta>>,
}

impl DadosProposta {
    /// Seções e parcelas válidas; desconto entre zero e a soma dos itens.
    pub fn conferir(&self, soma_itens: Decimal) -> Resultado<PropostaConferida> {
        if let Some(ds) = self.desconto {
            if ds < Decimal::ZERO || ds > soma_itens {
                return Err(Erro::validacao(
                    "desconto",
                    format!(
                        "Desconto entre zero e a soma dos itens ({})",
                        moeda(soma_itens)
                    ),
                ));
            }
        }
        Ok(PropostaConferida {
            validade: self.validade,
            condicoes_pagamento: opcional(&self.condicoes_pagamento)
                .map(|c| c.chars().take(300).collect()),
            prazo_execucao: opcional(&self.prazo_execucao).map(|c| c.chars().take(200).collect()),
            observacoes: opcional(&self.observacoes),
            secoes: self.secoes.as_deref().map(validar_secoes).transpose()?,
            parcelas: self.parcelas.as_deref().map(validar_parcelas).transpose()?,
            mostrar_itens: self.mostrar_itens,
            desconto: self.desconto.map(arredondar),
            opcoes: self.opcoes.as_deref().map(validar_opcoes).transpose()?,
        })
    }
}

/// O que a tela manda para criar ou editar um item.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(rename = "DadosItemProposta")]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosItem {
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Descrição do item (padrão: a do serviço)
    pub descricao: Option<String>,
    /// Quantidade (padrão: 1)
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub qtd: Option<Decimal>,
    /// Valor unitário (padrão: o preço base do serviço)
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub valor_unitario: Option<Decimal>,
    /// A opção do item (vazio: comum a todas).
    pub opcao: Option<i16>,
}

/// O item conferido: descrição, quantidade, valor unitário e subtotal.
pub struct ItemConferido {
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Descrição do item.
    pub descricao: String,
    /// Quantidade.
    pub qtd: Decimal,
    /// Valor unitário.
    pub valor_unitario: Decimal,
    /// Quantidade × valor unitário.
    pub subtotal: Decimal,
    /// A opção do item.
    pub opcao: Option<i16>,
}

/// O que o item usa do serviço do catálogo: nome, descrição padrão e preço base.
pub struct ServicoDoItem {
    /// Nome do serviço.
    pub nome: String,
    /// Texto padrão do item na proposta.
    pub descricao_padrao: Option<String>,
    /// Preço base.
    pub preco_base: Decimal,
}

impl DadosItem {
    /// O serviço é obrigatório; descrição e valor vêm do serviço se não vierem; quantidade
    /// positiva e valor não negativo.
    pub fn conferir(&self, servico: Option<&ServicoDoItem>) -> Resultado<ItemConferido> {
        let (Some(_), Some(s)) = (self.servico_id, servico) else {
            return Err(Erro::validacao(
                "servico_id",
                "Escolha o serviço do catálogo para o item (Configurações → Catálogo de serviços)",
            ));
        };
        let descricao = match opcional(&self.descricao) {
            Some(t) => t,
            None => s.descricao_padrao.clone().unwrap_or_else(|| s.nome.clone()),
        };
        let descricao = obrigatorio("descricao", "Descrição", &descricao)?;
        let qtd = self.qtd.unwrap_or(Decimal::ONE);
        if qtd <= Decimal::ZERO {
            return Err(Erro::validacao("qtd", "Quantidade deve ser maior que zero"));
        }
        let valor = self.valor_unitario.unwrap_or(s.preco_base);
        if valor < Decimal::ZERO {
            return Err(Erro::validacao(
                "valor_unitario",
                "Valor não pode ser negativo",
            ));
        }
        Ok(ItemConferido {
            servico_id: self.servico_id,
            descricao,
            qtd,
            valor_unitario: valor,
            subtotal: arredondar(qtd * valor),
            opcao: self.opcao,
        })
    }
}

/// Filtro da lista de propostas.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct FiltroProposta {
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Oportunidade (id).
    pub oportunidade_id: Option<i64>,
    /// Só as propostas nesta situação.
    pub status: Option<StatusProposta>,
    /// Busca no título, código ou cliente.
    pub texto: Option<String>,
    /// Máximo de linhas.
    pub limite: Option<i64>,
}

/// De onde veio o pedido.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct Demanda {
    /// Como o pedido chegou.
    pub canal: Option<String>,
    /// Quando o pedido chegou.
    pub data: Option<NaiveDate>,
    /// O que o cliente pediu.
    pub resumo: Option<String>,
}

/// Modelo de documento de proposta (seções e condições), por serviço ou padrão.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Default, TS)]
#[serde(default)]
pub struct ModeloProposta {
    /// Identificador no banco.
    pub id: i64,
    /// Nome do modelo.
    pub nome: String,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Nome do serviço (para mostrar).
    pub servico_nome: Option<String>,
    /// Seções do documento.
    #[ts(as = "Vec<Secao>")]
    pub secoes: Json<Vec<Secao>>,
    /// Parcelas combinadas.
    #[ts(as = "Vec<ParcelaProposta>")]
    pub parcelas: Json<Vec<ParcelaProposta>>,
    /// Condições de pagamento.
    pub condicoes_pagamento: Option<String>,
    /// Prazo de execução.
    pub prazo_execucao: Option<String>,
    /// Observações livres.
    pub observacoes: Option<String>,
    /// É o modelo padrão (quando o serviço não tem modelo próprio)
    pub padrao: bool,
}

/// O que a tela manda para criar ou editar um modelo de proposta.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(rename = "DadosModeloProposta")]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosModelo {
    /// Nome do modelo.
    #[ts(optional = nullable, as = "Option<String>")]
    pub nome: String,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Seções do documento.
    #[ts(optional = nullable, as = "Option<Vec<Secao>>")]
    pub secoes: Vec<Secao>,
    /// Parcelas combinadas.
    #[ts(optional = nullable, as = "Option<Vec<ParcelaProposta>>")]
    pub parcelas: Vec<ParcelaProposta>,
    /// Condições de pagamento.
    pub condicoes_pagamento: Option<String>,
    /// Prazo de execução.
    pub prazo_execucao: Option<String>,
    /// Observações livres.
    pub observacoes: Option<String>,
    /// É o modelo padrão.
    #[ts(optional = nullable, as = "Option<bool>")]
    pub padrao: bool,
}

/// O modelo conferido, para gravar.
pub struct ModeloConferido {
    /// Nome do modelo.
    pub nome: String,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Seções do documento.
    pub secoes: Vec<Secao>,
    /// Parcelas combinadas.
    pub parcelas: Vec<ParcelaProposta>,
    /// Condições de pagamento.
    pub condicoes_pagamento: Option<String>,
    /// Prazo de execução.
    pub prazo_execucao: Option<String>,
    /// Observações livres.
    pub observacoes: Option<String>,
    /// É o modelo padrão.
    pub padrao: bool,
}

impl DadosModelo {
    /// Nome obrigatório (até 120 letras), seções e parcelas válidas.
    pub fn conferir(&self) -> Resultado<ModeloConferido> {
        Ok(ModeloConferido {
            nome: obrigatorio("nome", "Nome do modelo", &self.nome)?
                .chars()
                .take(120)
                .collect(),
            servico_id: self.servico_id,
            secoes: validar_secoes(&self.secoes)?,
            parcelas: validar_parcelas(&self.parcelas)?,
            condicoes_pagamento: opcional(&self.condicoes_pagamento)
                .map(|c| c.chars().take(300).collect()),
            prazo_execucao: opcional(&self.prazo_execucao).map(|c| c.chars().take(200).collect()),
            observacoes: opcional(&self.observacoes),
            padrao: self.padrao,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn formata_moeda_brasileira() {
        assert_eq!(moeda(dec!(1234567.5)), "R$ 1.234.567,50");
        assert_eq!(moeda(dec!(0)), "R$ 0,00");
        assert_eq!(moeda(dec!(-12.345)), "-R$ 12,35");
        assert_eq!(moeda(dec!(999)), "R$ 999,00");
    }

    #[test]
    fn transicoes_de_proposta() {
        use StatusProposta::*;
        assert!(Rascunho.pode_ir_para(Enviada));
        assert!(!Rascunho.pode_ir_para(Aceita));
        assert!(Enviada.pode_ir_para(Aceita));
        assert!(!Aceita.pode_ir_para(Substituida));
        assert!(!Substituida.pode_ir_para(Enviada));
    }

    #[test]
    fn parcelas_em_percentual_fecham_o_total() {
        let l = vec![
            ParcelaProposta {
                descricao: "Aceite".into(),
                percentual: Some(dec!(33.33)),
                ..Default::default()
            },
            ParcelaProposta {
                descricao: "Entrega".into(),
                percentual: Some(dec!(66.67)),
                ..Default::default()
            },
        ];
        let v = parcelas_em_valores(&validar_parcelas(&l).unwrap(), dec!(1000.01));
        assert_eq!(v.iter().map(|x| x.1).sum::<Decimal>(), dec!(1000.01));
        let mais = vec![ParcelaProposta {
            descricao: "x".into(),
            percentual: Some(dec!(101)),
            ..Default::default()
        }];
        assert!(validar_parcelas(&mais).is_err());
    }

    #[test]
    fn item_pega_descricao_e_preco_do_servico() {
        let s = ServicoDoItem {
            nome: "Laudo".into(),
            descricao_padrao: None,
            preco_base: dec!(250),
        };
        let d = DadosItem {
            servico_id: Some(1),
            qtd: Some(dec!(2)),
            ..Default::default()
        };
        let i = d.conferir(Some(&s)).unwrap();
        assert_eq!((i.descricao.as_str(), i.subtotal), ("Laudo", dec!(500)));
        assert!(DadosItem::default().conferir(None).is_err());
        let neg = DadosItem {
            servico_id: Some(1),
            qtd: Some(dec!(0)),
            ..Default::default()
        };
        assert!(neg.conferir(Some(&s)).is_err());
    }
}
