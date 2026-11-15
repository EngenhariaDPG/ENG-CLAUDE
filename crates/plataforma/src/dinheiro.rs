//! Dinheiro e números no formato brasileiro. Valores em `Decimal` (nunca `f64`); arredondamento
//! comercial (meio centavo para cima, longe do zero).
//!
//! ```
//! use eng_plataforma::dinheiro::{arredondar, reais, valor, milhar};
//! use rust_decimal::Decimal;
//! use std::str::FromStr;
//! let v = Decimal::from_str("1234567.885").unwrap();
//! assert_eq!(arredondar(v).to_string(), "1234567.89");
//! assert_eq!(reais(v), "R$ 1.234.567,89");
//! assert_eq!(valor(Decimal::from_str("-12.5").unwrap()), "-12,50");
//! assert_eq!(milhar(1234567), "1.234.567");
//! ```

use rust_decimal::{Decimal, RoundingStrategy};

/// Arredonda para centavos (0,005 vai para 0,01; -0,005 para -0,01).
pub fn arredondar(v: Decimal) -> Decimal {
    v.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// "1.234,56" (sem o símbolo; negativo com "-" na frente).
pub fn valor(v: Decimal) -> String {
    let v = arredondar(v);
    let neg = v < Decimal::ZERO;
    let s = format!("{:.2}", v.abs());
    let (int, dec) = s.split_once('.').unwrap_or((&s, "00"));
    format!("{}{},{dec}", if neg { "-" } else { "" }, agrupar(int))
}

/// "R$ 1.234,56" (negativo como "-R$ 1.234,56").
pub fn reais(v: Decimal) -> String {
    let s = valor(v);
    match s.strip_prefix('-') {
        Some(resto) => format!("-R$ {resto}"),
        None => format!("R$ {s}"),
    }
}

/// Inteiro com separador de milhar: 1234567 → "1.234.567".
pub fn milhar(n: u64) -> String {
    agrupar(&n.to_string())
}

/// Põe o ponto a cada três dígitos (da direita para a esquerda).
fn agrupar(digitos: &str) -> String {
    let mut out = String::with_capacity(digitos.len() + digitos.len() / 3);
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}
