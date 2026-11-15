//! Modelo da carteira: o item vendido (o quê, de quem, quando foi entregue, quando vence), a
//! situação dele, o filtro da tela e os números.

use chrono::{Months, NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Estado;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

enum_texto!(
    /// Situação do item da carteira.
    SituacaoItem {
        AEntregar => "a_entregar",
        Entregue => "entregue",
        Renovacao => "renovacao",
        Renovado => "renovado",
        NaoRenova => "nao_renova",
    }
);

impl SituacaoItem {
    /// O nome para a tela.
    pub fn rotulo(&self) -> &'static str {
        match self {
            SituacaoItem::AEntregar => "A entregar",
            SituacaoItem::Entregue => "Entregue",
            SituacaoItem::Renovacao => "Em renovação",
            SituacaoItem::Renovado => "Renovado",
            SituacaoItem::NaoRenova => "Não renova",
        }
    }
}

/// O caminho do item: vendido → entregue → (renovação aberta → renovado) ou não renova.
/// Renovação perdida volta para "entregue" (pode abrir outra) e "não renova" pode ser desfeito.
impl Estado for SituacaoItem {
    fn pode_ir_para(&self, para: Self) -> bool {
        use SituacaoItem::*;
        matches!(
            (*self, para),
            (AEntregar, Entregue)
                | (Entregue, AEntregar)
                | (Entregue, Renovacao)
                | (Entregue, NaoRenova)
                | (Renovacao, Renovado)
                | (Renovacao, Entregue)
                | (Renovacao, NaoRenova)
                | (NaoRenova, Entregue)
        )
    }
}

/// Um item da carteira: um serviço vendido a um cliente.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct ItemCarteira {
    /// Identificador no banco.
    pub id: i64,
    /// Empresa (id).
    pub empresa_id: i64,
    /// Nome da empresa.
    pub empresa_nome: String,
    /// A venda (oportunidade ganha).
    pub oportunidade_id: i64,
    /// Código da venda.
    pub oportunidade_codigo: String,
    /// Proposta aceita (id).
    pub proposta_id: Option<i64>,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Nome do serviço.
    pub servico_nome: Option<String>,
    /// O que foi vendido.
    pub descricao: String,
    /// Valor vendido.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// Serviço recorrente (PMOC, manutenção…).
    pub recorrente: bool,
    /// Quanto o contrato recorrente rende por mês.
    #[ts(type = "string | null")]
    pub valor_mensal: Option<Decimal>,
    /// Meses de validade (laudo anual = 12).
    pub validade_meses: Option<i32>,
    /// Quando foi entregue.
    pub entregue_em: Option<NaiveDate>,
    /// Quando vence (renovação).
    pub vence_em: Option<NaiveDate>,
    /// Situação.
    #[ts(as = "SituacaoItem")]
    pub situacao: String,
    /// Oportunidade de renovação (id).
    pub renovacao_id: Option<i64>,
    /// Código da oportunidade de renovação.
    pub renovacao_codigo: Option<String>,
    /// Estágio da oportunidade de renovação.
    pub renovacao_estagio: Option<String>,
    /// Por que não renova.
    pub motivo: Option<String>,
    /// Nota do cliente (0 a 10).
    pub avaliacao: Option<i16>,
    /// O que o cliente disse.
    pub avaliacao_obs: Option<String>,
    /// Quando avaliou.
    pub avaliada_em: Option<NaiveDateTime>,
    /// O cliente autorizou usar o que disse como depoimento (ADR 0036).
    pub depoimento_autorizado: bool,
    /// Quando o pedido de indicação foi feito.
    pub indicacao_pedida_em: Option<NaiveDateTime>,
    /// Quando entrou na carteira.
    pub criado_em: NaiveDateTime,
    /// Arquivado em (nada é apagado).
    pub arquivado_em: Option<NaiveDateTime>,
}

impl ItemCarteira {
    /// A situação como enum.
    pub fn situacao(&self) -> Resultado<SituacaoItem> {
        SituacaoItem::de_texto(&self.situacao)
    }
}

/// O vencimento: a entrega mais a validade (sem validade, não vence).
pub fn vencimento(entregue_em: NaiveDate, validade_meses: Option<i32>) -> Option<NaiveDate> {
    let m = u32::try_from(validade_meses?).ok().filter(|m| *m > 0)?;
    entregue_em.checked_add_months(Months::new(m))
}

/// O que a tela manda para editar um item.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosItemCarteira {
    /// O que foi vendido.
    pub descricao: Option<String>,
    /// Serviço recorrente.
    pub recorrente: Option<bool>,
    /// Quanto o contrato recorrente rende por mês.
    #[ts(type = "string | null")]
    pub valor_mensal: Option<Decimal>,
    /// Meses de validade.
    pub validade_meses: Option<i32>,
    /// Quando foi entregue.
    pub entregue_em: Option<NaiveDate>,
    /// Quando vence (vazio: a entrega mais a validade).
    pub vence_em: Option<NaiveDate>,
}

impl DadosItemCarteira {
    /// Confere: validade de 1 a 120 meses, valor mensal não negativo, vencimento depois da entrega.
    pub fn conferir(&self) -> Resultado<()> {
        if let Some(v) = self.validade_meses {
            if !(1..=120).contains(&v) {
                return Err(Erro::validacao(
                    "validade_meses",
                    "Validade de 1 a 120 meses (vazio = não vence)",
                ));
            }
        }
        if self.valor_mensal.is_some_and(|v| v < Decimal::ZERO) {
            return Err(Erro::validacao(
                "valor_mensal",
                "O valor mensal não pode ser negativo",
            ));
        }
        if let (Some(e), Some(v)) = (self.entregue_em, self.vence_em) {
            if v <= e {
                return Err(Erro::validacao(
                    "vence_em",
                    "O vencimento tem de ser depois da entrega",
                ));
            }
        }
        Ok(())
    }
}

/// Filtro da carteira.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct FiltroCarteira {
    /// "a_entregar", "vencendo", "vencidos", "renovacao", "pos_entrega", "nao_renova", "renovados"
    /// ou vazio (todos os ativos).
    pub visao: Option<String>,
    /// Janela de "vencendo" em dias (padrão 90).
    pub dias: Option<i64>,
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Busca no nome da empresa ou na descrição.
    pub texto: Option<String>,
    /// Só estes itens (a seleção).
    pub ids: Option<Vec<i64>>,
    /// Mostra os arquivados.
    #[ts(optional = nullable, as = "Option<bool>")]
    pub incluir_arquivados: bool,
}

/// Os números da carteira.
#[derive(Debug, Clone, Serialize, Default, TS, FromRow)]
pub struct ResumoCarteira {
    /// Clientes com algo vendido.
    pub clientes: i64,
    /// Itens ainda não entregues.
    pub a_entregar: i64,
    /// Vencem nos próximos 90 dias (entregues, sem renovação aberta).
    pub vencendo: i64,
    /// Valor do que vence nos próximos 90 dias.
    #[ts(type = "string")]
    pub valor_vencendo: Decimal,
    /// Já venceram e ninguém tratou.
    pub vencidos: i64,
    /// Valor do que venceu sem tratar.
    #[ts(type = "string")]
    pub valor_vencidos: Decimal,
    /// Renovações abertas no funil.
    pub em_renovacao: i64,
    /// Receita recorrente por mês (contratos ativos).
    #[ts(type = "string")]
    pub recorrente_mensal: Decimal,
    /// Renovável nos próximos 12 meses (valor).
    #[ts(type = "string")]
    pub renovavel_12m: Decimal,
    /// Itens que venceram nos últimos 12 meses.
    pub venceram_12m: i64,
    /// Destes, os renovados.
    pub renovados_12m: i64,
    /// Entregues esperando avaliação e pedido de indicação.
    pub pos_entrega: i64,
    /// Nota média dos clientes (0 a 10).
    pub nota_media: Option<f64>,
    /// Quantas avaliações.
    pub avaliacoes: i64,
    /// Notas 9 e 10 (recomendam).
    pub promotores: i64,
    /// Notas de 0 a 6.
    pub detratores: i64,
    /// % de promotores − % de detratores (de −100 a 100), com ao menos uma avaliação.
    pub nps: Option<i32>,
}

/// Um depoimento autorizado (o que o cliente disse na avaliação).
#[derive(Debug, Clone, Serialize, TS, FromRow)]
pub struct Depoimento {
    /// Item da carteira (id).
    pub item_id: i64,
    /// Empresa.
    pub empresa_nome: String,
    /// O serviço.
    pub descricao: String,
    /// Nota (0 a 10).
    pub nota: i16,
    /// O que disse.
    pub texto: String,
    /// Quando.
    pub em: NaiveDateTime,
}

/// Uma oferta para quem já é cliente: serviço relacionado ao que ele comprou e que ainda não tem.
#[derive(Debug, Clone, Serialize, TS, FromRow)]
pub struct OfertaRelacionada {
    /// Empresa (id).
    pub empresa_id: i64,
    /// Nome da empresa.
    pub empresa_nome: String,
    /// Serviço a oferecer (id).
    pub servico_id: i64,
    /// Nome do serviço a oferecer.
    pub servico_nome: String,
    /// O que ela comprou que puxa este serviço.
    pub porque: String,
    /// Preço de tabela do serviço.
    #[ts(type = "string")]
    pub preco_base: Decimal,
}

#[cfg(test)]
mod testes {
    use super::*;

    fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, dia).unwrap()
    }

    #[test]
    fn vence_pela_validade_e_o_caminho_do_item() {
        assert_eq!(vencimento(d(2026, 1, 31), Some(12)), Some(d(2027, 1, 31)));
        assert_eq!(vencimento(d(2026, 1, 31), Some(1)), Some(d(2026, 2, 28)));
        assert_eq!(vencimento(d(2026, 1, 31), None), None);
        assert_eq!(vencimento(d(2026, 1, 31), Some(0)), None);
        use SituacaoItem::*;
        assert!(AEntregar.conferir(Entregue).is_ok());
        assert!(AEntregar.conferir(Renovacao).is_err());
        assert!(Renovacao.conferir(Renovado).is_ok());
        assert!(Renovado.conferir(Entregue).is_err());
        let ruim = DadosItemCarteira {
            entregue_em: Some(d(2026, 5, 1)),
            vence_em: Some(d(2026, 4, 1)),
            ..Default::default()
        };
        assert!(ruim.conferir().is_err());
        assert!(DadosItemCarteira {
            validade_meses: Some(0),
            ..Default::default()
        }
        .conferir()
        .is_err());
    }
}
