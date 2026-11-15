//! O que pode ser cada lançamento do extrato: um título em aberto do mesmo lado (entrada = a receber,
//! saída = a pagar) com o saldo igual, ou parecido (até 2 %, juros e multa) e com o vencimento
//! perto; ou uma baixa já lançada à mão com o mesmo valor e o dia perto. O programa só sugere: quem
//! concilia é a pessoa, com um clique. Sem banco.

use crate::repositorio::extrato::{CandidatoBaixa, CandidatoTitulo};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

/// Quantas sugestões de cada tipo.
const MAX: usize = 3;

/// O lado do lançamento: `receber` (entrou) ou `pagar` (saiu).
pub fn lado(valor: Decimal) -> &'static str {
    if valor > Decimal::ZERO {
        "receber"
    } else {
        "pagar"
    }
}

/// Os títulos que podem ser o lançamento, os mais prováveis primeiro: saldo igual até 45 dias do
/// vencimento; saldo parecido (até 2 % a mais, juros e multa) até 15 dias.
pub fn titulos(data: NaiveDate, valor: Decimal, c: &[CandidatoTitulo]) -> Vec<CandidatoTitulo> {
    let alvo = valor.abs();
    let mut l: Vec<(bool, i64, &CandidatoTitulo)> = c
        .iter()
        .filter(|t| t.tipo == lado(valor) && t.saldo > Decimal::ZERO)
        .filter_map(|t| {
            let dias = (t.vencimento - data).num_days().abs();
            let exato = t.saldo == alvo;
            let parecido = alvo >= t.saldo && alvo <= t.saldo * dec!(1.02);
            ((exato && dias <= 45) || (parecido && dias <= 15)).then_some((!exato, dias, t))
        })
        .collect();
    l.sort_by_key(|(aprox, dias, t)| (*aprox, *dias, t.id));
    l.into_iter().take(MAX).map(|x| x.2.clone()).collect()
}

/// As baixas já lançadas que podem ser o lançamento: mesmo lado, mesmo total, até 5 dias.
pub fn baixas(data: NaiveDate, valor: Decimal, c: &[CandidatoBaixa]) -> Vec<CandidatoBaixa> {
    let mut l: Vec<(i64, &CandidatoBaixa)> = c
        .iter()
        .filter(|b| b.tipo == lado(valor) && b.total == valor.abs())
        .map(|b| ((b.data - data).num_days().abs(), b))
        .filter(|(dias, _)| *dias <= 5)
        .collect();
    l.sort_by_key(|(dias, b)| (*dias, b.id));
    l.into_iter().take(MAX).map(|x| x.1.clone()).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn d(dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, dia).unwrap()
    }

    fn t(id: i64, tipo: &str, saldo: Decimal, venc: u32) -> CandidatoTitulo {
        CandidatoTitulo {
            id,
            codigo: format!("T{id}"),
            tipo: tipo.into(),
            pessoa: "Exemplo".into(),
            descricao: "x".into(),
            vencimento: d(venc),
            saldo,
        }
    }

    #[test]
    fn sugere_pelo_lado_valor_e_dia() {
        let c = [
            t(1, "receber", dec!(900), 10),
            t(2, "receber", dec!(890), 11),
            t(3, "pagar", dec!(900), 10),
            t(4, "receber", dec!(900), 28),
            t(5, "receber", dec!(500), 10),
        ];
        let ids: Vec<i64> = titulos(d(12), dec!(900), &c).iter().map(|x| x.id).collect();
        // exatos primeiro (o mais perto do vencimento), depois o parecido (890 + juros)
        assert_eq!(ids, [1, 4, 2]);
        let saida: Vec<i64> = titulos(d(12), dec!(-900), &c)
            .iter()
            .map(|x| x.id)
            .collect();
        assert_eq!(saida, [3]);
        let b = [CandidatoBaixa {
            id: 9,
            titulo_id: 1,
            codigo: "T1".into(),
            tipo: "receber".into(),
            pessoa: "Exemplo".into(),
            data: d(10),
            total: dec!(900),
        }];
        assert_eq!(baixas(d(12), dec!(900), &b).len(), 1);
        assert!(baixas(d(20), dec!(900), &b).is_empty(), "longe demais");
    }
}
