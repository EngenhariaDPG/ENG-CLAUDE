//! A apuração dos impostos de um mês, só com as tabelas que valem naquele mês (Financeiro 1.1).
//!
//! - **Simples Nacional**: a receita de 12 meses antes do mês (RBT12, proporcional no começo da
//!   atividade) escolhe a faixa do anexo; alíquota efetiva = (RBT12 × nominal − deduzir) ÷ RBT12;
//!   DAS = receita do mês × efetiva. Com o fator R, a folha de 12 meses ÷ RBT12 ≥ 28 % leva ao
//!   Anexo III; abaixo, ao V.
//! - **Tributos sobre a receita** (presumido, ou os de todo regime): base = (receita do período acima
//!   de `receita_acima`) × presunção − `base_isenta`; imposto = base × alíquota. Os trimestrais só
//!   no último mês do trimestre, com a receita dos três meses.
//!
//! Cada imposto sai com a memória do cálculo, para conferir com o contador. Sem banco.

use super::modelo::{vigente, RegimeTributario};
use crate::fluxo::{dia_do_mes, somar_meses};
use crate::modelo::{dinheiro, mes};
use crate::repositorio::fiscal::{Faixa, Regime, Tributo};
use chrono::{Datelike, Months, NaiveDate};
use eng_plataforma::dinheiro::reais;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::Serialize;
use std::collections::BTreeMap;
use ts_rs::TS;

/// A receita e a folha mês a mês (do programa mais a receita anterior cadastrada).
#[derive(Debug, Clone, Default)]
pub struct Historico {
    /// Receita bruta por mês (dia 1).
    pub receita: BTreeMap<NaiveDate, Decimal>,
    /// Folha (pró-labore, salários e encargos) por mês.
    pub folha: BTreeMap<NaiveDate, Decimal>,
}

impl Historico {
    /// A receita do mês `m`.
    pub fn receita_de(&self, m: NaiveDate) -> Decimal {
        self.receita.get(&mes(m)).copied().unwrap_or_default()
    }

    /// Soma de um mapa nos `n` meses antes de `m` (sem `m`).
    fn antes(mapa: &BTreeMap<NaiveDate, Decimal>, m: NaiveDate, n: u32) -> Decimal {
        let ini = mes(m) - Months::new(n);
        mapa.range(ini..mes(m)).map(|(_, v)| *v).sum()
    }
}

/// Um imposto apurado.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ImpostoApurado {
    /// `simples` (o DAS) ou o código do tributo.
    pub codigo: String,
    /// O nome.
    pub nome: String,
    /// A base de cálculo.
    #[ts(type = "string")]
    pub base: Decimal,
    /// A alíquota aplicada (no Simples, a efetiva).
    #[ts(type = "string")]
    pub aliquota: Decimal,
    /// O valor.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// O vencimento.
    pub vencimento: NaiveDate,
    /// Como se chegou ao valor.
    pub memoria: String,
}

/// A apuração de um mês.
#[derive(Debug, Clone, Serialize, TS, Default)]
pub struct Apuracao {
    /// O mês (dia 1).
    pub competencia: NaiveDate,
    /// `simples`, `presumido` ou vazio (sem regime cadastrado).
    pub regime: Option<String>,
    /// O anexo usado (no Simples).
    pub anexo: Option<String>,
    /// `competencia` ou `caixa`.
    pub apuracao: Option<String>,
    /// A receita do mês.
    #[ts(type = "string")]
    pub receita_mes: Decimal,
    /// A receita dos 12 meses anteriores (no Simples).
    #[ts(type = "string | null")]
    pub rbt12: Option<Decimal>,
    /// O fator R em % (quando se aplica).
    #[ts(type = "string | null")]
    pub fator_r: Option<Decimal>,
    /// Os impostos.
    pub impostos: Vec<ImpostoApurado>,
    /// A soma.
    #[ts(type = "string")]
    pub total: Decimal,
    /// O que os clientes retiveram nas notas do mês (para compensar; o contador confirma).
    #[ts(type = "string")]
    pub retido: Decimal,
    /// O retido por retenção (`iss`, `inss`, `irrf`, `pcc`; `outras` = sem detalhe).
    #[ts(type = "Record<string, string>")]
    pub retido_detalhe: BTreeMap<String, Decimal>,
    /// O que conferir.
    pub avisos: Vec<String>,
}

/// "11,20 %".
pub fn pct(v: Decimal) -> String {
    let s = format!("{:.2}", v.round_dp(2));
    format!("{} %", s.replace('.', ","))
}

/// O vencimento: o dia `dia` do mês seguinte a `fim` (31 vira o último dia).
fn vencimento(fim: NaiveDate, dia: i16) -> NaiveDate {
    dia_do_mes(somar_meses(mes(fim), 1), dia.clamp(1, 31) as u32)
}

/// A receita de 12 meses para o Simples: a soma dos 12 meses antes; no começo da atividade, a média
/// dos meses que houve × 12 (no primeiro mês, a receita do mês × 12). Devolve (valor, como).
pub fn receita_12_meses(
    h: &Historico,
    comp: NaiveDate,
    inicio: Option<NaiveDate>,
) -> (Decimal, String) {
    let comp = mes(comp);
    let doze = comp - Months::new(12);
    match inicio.map(mes).filter(|i| *i > doze && *i <= comp) {
        Some(i) => {
            let n = (comp.year() - i.year()) * 12 + comp.month() as i32 - i.month() as i32;
            if n == 0 {
                let v = h.receita_de(comp) * dec!(12);
                return (
                    v,
                    format!("primeiro mês: receita do mês × 12 = {}", reais(v)),
                );
            }
            let soma = Historico::antes(&h.receita, comp, n as u32);
            let v = soma / Decimal::from(n) * dec!(12);
            (
                dinheiro(v),
                format!(
                    "início de atividade: média de {n} meses × 12 = {}",
                    reais(v)
                ),
            )
        }
        None => {
            let v = Historico::antes(&h.receita, comp, 12);
            (v, format!("receita dos 12 meses anteriores = {}", reais(v)))
        }
    }
}

/// O anexo pelo fator R (folha de 12 meses ÷ receita de 12 meses ≥ 28 %: III; abaixo: V), com a
/// linha da memória do cálculo. Grava o fator R na apuração.
fn anexo_pelo_fator_r(h: &Historico, rbt12: Decimal, a: &mut Apuracao) -> (String, String) {
    let folha = Historico::antes(&h.folha, a.competencia, 12);
    let fr = if rbt12 > Decimal::ZERO {
        folha / rbt12 * Decimal::ONE_HUNDRED
    } else {
        Decimal::ZERO
    };
    a.fator_r = Some(fr.round_dp(2));
    let anexo: String = if fr >= dec!(28) { "III" } else { "V" }.into();
    let memoria = format!(
        "fator R: folha {} ÷ receita {} = {} → Anexo {anexo}",
        reais(folha),
        reais(rbt12),
        pct(fr)
    );
    (anexo, memoria)
}

/// A faixa do anexo que vale no mês para a receita de 12 meses (acima do limite, a última, com
/// aviso). Sem tabela para o anexo, avisa e devolve nada.
fn faixa_do_anexo(
    faixas: &[Faixa],
    anexo: &str,
    rbt12: Decimal,
    a: &mut Apuracao,
) -> Option<Faixa> {
    let mut tabela: Vec<Faixa> = vigente(faixas, a.competencia)
        .into_iter()
        .filter(|f| f.anexo == anexo)
        .collect();
    tabela.sort_by_key(|f| f.faixa);
    let Some(ultima) = tabela.last().cloned() else {
        let mes = a.competencia.format("%m/%Y");
        a.avisos
            .push(format!("Não há faixas do Anexo {anexo} valendo em {mes}"));
        return None;
    };
    if rbt12 > ultima.receita_ate {
        a.avisos
            .push("A receita de 12 meses passou do limite do Simples: fale com o contador.".into());
    } else if rbt12 > dec!(3600000) {
        a.avisos.push(
            "Acima de R$ 3,6 milhões em 12 meses, o ISS sai do DAS e é pago à parte: confira com o contador."
                .into(),
        );
    }
    tabela
        .into_iter()
        .find(|f| rbt12 <= f.receita_ate)
        .or(Some(ultima))
}

/// O DAS do Simples (a receita de 12 meses, o anexo, a faixa e a alíquota efetiva).
fn simples(
    r: &Regime,
    faixas: &[Faixa],
    h: &Historico,
    a: &mut Apuracao,
) -> Option<ImpostoApurado> {
    let comp = a.competencia;
    let (rbt12, como) = receita_12_meses(h, comp, r.inicio_atividade);
    a.rbt12 = Some(dinheiro(rbt12));
    let mut anexo = r.anexo.clone().unwrap_or_else(|| "III".into());
    let mut memoria = vec![como];
    if r.fator_r {
        let (pelo_fator, linha) = anexo_pelo_fator_r(h, rbt12, a);
        anexo = pelo_fator;
        memoria.push(linha);
    }
    a.anexo = Some(anexo.clone());
    let f = faixa_do_anexo(faixas, &anexo, rbt12, a)?;
    let efetiva = if rbt12 > Decimal::ZERO && f.faixa > 1 {
        (rbt12 * f.aliquota / Decimal::ONE_HUNDRED - f.deduzir) / rbt12 * Decimal::ONE_HUNDRED
    } else {
        f.aliquota
    };
    let efetiva = efetiva.max(Decimal::ZERO).round_dp(4);
    let valor = dinheiro(a.receita_mes * efetiva / Decimal::ONE_HUNDRED);
    memoria.push(format!(
        "Anexo {anexo}, faixa {} (nominal {}, deduzir {}): efetiva {}",
        f.faixa,
        pct(f.aliquota),
        reais(f.deduzir),
        pct(efetiva)
    ));
    memoria.push(format!(
        "{} × {} = {}",
        reais(a.receita_mes),
        pct(efetiva),
        reais(valor)
    ));
    Some(ImpostoApurado {
        codigo: "simples".into(),
        nome: format!("DAS do Simples Nacional (Anexo {anexo})"),
        base: dinheiro(a.receita_mes),
        aliquota: efetiva,
        valor,
        vencimento: vencimento(comp, 20),
        memoria: memoria.join("; "),
    })
}

/// Um tributo sobre a receita do período (nada fora do último mês do trimestre, nos trimestrais).
pub fn tributo(t: &Tributo, comp: NaiveDate, h: &Historico) -> Option<ImpostoApurado> {
    let comp = mes(comp);
    let (receita, periodo) = if t.periodo == "trimestral" {
        if !comp.month().is_multiple_of(3) {
            return None;
        }
        let ini = comp - Months::new(2);
        let r = (0..3)
            .map(|i| h.receita_de(ini + Months::new(i)))
            .sum::<Decimal>();
        (r, format!("receita do trimestre {}", reais(r)))
    } else {
        let r = h.receita_de(comp);
        (r, format!("receita do mês {}", reais(r)))
    };
    let acima = (receita - t.receita_acima).max(Decimal::ZERO);
    let base = (acima * t.presuncao / Decimal::ONE_HUNDRED - t.base_isenta).max(Decimal::ZERO);
    let valor = dinheiro(base * t.aliquota / Decimal::ONE_HUNDRED);
    let mut m = vec![periodo];
    if t.receita_acima > Decimal::ZERO {
        m.push(format!(
            "acima de {}: {}",
            reais(t.receita_acima),
            reais(acima)
        ));
    }
    if t.presuncao != Decimal::ONE_HUNDRED {
        m.push(format!("× presunção {}", pct(t.presuncao)));
    }
    if t.base_isenta > Decimal::ZERO {
        m.push(format!("− {} que não paga", reais(t.base_isenta)));
    }
    m.push(format!(
        "base {} × {} = {}",
        reais(base),
        pct(t.aliquota),
        reais(valor)
    ));
    Some(ImpostoApurado {
        codigo: t.codigo.clone(),
        nome: t.nome.clone(),
        base: dinheiro(base),
        aliquota: t.aliquota,
        valor,
        vencimento: vencimento(comp, t.vence_dia),
        memoria: m.join("; "),
    })
}

/// Apura o mês `comp` com o regime, as faixas e os tributos que valem nele.
pub fn apurar(
    comp: NaiveDate,
    regimes: &[Regime],
    faixas: &[Faixa],
    tributos: &[Tributo],
    h: &Historico,
) -> Apuracao {
    let comp = mes(comp);
    let mut a = Apuracao {
        competencia: comp,
        receita_mes: dinheiro(h.receita_de(comp)),
        ..Default::default()
    };
    let Some(r) = vigente(regimes, comp).into_iter().next() else {
        a.avisos.push(
            "Cadastre o regime tributário da empresa (Impostos → Regime) para calcular.".into(),
        );
        return a;
    };
    a.regime = Some(r.regime.clone());
    a.apuracao = Some(r.apuracao.clone());
    let no_simples = r.regime == RegimeTributario::Simples.as_str();
    if no_simples {
        let das = simples(&r, faixas, h, &mut a);
        a.impostos.extend(das);
    }
    for t in vigente(tributos, comp) {
        if t.regime == "todos" || t.regime == r.regime {
            a.impostos.extend(tributo(&t, comp, h));
        }
    }
    a.impostos
        .retain(|i| i.valor > Decimal::ZERO || i.codigo == "simples");
    // o DAS primeiro, depois pelo vencimento (os mensais antes dos trimestrais)
    a.impostos
        .sort_by_key(|i| (i.codigo != "simples", i.vencimento));
    a.total = dinheiro(a.impostos.iter().map(|i| i.valor).sum());
    a
}

#[cfg(test)]
mod testes {
    use super::*;

    fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, dia).unwrap()
    }

    fn faixas_iii() -> Vec<Faixa> {
        [
            (1, dec!(180000), dec!(6), dec!(0)),
            (2, dec!(360000), dec!(11.2), dec!(9360)),
            (3, dec!(720000), dec!(13.5), dec!(17640)),
        ]
        .into_iter()
        .chain([
            (1, dec!(180000), dec!(15.5), dec!(0)),
            (2, dec!(360000), dec!(18), dec!(4500)),
        ])
        .enumerate()
        .map(|(i, (faixa, ate, aliq, ded))| Faixa {
            id: i as i64,
            anexo: if i < 3 { "III" } else { "V" }.into(),
            faixa,
            receita_ate: ate,
            aliquota: aliq,
            deduzir: ded,
            vigente_desde: d(2018, 1, 1),
        })
        .collect()
    }

    fn regime(fator_r: bool, inicio: Option<NaiveDate>) -> Regime {
        Regime {
            id: 1,
            vigente_desde: d(2020, 1, 1),
            regime: "simples".into(),
            anexo: Some(if fator_r { "V" } else { "III" }.into()),
            fator_r,
            apuracao: "competencia".into(),
            inicio_atividade: inicio,
            observacoes: None,
        }
    }

    /// 12 meses de 20 mil antes de novembro de 2026 e 25 mil em novembro.
    fn historico(folha: Decimal) -> Historico {
        let mut h = Historico::default();
        for i in 1..=12 {
            let m = d(2026, 11, 1) - Months::new(i);
            h.receita.insert(m, dec!(20000));
            h.folha.insert(m, folha);
        }
        h.receita.insert(d(2026, 11, 1), dec!(25000));
        h
    }

    #[test]
    fn das_pela_faixa_com_a_aliquota_efetiva() {
        let a = apurar(
            d(2026, 11, 1),
            &[regime(false, None)],
            &faixas_iii(),
            &[],
            &historico(dec!(0)),
        );
        assert_eq!(a.rbt12, Some(dec!(240000.00)));
        let das = &a.impostos[0];
        // (240.000 × 11,2 % − 9.360) ÷ 240.000 = 7,30 %; 25.000 × 7,30 % = 1.825,00
        assert_eq!(das.aliquota, dec!(7.3));
        assert_eq!(das.valor, dec!(1825.00));
        assert_eq!(das.vencimento, d(2026, 12, 20));
        assert!(das.memoria.contains("faixa 2"), "{}", das.memoria);
    }

    #[test]
    fn fator_r_escolhe_o_anexo() {
        let baixo = apurar(
            d(2026, 11, 1),
            &[regime(true, None)],
            &faixas_iii(),
            &[],
            &historico(dec!(4000)),
        );
        assert_eq!(baixo.fator_r, Some(dec!(20.00)));
        assert_eq!(baixo.anexo.as_deref(), Some("V"));
        // (240.000 × 18 % − 4.500) ÷ 240.000 = 16,125 %
        assert_eq!(baixo.impostos[0].valor, dec!(4031.25));
        let alto = apurar(
            d(2026, 11, 1),
            &[regime(true, None)],
            &faixas_iii(),
            &[],
            &historico(dec!(6000)),
        );
        assert_eq!(alto.anexo.as_deref(), Some("III"), "folha de 30 %");
    }

    #[test]
    fn inicio_de_atividade_proporcional() {
        let mut h = Historico::default();
        h.receita.insert(d(2026, 9, 1), dec!(10000));
        h.receita.insert(d(2026, 10, 1), dec!(14000));
        h.receita.insert(d(2026, 11, 1), dec!(12000));
        let (v, _) = receita_12_meses(&h, d(2026, 11, 1), Some(d(2026, 9, 5)));
        assert_eq!(v, dec!(144000.00), "média de 12 mil × 12");
        let (primeiro, _) = receita_12_meses(&h, d(2026, 9, 1), Some(d(2026, 9, 5)));
        assert_eq!(primeiro, dec!(120000));
    }

    fn trib(codigo: &str, periodo: &str, aliq: Decimal, pres: Decimal, isenta: Decimal) -> Tributo {
        Tributo {
            id: 0,
            codigo: codigo.into(),
            nome: codigo.into(),
            regime: "presumido".into(),
            periodo: periodo.into(),
            aliquota: aliq,
            presuncao: pres,
            receita_acima: Decimal::ZERO,
            base_isenta: isenta,
            vence_dia: 30,
            vigente_desde: d(2003, 1, 1),
            observacoes: None,
        }
    }

    #[test]
    fn presumido_mensal_e_trimestral() {
        let mut r = regime(false, None);
        r.regime = "presumido".into();
        let mut t = [
            trib("pis", "mensal", dec!(0.65), dec!(100), dec!(0)),
            trib("irpj", "trimestral", dec!(15), dec!(32), dec!(0)),
            trib(
                "irpj_adicional",
                "trimestral",
                dec!(10),
                dec!(32),
                dec!(60000),
            ),
        ];
        t[0].vence_dia = 25;
        let mut h = Historico::default();
        for m in 10..=12 {
            h.receita.insert(d(2026, m, 1), dec!(100000));
        }
        let nov = apurar(d(2026, 11, 1), &[r.clone()], &[], &t, &h);
        assert_eq!(nov.impostos.len(), 1, "IRPJ só no fim do trimestre");
        assert_eq!(nov.total, dec!(650.00));
        let dez = apurar(d(2026, 12, 1), &[r], &[], &t, &h);
        // trimestre de 300 mil: base 96 mil; IRPJ 14.400; adicional (96 − 60) mil × 10 % = 3.600
        let v: Vec<Decimal> = dez.impostos.iter().map(|i| i.valor).collect();
        assert_eq!(v, [dec!(650.00), dec!(14400.00), dec!(3600.00)]);
        assert_eq!(dez.impostos[1].vencimento, d(2027, 1, 30));
    }

    #[test]
    fn sem_regime_avisa() {
        let a = apurar(d(2026, 11, 1), &[], &[], &[], &Historico::default());
        assert!(a.impostos.is_empty() && !a.avisos.is_empty());
    }
}
