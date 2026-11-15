//! As contas que olham o tempo: o fluxo de caixa mês a mês (o que entrou e saiu de verdade e o que
//! está previsto) e os meses de cada despesa fixa. Funções puras, testáveis sem banco.

use crate::modelo::{dinheiro, mes};
use chrono::{Datelike, Months, NaiveDate};
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Um movimento: o dia, o que entra e o que sai.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Movimento {
    /// O dia (da baixa, ou o vencimento do previsto).
    pub data: NaiveDate,
    /// O que entra.
    pub entrada: Decimal,
    /// O que sai.
    pub saida: Decimal,
}

/// Um mês do fluxo de caixa.
#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
pub struct MesFluxo {
    /// O mês (dia 1).
    pub mes: NaiveDate,
    /// O que entrou (baixas a receber, com juros e multa).
    #[ts(type = "string")]
    pub entradas: Decimal,
    /// O que saiu.
    #[ts(type = "string")]
    pub saidas: Decimal,
    /// O que ainda deve entrar (saldo dos títulos a receber que vencem no mês; no mês de hoje,
    /// também os atrasados).
    #[ts(type = "string")]
    pub entradas_previstas: Decimal,
    /// O que ainda deve sair.
    #[ts(type = "string")]
    pub saidas_previstas: Decimal,
    /// O saldo no fim do mês (realizado nos meses que passaram; projetado daqui para frente).
    #[ts(type = "string")]
    pub saldo: Decimal,
}

/// `d` mais `n` meses (o dia que não existe vira o último do mês).
pub fn somar_meses(d: NaiveDate, n: u32) -> NaiveDate {
    d.checked_add_months(Months::new(n)).unwrap_or(d)
}

/// O dia `dia` do mês de `m` (31 vira o último dia nos meses curtos).
pub fn dia_do_mes(m: NaiveDate, dia: u32) -> NaiveDate {
    let m = mes(m);
    let ultimo = somar_meses(m, 1).pred_opt().map(|d| d.day()).unwrap_or(28);
    m.with_day(dia.clamp(1, ultimo)).unwrap_or(m)
}

/// O fluxo de `meses` meses a partir do mês de `de`. `saldo_inicial` é a soma dos saldos de
/// partida das contas; `realizados`, as baixas (depois do dia do saldo de cada conta);
/// `previstos`, os saldos dos títulos em aberto pelo vencimento. Previsto só conta do mês de hoje
/// em diante (os atrasados entram no mês de hoje).
pub fn fluxo(
    saldo_inicial: Decimal,
    realizados: &[Movimento],
    previstos: &[Movimento],
    de: NaiveDate,
    meses: u32,
    hoje: NaiveDate,
) -> Vec<MesFluxo> {
    let de = mes(de);
    let agora = mes(hoje);
    let mut saldo = saldo_inicial
        + realizados
            .iter()
            .filter(|m| m.data < de)
            .map(|m| m.entrada - m.saida)
            .sum::<Decimal>();
    let mut l = Vec::new();
    for i in 0..meses {
        let m = somar_meses(de, i);
        let mut f = MesFluxo {
            mes: m,
            ..Default::default()
        };
        for r in realizados.iter().filter(|r| mes(r.data) == m) {
            f.entradas += r.entrada;
            f.saidas += r.saida;
        }
        if m >= agora {
            let deste_mes = |p: &&Movimento| mes(p.data) == m || (m == agora && p.data < agora);
            for p in previstos.iter().filter(deste_mes) {
                f.entradas_previstas += p.entrada;
                f.saidas_previstas += p.saida;
            }
        }
        saldo += f.entradas - f.saidas + f.entradas_previstas - f.saidas_previstas;
        f.saldo = dinheiro(saldo);
        for v in [
            &mut f.entradas,
            &mut f.saidas,
            &mut f.entradas_previstas,
            &mut f.saidas_previstas,
        ] {
            *v = dinheiro(*v);
        }
        l.push(f);
    }
    l
}

/// Os meses de uma despesa fixa que vencem até `ate`: (competência, vencimento), do mês do
/// `inicio` até o `fim` (vazio = sem fim). Vencimento antes do `inicio` não conta (a despesa que
/// começa no dia 14 com vencimento no dia 10 vence a primeira vez no mês seguinte).
pub fn meses_da_recorrencia(
    inicio: NaiveDate,
    fim: Option<NaiveDate>,
    dia: i16,
    ate: NaiveDate,
) -> Vec<(NaiveDate, NaiveDate)> {
    let mut l = Vec::new();
    let mut m = mes(inicio);
    while fim.is_none_or(|f| m <= mes(f)) {
        let venc = dia_do_mes(m, dia.clamp(1, 31) as u32);
        if venc > ate {
            break;
        }
        // o primeiro mês só conta se o vencimento não vier antes do início (começou depois do dia)
        if venc >= inicio {
            l.push((m, venc));
        }
        m = somar_meses(m, 1);
    }
    l
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, dia).unwrap()
    }

    fn mv(data: NaiveDate, entrada: Decimal, saida: Decimal) -> Movimento {
        Movimento {
            data,
            entrada,
            saida,
        }
    }

    #[test]
    fn realizado_atras_e_previsto_na_frente() {
        let realizados = [
            mv(d(2026, 9, 10), dec!(1000), dec!(0)),
            mv(d(2026, 10, 5), dec!(0), dec!(300)),
            mv(d(2026, 11, 3), dec!(900), dec!(0)),
        ];
        let previstos = [
            mv(d(2026, 10, 10), dec!(500), dec!(0)), // atrasado: entra em novembro
            mv(d(2026, 11, 20), dec!(900), dec!(0)),
            mv(d(2026, 12, 5), dec!(0), dec!(1200)),
        ];
        let f = fluxo(
            dec!(2000),
            &realizados,
            &previstos,
            d(2026, 10, 1),
            3,
            d(2026, 11, 14),
        );
        let saldos: Vec<Decimal> = f.iter().map(|m| m.saldo).collect();
        // out: 2.000 + 1.000 (set) − 300 = 2.700; nov: + 900 + 500 + 900 = 5.000; dez: − 1.200 = 3.800
        assert_eq!(saldos, [dec!(2700.00), dec!(5000.00), dec!(3800.00)]);
        assert_eq!(
            f[0].entradas_previstas,
            dec!(0.00),
            "mês que passou não tem previsto"
        );
        assert_eq!(f[1].entradas_previstas, dec!(1400.00));
        assert_eq!(f[2].saidas_previstas, dec!(1200.00));
    }

    #[test]
    fn meses_da_despesa_fixa() {
        let l = meses_da_recorrencia(d(2026, 9, 15), None, 31, d(2026, 12, 14));
        let venc: Vec<NaiveDate> = l.iter().map(|x| x.1).collect();
        assert_eq!(
            venc,
            [d(2026, 9, 30), d(2026, 10, 31), d(2026, 11, 30)],
            "dezembro (31) passa do horizonte"
        );
        let depois_do_dia = meses_da_recorrencia(d(2026, 11, 14), None, 10, d(2026, 12, 14));
        assert_eq!(
            depois_do_dia,
            [(d(2026, 12, 1), d(2026, 12, 10))],
            "começou depois do dia 10"
        );
        let com_fim = meses_da_recorrencia(d(2026, 9, 1), Some(d(2026, 10, 1)), 5, d(2027, 6, 1));
        assert_eq!(com_fim.len(), 2);
        assert_eq!(dia_do_mes(d(2027, 2, 1), 31), d(2027, 2, 28));
    }
}
