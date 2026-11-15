//! As retenções de uma nota (Financeiro 1.1): com as regras que valem na competência, calcula o que
//! o cliente retém de cada uma que se aplica ao serviço (ISS, INSS, IR, PIS/COFINS/CSLL). Retenção
//! até o mínimo é dispensada; a que não vale para o Simples não se aplica quando a empresa está nele.
//! Sem banco.

use super::modelo::vigente;
use crate::modelo::dinheiro;
use crate::repositorio::fiscal::Retencao;
use chrono::NaiveDate;
use eng_plataforma::dinheiro::reais;
use rust_decimal::Decimal;
use serde::Serialize;
use std::collections::BTreeMap;
use ts_rs::TS;

/// Uma retenção calculada.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct RetencaoCalculada {
    /// `iss`, `inss`, `irrf` ou `pcc`.
    pub codigo: String,
    /// O nome.
    pub nome: String,
    /// A alíquota.
    #[ts(type = "string")]
    pub aliquota: Decimal,
    /// O valor retido (zero se dispensada ou se não se aplica).
    #[ts(type = "string")]
    pub valor: Decimal,
    /// Por que ficou zero, se ficou.
    pub nota: Option<String>,
}

/// O resultado do cálculo.
#[derive(Debug, Clone, Serialize, TS, PartialEq, Default)]
pub struct Retencoes {
    /// Cada retenção pedida.
    pub itens: Vec<RetencaoCalculada>,
    /// A soma.
    #[ts(type = "string")]
    pub total: Decimal,
    /// O detalhe para gravar no título (`{"iss": "25.00"}`), só as que têm valor.
    #[ts(type = "Record<string, string>")]
    pub detalhe: BTreeMap<String, Decimal>,
}

/// Calcula as retenções `quais` sobre `valor`, com as regras que valem em `dia`. `simples`: a
/// empresa está no Simples naquele mês.
pub fn calcular(
    valor: Decimal,
    regras: &[Retencao],
    dia: NaiveDate,
    quais: &[String],
    simples: bool,
) -> Retencoes {
    let mut r = Retencoes::default();
    let valendo = vigente(regras, dia);
    for codigo in quais {
        let Some(regra) = valendo.iter().find(|x| &x.codigo == codigo) else {
            continue;
        };
        let bruto = dinheiro(valor * regra.aliquota / Decimal::ONE_HUNDRED);
        let (v, nota) = if simples && !regra.no_simples {
            (
                Decimal::ZERO,
                Some("Não se aplica a quem está no Simples".to_string()),
            )
        } else if bruto <= regra.minimo {
            (
                Decimal::ZERO,
                Some(format!("Dispensada: até {}", reais(regra.minimo))),
            )
        } else {
            (bruto, None)
        };
        if v > Decimal::ZERO {
            r.detalhe.insert(regra.codigo.clone(), v);
        }
        r.total += v;
        r.itens.push(RetencaoCalculada {
            codigo: regra.codigo.clone(),
            nome: regra.nome.clone(),
            aliquota: regra.aliquota,
            valor: dinheiro(v),
            nota,
        });
    }
    r.total = dinheiro(r.total);
    r
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    fn regra(
        codigo: &str,
        aliq: Decimal,
        minimo: Decimal,
        no_simples: bool,
        desde: NaiveDate,
    ) -> Retencao {
        Retencao {
            id: 0,
            codigo: codigo.into(),
            nome: codigo.to_uppercase(),
            aliquota: aliq,
            minimo,
            no_simples,
            vigente_desde: desde,
            observacoes: None,
        }
    }

    #[test]
    fn retencoes_com_minimo_simples_e_data() {
        let d0 = NaiveDate::from_ymd_opt(2003, 1, 1).unwrap();
        let d1 = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        let regras = [
            regra("iss", dec!(5), dec!(0), true, d0),
            regra("iss", dec!(2), dec!(0), true, d1),
            regra("irrf", dec!(1.5), dec!(10), false, d0),
            regra("pcc", dec!(4.65), dec!(10), false, d0),
        ];
        let quais: Vec<String> = ["iss", "irrf", "pcc"].map(String::from).to_vec();
        let nov = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
        let r = calcular(dec!(1000), &regras, nov, &quais, false);
        // ISS 50,00; IR 15,00; PCC 46,50
        assert_eq!(r.total, dec!(111.50));
        assert_eq!(r.detalhe.len(), 3);
        let pequeno = calcular(dec!(500), &regras, nov, &quais, false);
        assert_eq!(pequeno.itens[1].valor, dec!(0.00), "IR de 7,50 dispensado");
        let simples = calcular(dec!(1000), &regras, nov, &quais, true);
        assert_eq!(simples.total, dec!(50.00), "no Simples, só o ISS");
        let depois = calcular(dec!(1000), &regras, d1, &["iss".to_string()], true);
        assert_eq!(
            depois.total,
            dec!(20.00),
            "a alíquota nova vale a partir do dia dela"
        );
    }
}
