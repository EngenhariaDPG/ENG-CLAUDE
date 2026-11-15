//! Números por canal (ADR 0036): de onde vêm as vendas — prospecção ativa, quem procura (inbound),
//! indicação e parceiros, licitações e a carteira (renovação, cliente antigo, recorrente). Para cada
//! canal: contatos, oportunidades, propostas, vendas, valor, ticket médio, conversão, dias até
//! fechar e, no inbound, o custo dos anúncios e o custo por venda.

pub mod repositorio;

use chrono::Duration;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::{self, Db};
use repositorio::{LinhaCanal, NumerosCanais};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Os canais, na ordem da tela: (código, nome).
pub const CANAIS: [(&str, &str); 6] = [
    ("ativa", "Prospecção ativa"),
    ("inbound", "Quem procura (inbound)"),
    ("indicacao", "Indicação e parceiros"),
    ("licitacao", "Licitações"),
    ("carteira", "Carteira (renovação, cliente antigo)"),
    ("outro", "Outro"),
];

/// O canal de uma origem comercial da oportunidade.
pub fn canal_da_origem(origem: Option<&str>) -> &'static str {
    match origem.unwrap_or("outro") {
        "campanha" => "ativa",
        "procura" => "inbound",
        "indicacao" | "parceiro" => "indicacao",
        "licitacao" => "licitacao",
        "cliente_antigo" | "renovacao" | "recorrente" => "carteira",
        _ => "outro",
    }
}

/// Os números de um canal no período.
#[derive(Debug, Clone, Serialize, TS, PartialEq, Default)]
#[ts(rename = "NumerosCanalVenda")]
pub struct NumerosCanal {
    /// Código do canal.
    pub canal: String,
    /// Nome para a tela.
    pub rotulo: String,
    /// Contatos: leads contatados (ativa), contatos que chegaram (inbound) ou oportunidades (os
    /// outros canais).
    pub contatos: i64,
    /// Oportunidades criadas.
    pub oportunidades: i64,
    /// Oportunidades com proposta enviada.
    pub propostas: i64,
    /// Vendas (ganhas).
    pub ganhas: i64,
    /// Perdidas.
    pub perdidas: i64,
    /// Valor vendido.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// Ticket médio.
    #[ts(type = "string | null")]
    pub ticket_medio: Option<Decimal>,
    /// Ganhas ÷ (ganhas + perdidas), em %.
    pub conversao_pct: Option<f64>,
    /// Média de dias da oportunidade criada ao ganho.
    pub dias_para_fechar: Option<f64>,
    /// Custo do canal no período (anúncios; só no inbound).
    #[ts(type = "string | null")]
    pub custo: Option<Decimal>,
    /// Custo ÷ vendas.
    #[ts(type = "string | null")]
    pub custo_por_venda: Option<Decimal>,
    /// Parte do valor vendido no período, em %.
    pub participacao_pct: f64,
    /// Quanto da meta do mês que falta sai deste canal, pela participação (revisão da semana).
    #[ts(type = "string | null")]
    pub meta_mes: Option<Decimal>,
}

/// Junta as linhas do funil com os contatos e o custo; canais sem nada ficam de fora (menos os
/// quatro canais principais, que aparecem sempre).
pub fn montar(
    linhas: &[LinhaCanal],
    leads_contatados: i64,
    entradas: i64,
    custo_inbound: Decimal,
) -> Vec<NumerosCanal> {
    let total: Decimal = linhas.iter().map(|l| l.valor).sum();
    CANAIS
        .iter()
        .filter_map(|(canal, rotulo)| {
            let l = linhas
                .iter()
                .find(|l| l.canal == *canal)
                .cloned()
                .unwrap_or_default();
            let contatos = match *canal {
                "ativa" => leads_contatados,
                "inbound" => entradas,
                _ => l.oportunidades,
            };
            let custo =
                (*canal == "inbound" && custo_inbound > Decimal::ZERO).then_some(custo_inbound);
            let vazio = contatos == 0 && l.oportunidades == 0 && l.ganhas == 0 && l.perdidas == 0;
            if vazio && matches!(*canal, "carteira" | "outro") {
                return None;
            }
            let fechadas = l.ganhas + l.perdidas;
            Some(NumerosCanal {
                canal: canal.to_string(),
                rotulo: rotulo.to_string(),
                contatos,
                oportunidades: l.oportunidades,
                propostas: l.propostas,
                ganhas: l.ganhas,
                perdidas: l.perdidas,
                valor: l.valor,
                ticket_medio: (l.ganhas > 0)
                    .then(|| (l.valor / Decimal::from(l.ganhas)).round_dp(2)),
                conversao_pct: (fechadas > 0)
                    .then(|| (l.ganhas as f64 * 1000.0 / fechadas as f64).round() / 10.0),
                dias_para_fechar: l.dias.map(|d| (d * 10.0).round() / 10.0),
                custo,
                custo_por_venda: custo
                    .filter(|_| l.ganhas > 0)
                    .map(|c| (c / Decimal::from(l.ganhas)).round_dp(2)),
                participacao_pct: if total > Decimal::ZERO {
                    ((l.valor * Decimal::from(1000) / total)
                        .to_f64()
                        .unwrap_or(0.0))
                    .round()
                        / 10.0
                } else {
                    0.0
                },
                meta_mes: None,
            })
        })
        .collect()
}

/// Reparte o que falta da meta do mês pelos canais, pela participação no vendido.
pub fn repartir_meta(canais: &mut [NumerosCanal], falta: Decimal) {
    if falta <= Decimal::ZERO {
        return;
    }
    for c in canais.iter_mut() {
        if c.participacao_pct > 0.0 {
            let parte = Decimal::try_from(c.participacao_pct / 100.0).unwrap_or_default();
            c.meta_mes = Some((falta * parte).round_dp(2));
        }
    }
}

/// Os números por canal nos últimos `dias` dias (7 a 730).
pub async fn por_canal(db: &Db, dias: i64) -> Resultado<Vec<NumerosCanal>> {
    let desde = db::hoje() - Duration::days(dias.clamp(7, 730));
    let linhas = NumerosCanais::funil(db, desde).await?;
    let leads = NumerosCanais::leads_contatados(db, desde).await?;
    let entradas = NumerosCanais::entradas(db, desde).await?;
    let custo = NumerosCanais::custo_inbound(db, desde).await?;
    Ok(montar(&linhas, leads, entradas, custo))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn l(canal: &str, ganhas: i64, perdidas: i64, valor: i64) -> LinhaCanal {
        LinhaCanal {
            canal: canal.into(),
            oportunidades: ganhas + perdidas + 1,
            propostas: ganhas + perdidas,
            ganhas,
            perdidas,
            valor: Decimal::from(valor),
            dias: Some(21.33),
        }
    }

    #[test]
    fn canal_de_cada_origem() {
        assert_eq!(canal_da_origem(Some("campanha")), "ativa");
        assert_eq!(canal_da_origem(Some("parceiro")), "indicacao");
        assert_eq!(canal_da_origem(Some("renovacao")), "carteira");
        assert_eq!(canal_da_origem(None), "outro");
    }

    #[test]
    fn numeros_por_canal() {
        let linhas = [
            l("ativa", 1, 3, 3000),
            l("inbound", 2, 0, 6000),
            l("indicacao", 1, 0, 3000),
        ];
        let mut c = montar(&linhas, 40, 12, Decimal::from(900));
        assert_eq!(
            c.len(),
            4,
            "carteira e outro vazios ficam de fora; licitação aparece"
        );
        let ativa = &c[0];
        assert_eq!(
            (ativa.contatos, ativa.conversao_pct, ativa.custo),
            (40, Some(25.0), None)
        );
        let inbound = &c[1];
        assert_eq!(inbound.contatos, 12);
        assert_eq!(inbound.ticket_medio, Some(Decimal::from(3000)));
        assert_eq!(inbound.custo_por_venda, Some(Decimal::from(450)));
        assert_eq!(inbound.participacao_pct, 50.0);
        assert_eq!(inbound.dias_para_fechar, Some(21.3));
        assert_eq!(c[3].canal, "licitacao");
        repartir_meta(&mut c, Decimal::from(10000));
        assert_eq!(c[1].meta_mes, Some(Decimal::from(5000)));
        assert_eq!(c[3].meta_mes, None);
    }
}
