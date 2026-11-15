//! A conta do orçamento (sem banco, testável sozinho).
//!
//! - **Custo de uma unidade** do item: soma da composição (quantidade × custo congelado de cada
//!   linha, no centavo).
//! - **Preço sugerido**: custo ÷ (1 − (impostos + margem) ÷ 100). Ex.: custo 700, impostos 6 % e
//!   margem 30 % → 700 ÷ 0,64 = 1.093,75. Assim, do preço, 6 % vão para o imposto, 30 % ficam de
//!   lucro e o resto paga o custo.
//! - **Preço mínimo**: custo ÷ (1 − impostos ÷ 100) — abaixo dele, o serviço dá prejuízo.
//! - O preço do item é o que você escolheu ou, se vazio, o sugerido.
//! - Na opção: custo, preço, imposto (preço × impostos %), lucro (preço − imposto − custo) e a
//!   margem de verdade (lucro ÷ preço).

use crate::modelo::{DadosOrcamento, ItemOrcamento, OpcaoOrcamento};
use eng_erp_catalogo::servico::centavos;
use eng_erp_catalogo::servico::modelo::TipoItemCusto;
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// A conta de um item.
#[derive(Debug, Clone, Serialize, PartialEq, TS)]
pub struct TotaisItem {
    /// Custo de uma unidade (pela composição).
    #[ts(type = "string")]
    pub custo_unitario: Decimal,
    /// Preço sugerido de uma unidade (margem e impostos do orçamento).
    #[ts(type = "string")]
    pub preco_sugerido: Decimal,
    /// Preço mínimo de uma unidade (só paga custo e impostos).
    #[ts(type = "string")]
    pub preco_minimo: Decimal,
    /// Preço de uma unidade que vale (o escolhido ou o sugerido).
    #[ts(type = "string")]
    pub preco_unitario: Decimal,
    /// Custo do item (custo unitário × quantidade).
    #[ts(type = "string")]
    pub custo_total: Decimal,
    /// Preço do item (preço unitário × quantidade).
    #[ts(type = "string")]
    pub preco_total: Decimal,
    /// O preço escolhido está abaixo do mínimo (dá prejuízo).
    pub abaixo_do_minimo: bool,
}

/// A conta de uma opção.
#[derive(Debug, Clone, Serialize, PartialEq, TS)]
pub struct TotaisOpcao {
    /// A conta de cada item, na ordem.
    pub itens: Vec<TotaisItem>,
    /// Custo da opção.
    #[ts(type = "string")]
    pub custo: Decimal,
    /// Preço da opção (o que o cliente paga).
    #[ts(type = "string")]
    pub preco: Decimal,
    /// Imposto sobre o preço.
    #[ts(type = "string")]
    pub impostos: Decimal,
    /// Lucro: preço − imposto − custo.
    #[ts(type = "string")]
    pub lucro: Decimal,
    /// Lucro ÷ preço, em % (vazio sem preço).
    #[ts(type = "string | null")]
    pub margem_percentual: Option<Decimal>,
    /// Horas de trabalho da opção.
    #[ts(type = "string")]
    pub horas: Decimal,
    /// O que merece atenção (item abaixo do mínimo, item sem custo, ART sem taxa…).
    pub avisos: Vec<String>,
}

const CEM: Decimal = Decimal::ONE_HUNDRED;

/// Custo de uma unidade do item: a soma da composição.
pub fn custo_unitario(i: &ItemOrcamento) -> Decimal {
    i.composicao
        .iter()
        .map(|l| centavos(l.quantidade * l.custo_unitario.unwrap_or_default()))
        .sum()
}

/// Preço que paga o custo, os impostos e a margem: custo ÷ (1 − (impostos + margem) ÷ 100).
/// Com impostos + margem em 100 % ou mais, devolve o próprio custo (a conferência do orçamento não
/// deixa chegar aqui).
pub fn preco_sugerido(custo: Decimal, impostos: Decimal, margem: Decimal) -> Decimal {
    let resto = Decimal::ONE - (impostos + margem) / CEM;
    if resto <= Decimal::ZERO {
        return custo;
    }
    centavos(custo / resto)
}

/// A conta de um item com os percentuais do orçamento.
pub fn totais_item(i: &ItemOrcamento, impostos: Decimal, margem: Decimal) -> TotaisItem {
    let custo = custo_unitario(i);
    let sugerido = preco_sugerido(custo, impostos, margem);
    let minimo = preco_sugerido(custo, impostos, Decimal::ZERO);
    let preco = i.preco_unitario.unwrap_or(sugerido);
    TotaisItem {
        custo_unitario: custo,
        preco_sugerido: sugerido,
        preco_minimo: minimo,
        preco_unitario: preco,
        custo_total: centavos(custo * i.quantidade),
        preco_total: centavos(preco * i.quantidade),
        abaixo_do_minimo: preco < minimo,
    }
}

/// A conta de uma opção com os percentuais do orçamento.
pub fn totais_opcao(o: &OpcaoOrcamento, impostos: Decimal, margem: Decimal) -> TotaisOpcao {
    let itens: Vec<TotaisItem> = o
        .itens
        .iter()
        .map(|i| totais_item(i, impostos, margem))
        .collect();
    let custo: Decimal = itens.iter().map(|t| t.custo_total).sum();
    let preco: Decimal = itens.iter().map(|t| t.preco_total).sum();
    let imposto = centavos(preco * impostos / CEM);
    let lucro = preco - imposto - custo;
    let mut avisos = Vec::new();
    for (i, t) in o.itens.iter().zip(&itens) {
        if t.abaixo_do_minimo {
            avisos.push(format!(
                "{}: o preço está abaixo do mínimo e dá prejuízo",
                i.descricao
            ));
        }
        if i.composicao.is_empty() {
            avisos.push(format!(
                "{}: sem composição de custo (a margem fica irreal)",
                i.descricao
            ));
        }
        if i.exige_art && !i.composicao.iter().any(|l| l.tipo == TipoItemCusto::Art) {
            avisos.push(format!(
                "{}: exige ART, mas o custo não tem a taxa",
                i.descricao
            ));
        }
    }
    let horas = o
        .itens
        .iter()
        .flat_map(|i| i.composicao.iter().map(move |l| (i.quantidade, l)))
        .filter(|(_, l)| l.tipo == TipoItemCusto::Hora)
        .map(|(q, l)| q * l.quantidade)
        .sum();
    TotaisOpcao {
        itens,
        custo,
        preco,
        impostos: imposto,
        lucro,
        margem_percentual: (preco > Decimal::ZERO).then(|| centavos(lucro / preco * CEM)),
        horas,
        avisos,
    }
}

/// A conta de todas as opções do orçamento.
pub fn totais(d: &DadosOrcamento) -> Vec<TotaisOpcao> {
    d.opcoes
        .iter()
        .map(|o| totais_opcao(o, d.impostos_percentual, d.margem_percentual))
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use eng_erp_catalogo::servico::modelo::ItemComposicao;
    use rust_decimal_macros::dec;

    /// Um laudo: 6 h a 110, 40 km a 1,35 e a ART de 99,64 → custo 813,64.
    fn laudo() -> ItemOrcamento {
        let linha = |tipo, q, c| ItemComposicao {
            tipo,
            descricao: "x".into(),
            quantidade: q,
            custo_unitario: Some(c),
            ..Default::default()
        };
        ItemOrcamento {
            descricao: "Laudo".into(),
            quantidade: dec!(2),
            exige_art: true,
            composicao: vec![
                linha(TipoItemCusto::Hora, dec!(6), dec!(110)),
                linha(TipoItemCusto::Deslocamento, dec!(40), dec!(1.35)),
                linha(TipoItemCusto::Art, dec!(1), dec!(99.64)),
            ],
            ..Default::default()
        }
    }

    #[test]
    fn preco_sugerido_paga_custo_impostos_e_margem() {
        assert_eq!(preco_sugerido(dec!(700), dec!(6), dec!(30)), dec!(1093.75));
        // conferência: 1093,75 − 6 % (65,63) − 700 = 328,12 ≈ 30 %
        assert_eq!(preco_sugerido(dec!(700), dec!(6), dec!(0)), dec!(744.68));
        assert_eq!(
            preco_sugerido(dec!(700), dec!(60), dec!(40)),
            dec!(700),
            "sem divisão por zero"
        );
    }

    #[test]
    fn item_pelo_sugerido_ou_pelo_preco_escolhido() {
        let mut i = laudo();
        let t = totais_item(&i, dec!(6), dec!(30));
        assert_eq!(t.custo_unitario, dec!(813.64));
        assert_eq!(t.preco_sugerido, dec!(1271.31)); // 813,64 ÷ 0,64
        assert_eq!(t.preco_total, dec!(2542.62));
        assert!(!t.abaixo_do_minimo);
        i.preco_unitario = Some(dec!(800));
        let t = totais_item(&i, dec!(6), dec!(30));
        assert_eq!(t.preco_minimo, dec!(865.57)); // 813,64 ÷ 0,94
        assert!(t.abaixo_do_minimo);
    }

    #[test]
    fn opcao_com_imposto_lucro_margem_horas_e_avisos() {
        let mut i = laudo();
        i.preco_unitario = Some(dec!(1500));
        let o = OpcaoOrcamento {
            itens: vec![
                i,
                ItemOrcamento {
                    descricao: "Extra".into(),
                    quantidade: dec!(1),
                    preco_unitario: Some(dec!(100)),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let t = totais_opcao(&o, dec!(6), dec!(30));
        assert_eq!(t.preco, dec!(3100)); // 2 × 1500 + 100
        assert_eq!(t.custo, dec!(1627.28));
        assert_eq!(t.impostos, dec!(186)); // 6 % de 3100
        assert_eq!(t.lucro, dec!(1286.72));
        assert_eq!(t.margem_percentual, Some(dec!(41.51)));
        assert_eq!(t.horas, dec!(12)); // 2 laudos × 6 h
        assert_eq!(
            t.avisos,
            ["Extra: sem composição de custo (a margem fica irreal)"]
        );
    }
}
