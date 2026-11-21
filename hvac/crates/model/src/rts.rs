//! Parâmetros do método RTS (Radiant Time Series, ASHRAE Fundamentals, capítulo de carga térmica).
//!
//! O RTS separa cada ganho de calor em parte convectiva (vira carga na hora) e parte radiante (é
//! absorvida pelas superfícies e vira carga nas horas seguintes, pela série RTS do ambiente). A
//! condução pelas paredes e coberturas chega atrasada pela série CTS da construção. Tudo o que o
//! método usa e não está no resto do projeto fica aqui, editável.
//!
//! As séries de fábrica são **geradas** por [`serie_rts`] e [`serie_cts`] (decaimento exponencial e
//! atraso em forma de gama) para construção leve, média e pesada — uma aproximação das tabelas da
//! ASHRAE, marcada para conferir. Quem tem as séries da ASHRAE para a construção da obra digita no
//! lugar.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Peso da construção (escolhe as séries de fábrica).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PesoConstrucao {
    /// Leve (dry-wall, steel frame, forro leve).
    Leve,
    /// Média (alvenaria comum, laje).
    #[default]
    Media,
    /// Pesada (concreto maciço, paredes grossas).
    Pesada,
}

/// Os parâmetros do RTS de um projeto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct ParametrosRts {
    /// Latitude (graus; negativa ao sul do equador).
    pub latitude_graus: f64,
    /// Mês do dia de projeto (1 a 12).
    pub mes: u8,
    /// Amplitude diária da temperatura externa (°C): a máxima é a TBS externa do projeto.
    pub amplitude_c: f64,
    /// Número de claridade do céu (1 = céu limpo padrão).
    pub claridade: f64,
    /// Refletância do solo.
    pub refletancia_solo: f64,
    /// Absortância solar das paredes externas.
    pub absortancia_parede: f64,
    /// Absortância solar das coberturas.
    pub absortancia_cobertura: f64,
    /// Fator solar (SHGC) do vidro com a proteção. `None` = 0,87 × fator de proteção do Carrier.
    pub shgc: Option<f64>,
    /// Peso da construção (séries de fábrica).
    pub peso: PesoConstrucao,
    /// Série RTS não solar (24 valores somando 1). Vazia = a de fábrica do peso.
    pub rts_nao_solar: Vec<f64>,
    /// Série RTS solar (24 valores somando 1). Vazia = a de fábrica do peso.
    pub rts_solar: Vec<f64>,
    /// Série CTS das paredes (24 valores somando 1). Vazia = a de fábrica do peso.
    pub cts_parede: Vec<f64>,
    /// Série CTS das coberturas (24 valores somando 1). Vazia = a de fábrica do peso.
    pub cts_cobertura: Vec<f64>,
    /// Frações radiantes: pessoas (sensível), iluminação, equipamentos, condução de paredes,
    /// de coberturas e de vidros.
    pub radiante_pessoas: f64,
    /// Iluminação.
    pub radiante_iluminacao: f64,
    /// Equipamentos.
    pub radiante_equipamentos: f64,
    /// Condução das paredes.
    pub radiante_parede: f64,
    /// Condução das coberturas.
    pub radiante_cobertura: f64,
    /// Condução dos vidros.
    pub radiante_vidro: f64,
    /// As séries foram conferidas pelo responsável técnico?
    pub conferido: bool,
}

impl Default for ParametrosRts {
    fn default() -> Self {
        ParametrosRts {
            latitude_graus: -20.0,
            mes: 2,
            amplitude_c: 10.0,
            claridade: 1.0,
            refletancia_solo: 0.2,
            absortancia_parede: 0.7,
            absortancia_cobertura: 0.7,
            shgc: None,
            peso: PesoConstrucao::Media,
            rts_nao_solar: Vec::new(),
            rts_solar: Vec::new(),
            cts_parede: Vec::new(),
            cts_cobertura: Vec::new(),
            radiante_pessoas: 0.6,
            radiante_iluminacao: 0.67,
            radiante_equipamentos: 0.2,
            radiante_parede: 0.46,
            radiante_cobertura: 0.6,
            radiante_vidro: 0.46,
            conferido: false,
        }
    }
}

/// Normaliza uma série para somar 1.
fn normalizar(mut v: Vec<f64>) -> Vec<f64> {
    let s: f64 = v.iter().sum();
    if s > 0.0 {
        v.iter_mut().for_each(|x| *x /= s);
    }
    v
}

/// Série RTS gerada: `f0` na primeira hora e o resto caindo como `a^n`.
pub fn serie_rts(peso: PesoConstrucao) -> Vec<f64> {
    let (f0, a): (f64, f64) = match peso {
        PesoConstrucao::Leve => (0.53, 0.5),
        PesoConstrucao::Media => (0.45, 0.65),
        PesoConstrucao::Pesada => (0.35, 0.82),
    };
    let resto: Vec<f64> = (1..24).map(|n| a.powi(n - 1)).collect();
    let soma: f64 = resto.iter().sum();
    let mut v = vec![f0];
    v.extend(resto.iter().map(|x| (1.0 - f0) * x / soma));
    normalizar(v)
}

/// Série CTS gerada: atraso em forma de gama `n^k · e^(−n/τ)`, com um pouco já na hora zero.
pub fn serie_cts(peso: PesoConstrucao, cobertura: bool) -> Vec<f64> {
    let (k, tau) = match (peso, cobertura) {
        (PesoConstrucao::Leve, _) => (1.0, 1.0),
        (PesoConstrucao::Media, false) => (2.0, 2.5),
        (PesoConstrucao::Media, true) => (1.5, 2.0),
        (PesoConstrucao::Pesada, _) => (3.0, 3.5),
    };
    normalizar(
        (0..24)
            .map(|n| (n as f64 + 0.3).powf(k) * (-(n as f64) / tau).exp())
            .collect(),
    )
}

impl ParametrosRts {
    fn ou(serie: &[f64], fabrica: impl FnOnce() -> Vec<f64>) -> Vec<f64> {
        if serie.len() == 24 {
            normalizar(serie.to_vec())
        } else {
            fabrica()
        }
    }

    /// A série RTS não solar em uso.
    pub fn rts_nao_solar_efetiva(&self) -> Vec<f64> {
        Self::ou(&self.rts_nao_solar, || serie_rts(self.peso))
    }

    /// A série RTS solar em uso.
    pub fn rts_solar_efetiva(&self) -> Vec<f64> {
        Self::ou(&self.rts_solar, || serie_rts(self.peso))
    }

    /// A série CTS das paredes em uso.
    pub fn cts_parede_efetiva(&self) -> Vec<f64> {
        Self::ou(&self.cts_parede, || serie_cts(self.peso, false))
    }

    /// A série CTS das coberturas em uso.
    pub fn cts_cobertura_efetiva(&self) -> Vec<f64> {
        Self::ou(&self.cts_cobertura, || serie_cts(self.peso, true))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn series_somam_um_e_pesada_espalha_mais() {
        for p in [
            PesoConstrucao::Leve,
            PesoConstrucao::Media,
            PesoConstrucao::Pesada,
        ] {
            for s in [serie_rts(p), serie_cts(p, false), serie_cts(p, true)] {
                assert_eq!(s.len(), 24);
                assert!((s.iter().sum::<f64>() - 1.0).abs() < 1e-12);
            }
        }
        assert!(serie_rts(PesoConstrucao::Leve)[0] > serie_rts(PesoConstrucao::Pesada)[0]);
        // a CTS da parede pesada tem o pico depois da leve
        let pico = |s: Vec<f64>| {
            s.iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .unwrap()
                .0
        };
        assert!(
            pico(serie_cts(PesoConstrucao::Pesada, false))
                > pico(serie_cts(PesoConstrucao::Leve, false))
        );
    }

    #[test]
    fn serie_digitada_vale_no_lugar_da_de_fabrica() {
        let mut p = ParametrosRts::default();
        let mut s = vec![0.0; 24];
        s[0] = 2.0;
        p.rts_nao_solar = s;
        assert_eq!(p.rts_nao_solar_efetiva()[0], 1.0);
    }
}
