//! O DRE gerencial de um mês, com o acumulado do ano, pelas linhas (grupos) do plano de contas.
//! Pela competência, conta o valor dos títulos do mês; pelo caixa, o que foi pago e recebido no mês
//! (os juros e multas recebidos vão para outras receitas; os pagos, para despesas financeiras).
//! Título sem categoria: a receber vai para a receita de serviços (como na apuração dos impostos),
//! a pagar para despesas operacionais.
//! Sem banco.

use crate::modelo::dinheiro;
use crate::repositorio::relatorios::MovimentoDre;
use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::Serialize;
use std::collections::BTreeMap;
use ts_rs::TS;

/// Uma linha do DRE.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct LinhaDre {
    /// O texto.
    pub rotulo: String,
    /// 0 = resultado (total), 1 = linha do plano, 2 = categoria.
    pub nivel: u8,
    /// O grupo (nas linhas 1 e 2).
    pub grupo: Option<String>,
    /// No mês.
    #[ts(type = "string")]
    pub mes: Decimal,
    /// No ano até o mês.
    #[ts(type = "string")]
    pub ano: Decimal,
}

/// O DRE.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct Dre {
    /// O mês.
    pub mes: NaiveDate,
    /// `competencia` ou `caixa`.
    pub base: String,
    /// As linhas, de cima para baixo.
    pub linhas: Vec<LinhaDre>,
}

/// As linhas do plano, na ordem do DRE, com o rótulo (com o sinal de quem subtrai).
const LINHAS: &[(&str, &str)] = &[
    ("receita_servicos", "Receita de serviços"),
    ("outras_receitas", "Outras receitas"),
    ("impostos", "(−) Impostos"),
    ("custo_servicos", "(−) Custo dos serviços"),
    ("despesas_operacionais", "(−) Despesas operacionais"),
    ("despesas_financeiras", "(−) Despesas financeiras"),
    ("investimentos", "(−) Investimentos"),
    ("retiradas", "(−) Retiradas"),
];

/// Soma de (mês, ano) por grupo e por categoria.
type Somas = BTreeMap<String, BTreeMap<String, (Decimal, Decimal)>>;

/// Junta os movimentos em grupo → categoria → (mês, ano).
fn somar(mes: NaiveDate, movimentos: &[MovimentoDre]) -> Somas {
    let mut s: Somas = BTreeMap::new();
    let mut por = |grupo: &str, cat: &str, m: NaiveDate, v: Decimal| {
        if v.is_zero() || m.year() != mes.year() || m > mes {
            return;
        }
        let e = s
            .entry(grupo.into())
            .or_default()
            .entry(cat.into())
            .or_default();
        if m == mes {
            e.0 += v;
        }
        e.1 += v;
    };
    for x in movimentos {
        let receber = x.tipo == "receber";
        let padrao = if receber {
            "receita_servicos"
        } else {
            "despesas_operacionais"
        };
        let grupo = x.grupo.as_deref().unwrap_or(padrao);
        por(
            grupo,
            x.categoria.as_deref().unwrap_or("Sem categoria"),
            x.mes,
            x.valor,
        );
        if receber {
            por(
                "outras_receitas",
                "Juros e multas recebidos",
                x.mes,
                x.encargos,
            );
        } else {
            por(
                "despesas_financeiras",
                "Juros e multas pagos",
                x.mes,
                x.encargos,
            );
        }
    }
    s
}

/// O DRE do mês `mes` (com o acumulado de janeiro até ele).
pub fn montar(mes: NaiveDate, base: &str, movimentos: &[MovimentoDre]) -> Dre {
    let s = somar(mes, movimentos);
    let total = |g: &str| -> (Decimal, Decimal) {
        s.get(g)
            .map(|c| {
                c.values().fold((Decimal::ZERO, Decimal::ZERO), |a, v| {
                    (a.0 + v.0, a.1 + v.1)
                })
            })
            .unwrap_or_default()
    };
    let mut linhas = Vec::new();
    let mut acumulado = (Decimal::ZERO, Decimal::ZERO);
    let resultado = |l: &mut Vec<LinhaDre>, rotulo: &str, v: (Decimal, Decimal)| {
        l.push(LinhaDre {
            rotulo: rotulo.into(),
            nivel: 0,
            grupo: None,
            mes: dinheiro(v.0),
            ano: dinheiro(v.1),
        });
    };
    for (g, rotulo) in LINHAS {
        let t = total(g);
        let receita = g.ends_with("receitas") || *g == "receita_servicos";
        let sinal = if receita { Decimal::ONE } else { -Decimal::ONE };
        acumulado = (acumulado.0 + sinal * t.0, acumulado.1 + sinal * t.1);
        linhas.push(LinhaDre {
            rotulo: (*rotulo).into(),
            nivel: 1,
            grupo: Some((*g).into()),
            mes: dinheiro(t.0),
            ano: dinheiro(t.1),
        });
        for (cat, v) in s.get(*g).into_iter().flatten() {
            linhas.push(LinhaDre {
                rotulo: cat.clone(),
                nivel: 2,
                grupo: Some((*g).into()),
                mes: dinheiro(v.0),
                ano: dinheiro(v.1),
            });
        }
        match *g {
            "outras_receitas" => resultado(&mut linhas, "= Receita bruta", acumulado),
            "impostos" => resultado(&mut linhas, "= Receita líquida", acumulado),
            "custo_servicos" => resultado(&mut linhas, "= Lucro bruto", acumulado),
            "despesas_financeiras" => resultado(&mut linhas, "= Resultado do período", acumulado),
            "retiradas" => resultado(
                &mut linhas,
                "= Sobra depois de investimentos e retiradas",
                acumulado,
            ),
            _ => {}
        }
    }
    Dre {
        mes,
        base: base.into(),
        linhas,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    fn d(m: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, 1).unwrap()
    }

    fn mv(
        m: u32,
        tipo: &str,
        grupo: Option<&str>,
        valor: Decimal,
        encargos: Decimal,
    ) -> MovimentoDre {
        MovimentoDre {
            mes: d(m),
            tipo: tipo.into(),
            grupo: grupo.map(String::from),
            categoria: grupo.map(|g| format!("cat {g}")),
            valor,
            encargos,
        }
    }

    #[test]
    fn dre_com_resultados_e_acumulado() {
        let m = [
            mv(10, "receber", Some("receita_servicos"), dec!(5000), dec!(0)),
            mv(
                11,
                "receber",
                Some("receita_servicos"),
                dec!(10000),
                dec!(30),
            ),
            mv(11, "pagar", Some("impostos"), dec!(800), dec!(0)),
            mv(11, "pagar", Some("custo_servicos"), dec!(1200), dec!(0)),
            mv(11, "pagar", None, dec!(500), dec!(10)),
            mv(11, "pagar", Some("retiradas"), dec!(3000), dec!(0)),
            mv(12, "receber", Some("receita_servicos"), dec!(9999), dec!(0)),
        ];
        let dre = montar(d(11), "caixa", &m);
        let total = |r: &str| {
            dre.linhas
                .iter()
                .find(|l| l.rotulo == r)
                .map(|l| (l.mes, l.ano))
                .unwrap()
        };
        assert_eq!(
            total("= Receita bruta"),
            (dec!(10030.00), dec!(15030.00)),
            "juros recebidos entram"
        );
        assert_eq!(total("= Receita líquida"), (dec!(9230.00), dec!(14230.00)));
        assert_eq!(total("= Lucro bruto"), (dec!(8030.00), dec!(13030.00)));
        // sem categoria → despesas operacionais; juros pagos → financeiras
        assert_eq!(
            total("= Resultado do período"),
            (dec!(7520.00), dec!(12520.00))
        );
        assert_eq!(
            total("= Sobra depois de investimentos e retiradas"),
            (dec!(4520.00), dec!(9520.00))
        );
        assert!(dre
            .linhas
            .iter()
            .any(|l| l.rotulo == "Sem categoria" && l.nivel == 2));
    }
}
