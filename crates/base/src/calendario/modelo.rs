//! Modelo do calendário: Páscoa, feriados nacionais e a conta de dias úteis (sem banco).

use chrono::{Datelike, Duration, NaiveDate, Weekday};
use serde::Serialize;
use sqlx::FromRow;
use ts_rs::TS;

// ================================================================ dias úteis

/// Domingo de Páscoa (algoritmo de Meeus/Jones/Butcher).
pub fn pascoa(ano: i32) -> NaiveDate {
    let a = ano % 19;
    let b = ano / 100;
    let c = ano % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let mes = (h + l - 7 * m + 114) / 31;
    let dia = (h + l - 7 * m + 114) % 31 + 1;
    NaiveDate::from_ymd_opt(ano, mes as u32, dia as u32).expect("data da páscoa")
}

/// Feriados nacionais (e pontos facultativos de carnaval) do ano.
pub fn feriados_nacionais(ano: i32) -> Vec<(NaiveDate, &'static str)> {
    let d = |m, dia| NaiveDate::from_ymd_opt(ano, m, dia).expect("data fixa");
    let p = pascoa(ano);
    let mut v = vec![
        (d(1, 1), "Confraternização Universal"),
        (p - Duration::days(48), "Carnaval"),
        (p - Duration::days(47), "Carnaval"),
        (p - Duration::days(2), "Sexta-feira Santa"),
        (d(4, 21), "Tiradentes"),
        (d(5, 1), "Dia do Trabalho"),
        (p + Duration::days(60), "Corpus Christi"),
        (d(9, 7), "Independência"),
        (d(10, 12), "Nossa Senhora Aparecida"),
        (d(11, 2), "Finados"),
        (d(11, 15), "Proclamação da República"),
        (d(12, 25), "Natal"),
    ];
    if ano >= 2024 {
        v.push((d(11, 20), "Consciência Negra"));
    }
    v.sort();
    v
}

/// Calendário de dias úteis: fins de semana, feriados nacionais e os locais cadastrados.
#[derive(Debug, Clone, Default)]
pub struct Calendario {
    locais: Vec<NaiveDate>,
}

impl Calendario {
    /// Calendário com os feriados locais dados (o serviço carrega os do banco).
    pub fn com_locais(locais: Vec<NaiveDate>) -> Self {
        Calendario { locais }
    }

    /// Dia útil: não é sábado, domingo, feriado nacional nem feriado local.
    pub fn util(&self, d: NaiveDate) -> bool {
        !matches!(d.weekday(), Weekday::Sat | Weekday::Sun)
            && !self.locais.contains(&d)
            && !feriados_nacionais(d.year()).iter().any(|(f, _)| *f == d)
    }

    /// O próprio dia, se útil; senão o próximo dia útil.
    pub fn proximo_util(&self, mut d: NaiveDate) -> NaiveDate {
        for _ in 0..30 {
            if self.util(d) {
                return d;
            }
            d += Duration::days(1);
        }
        d
    }

    /// `n` dias úteis depois de `d`.
    pub fn somar_uteis(&self, mut d: NaiveDate, n: i64) -> NaiveDate {
        let mut falta = n;
        while falta > 0 {
            d += Duration::days(1);
            if self.util(d) {
                falta -= 1;
            }
        }
        d
    }
}

// ================================================================ feriados

/// Um feriado (data e nome).
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Feriado {
    /// Dia do feriado.
    pub data: NaiveDate,
    /// Nome do feriado.
    pub nome: String,
}

/// Os feriados de um ano: os nacionais e os locais cadastrados.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Feriados {
    /// Feriados nacionais (fixos e móveis)
    pub nacionais: Vec<Feriado>,
    /// Feriados locais cadastrados pelo engenheiro.
    pub locais: Vec<Feriado>,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pascoa_e_feriados_moveis() {
        assert_eq!(pascoa(2026), NaiveDate::from_ymd_opt(2026, 4, 5).unwrap());
        assert_eq!(pascoa(2025), NaiveDate::from_ymd_opt(2025, 4, 20).unwrap());
        let f = feriados_nacionais(2026);
        assert!(f.contains(&(NaiveDate::from_ymd_opt(2026, 2, 17).unwrap(), "Carnaval")));
        assert!(f.contains(&(
            NaiveDate::from_ymd_opt(2026, 6, 4).unwrap(),
            "Corpus Christi"
        )));
    }

    #[test]
    fn dias_uteis_pulam_fim_de_semana_e_feriado() {
        let cal = Calendario::default();
        // sexta 10/10/2026 + 1 útil = terça 13/10 (segunda 12/10 é feriado)
        let sexta = NaiveDate::from_ymd_opt(2026, 10, 9).unwrap();
        assert_eq!(
            cal.somar_uteis(sexta, 1),
            NaiveDate::from_ymd_opt(2026, 10, 13).unwrap()
        );
        let sabado = NaiveDate::from_ymd_opt(2026, 10, 10).unwrap();
        assert_eq!(
            cal.proximo_util(sabado),
            NaiveDate::from_ymd_opt(2026, 10, 13).unwrap()
        );
    }
}
