//! Faixas de valor com nome (fase 25): "Pequena, até 500 m²", "Até R$ 100 mil". A última faixa não tem limite. O Eng
//! CRM usa nas obras do CNO (m²) e no capital social das campanhas; o JF Obras, na área das obras. A tela mostra o
//! nome e filtra pelo recorte de cada faixa: acima do limite da anterior, até o limite dela.

use crate::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Uma faixa: o nome e até quanto vai.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct Faixa {
    /// O nome ("Pequena", "Até R$ 100 mil").
    pub nome: String,
    /// Até quanto (vazio = sem limite: a última faixa).
    #[ts(optional = nullable)]
    pub ate: Option<f64>,
}

/// Uma faixa pelo nome e pelo limite (para as listas padrão).
pub fn faixa(nome: &str, ate: Option<f64>) -> Faixa {
    Faixa {
        nome: nome.into(),
        ate,
    }
}

/// Confere as faixas do `campo`: de 1 a 8, nome de 1 a 30 letras, limites positivos e crescentes; a última fica
/// sem limite. `unidade` entra na mensagem ("m²", "R$").
pub fn conferir(campo: &str, unidade: &str, faixas: Vec<Faixa>) -> Resultado<Vec<Faixa>> {
    let mut l: Vec<Faixa> = faixas
        .into_iter()
        .map(|f| Faixa {
            nome: f.nome.trim().to_string(),
            ate: f.ate,
        })
        .collect();
    if l.is_empty() || l.len() > 8 {
        return Err(Erro::validacao(campo, "De 1 a 8 faixas"));
    }
    if let Some(ultima) = l.last_mut() {
        ultima.ate = None;
    }
    let mut anterior = 0.0;
    for (i, f) in l.iter().enumerate() {
        if !(1..=30).contains(&f.nome.chars().count()) {
            return Err(Erro::validacao(
                campo,
                "Cada faixa precisa de um nome (até 30 letras)",
            ));
        }
        match f.ate {
            Some(a) if a > anterior && a.is_finite() => anterior = a,
            None if i == l.len() - 1 => {}
            _ => {
                return Err(Erro::validacao(
                    campo,
                    format!("Os limites das faixas sobem de uma para a outra (em {unidade})"),
                ))
            }
        }
    }
    Ok(l)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F25-R01] [F25-R02] a última fica sem limite; limites fora de ordem, nome vazio e lista vazia são recusados.
    #[test]
    fn f25_r02_conferir_faixas() {
        let l = vec![
            faixa("P", Some(500.0)),
            faixa("M", Some(2000.0)),
            faixa("G", Some(9.0)),
        ];
        assert_eq!(conferir("faixas", "m²", l).unwrap()[2].ate, None);
        assert!(conferir(
            "faixas",
            "m²",
            vec![
                faixa("A", Some(900.0)),
                faixa("B", Some(100.0)),
                faixa("C", None)
            ]
        )
        .is_err());
        assert!(conferir("faixas", "m²", vec![faixa(" ", None)]).is_err());
        assert!(conferir("faixas", "m²", vec![]).is_err());
    }
}
