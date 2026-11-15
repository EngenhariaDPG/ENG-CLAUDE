//! Datas e horas no relógio do computador do escritório.
//!
//! O banco usa o mesmo fuso (a sessão recebe [`fuso_local`] ao conectar), então `CURRENT_DATE` e
//! [`hoje`] sempre concordam.

use chrono::{Local, NaiveDate, NaiveDateTime};

/// Data de hoje no fuso local.
pub fn hoje() -> NaiveDate {
    Local::now().date_naive()
}

/// Data e hora de agora no fuso local.
pub fn agora() -> NaiveDateTime {
    Local::now().naive_local()
}

/// Data no formato brasileiro: `05/11/2026`.
pub fn data_br(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// Deslocamento do fuso local em relação ao UTC, no formato do PostgreSQL (`-03:00`).
pub fn fuso_local() -> String {
    formatar_fuso(Local::now().offset().local_minus_utc())
}

fn formatar_fuso(segundos: i32) -> String {
    let sinal = if segundos < 0 { '-' } else { '+' };
    let s = segundos.abs();
    format!("{sinal}{:02}:{:02}", s / 3600, (s % 3600) / 60)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn formatos() {
        assert_eq!(
            data_br(NaiveDate::from_ymd_opt(2026, 11, 5).unwrap()),
            "05/11/2026"
        );
        assert_eq!(formatar_fuso(-3 * 3600), "-03:00");
        assert_eq!(formatar_fuso(5 * 3600 + 30 * 60), "+05:30");
    }
}
