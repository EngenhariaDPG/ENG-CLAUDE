//! Composição do preço da proposta (2.9, ADR 0017) — a conta interna que não sai no documento.
//!
//! custo = horas × custo da hora + despesas diretas (deslocamento, ART, terceiros…)
//! preço sugerido = custo ÷ (1 − impostos − margem)        (impostos e margem sobre o preço)
//! lucro do preço proposto = preço − impostos sobre o preço − custo

use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Horas de uma etapa do serviço (levantamento, cálculo, desenho…)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct HorasEtapa {
    /// Nome da etapa.
    pub etapa: String,
    /// Horas da etapa.
    #[ts(as = "eng_plataforma::comando::Numero")]
    pub horas: Decimal,
}

/// Despesa direta do serviço (viagem, ART, material…)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Despesa {
    /// O que é.
    pub descricao: String,
    /// Valor.
    #[ts(as = "eng_plataforma::comando::Numero")]
    pub valor: Decimal,
}

/// Composição do preço: horas por etapa, despesas, impostos e margem.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Composicao {
    /// Horas por etapa.
    pub horas: Vec<HorasEtapa>,
    /// Custo da hora desta proposta; vazio = o do escritório (Configurações).
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub custo_hora: Option<Decimal>,
    /// Despesas diretas.
    pub despesas: Vec<Despesa>,
    /// % de impostos sobre o valor da nota (ex.: Simples Nacional).
    #[ts(as = "eng_plataforma::comando::Numero")]
    pub impostos_pct: Decimal,
    /// % de margem desejada sobre o preço.
    #[ts(as = "eng_plataforma::comando::Numero")]
    pub margem_pct: Decimal,
}

/// O preço calculado a partir da composição.
#[derive(Debug, Clone, Serialize, PartialEq, TS)]
pub struct Precificacao {
    /// Total de horas.
    #[ts(type = "string")]
    pub horas: Decimal,
    /// Custo da hora do escritório.
    #[ts(type = "string")]
    pub custo_hora: Decimal,
    /// Custo das horas (horas × custo da hora)
    #[ts(type = "string")]
    pub custo_horas: Decimal,
    /// Total das despesas.
    #[ts(type = "string")]
    pub despesas: Decimal,
    /// Custo total (horas mais despesas)
    #[ts(type = "string")]
    pub custo_total: Decimal,
    /// Impostos (% sobre o preço)
    #[ts(type = "string")]
    pub impostos_pct: Decimal,
    /// Margem de lucro (% sobre o preço)
    #[ts(type = "string")]
    pub margem_pct: Decimal,
    /// Nulo quando impostos + margem ≥ 100%.
    #[ts(type = "string | null")]
    pub preco_sugerido: Option<Decimal>,
    /// O preço que está na proposta.
    #[ts(type = "string")]
    pub preco: Decimal,
    /// Impostos em reais.
    #[ts(type = "string")]
    pub impostos: Decimal,
    /// Lucro em reais.
    #[ts(type = "string")]
    pub lucro: Decimal,
    /// Lucro ÷ preço (nulo sem preço).
    #[ts(type = "string | null")]
    pub margem_real_pct: Option<Decimal>,
    /// O preço não paga nem o custo e os impostos.
    pub prejuizo: bool,
}

fn r2(v: Decimal) -> Decimal {
    v.round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointAwayFromZero)
}

/// Confere a composição (sem números negativos) e devolve a conferida.
pub fn validar(c: &Composicao) -> Resultado<Composicao> {
    let cem = Decimal::from(100);
    let mut c = c.clone();
    c.horas
        .retain(|h| !h.etapa.trim().is_empty() || h.horas > Decimal::ZERO);
    c.despesas
        .retain(|d| !d.descricao.trim().is_empty() || d.valor > Decimal::ZERO);
    if c.horas.len() > 50 || c.despesas.len() > 50 {
        return Err(Erro::validacao("composicao", "Linhas demais"));
    }
    for h in &mut c.horas {
        h.etapa = h.etapa.trim().chars().take(120).collect();
        if h.horas < Decimal::ZERO || h.horas > Decimal::from(100_000) {
            return Err(Erro::validacao("horas", "Horas inválidas"));
        }
    }
    for d in &mut c.despesas {
        d.descricao = d.descricao.trim().chars().take(120).collect();
        if d.valor < Decimal::ZERO {
            return Err(Erro::validacao("despesas", "Despesa não pode ser negativa"));
        }
    }
    if c.custo_hora.is_some_and(|v| v < Decimal::ZERO) {
        return Err(Erro::validacao("custo_hora", "Custo da hora inválido"));
    }
    for (nome, v) in [
        ("impostos_pct", c.impostos_pct),
        ("margem_pct", c.margem_pct),
    ] {
        if v < Decimal::ZERO || v >= cem {
            return Err(Erro::validacao(nome, "Use um percentual entre 0 e 99"));
        }
    }
    Ok(c)
}

/// Faz a conta. `custo_hora_escritorio` vale quando a composição não traz o seu.
pub fn calcular(
    c: &Composicao,
    custo_hora_escritorio: Option<Decimal>,
    preco: Decimal,
) -> Precificacao {
    let cem = Decimal::from(100);
    let horas: Decimal = c.horas.iter().map(|h| h.horas).sum();
    let custo_hora = c.custo_hora.or(custo_hora_escritorio).unwrap_or_default();
    let custo_horas = r2(horas * custo_hora);
    let despesas = r2(c.despesas.iter().map(|d| d.valor).sum());
    let custo_total = custo_horas + despesas;
    let fator = Decimal::ONE - (c.impostos_pct + c.margem_pct) / cem;
    let preco_sugerido = (fator > Decimal::ZERO).then(|| r2(custo_total / fator));
    let impostos = r2(preco * c.impostos_pct / cem);
    let lucro = preco - impostos - custo_total;
    Precificacao {
        horas,
        custo_hora,
        custo_horas,
        despesas,
        custo_total,
        impostos_pct: c.impostos_pct,
        margem_pct: c.margem_pct,
        preco_sugerido,
        preco,
        impostos,
        lucro,
        margem_real_pct: (preco > Decimal::ZERO).then(|| (lucro * cem / preco).round_dp(1)),
        prejuizo: lucro < Decimal::ZERO,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn preco_sugerido_e_margem_real() {
        let c = Composicao {
            horas: vec![
                HorasEtapa {
                    etapa: "Visita".into(),
                    horas: dec!(4),
                },
                HorasEtapa {
                    etapa: "Cálculo e desenho".into(),
                    horas: dec!(16),
                },
            ],
            custo_hora: None,
            despesas: vec![
                Despesa {
                    descricao: "Deslocamento".into(),
                    valor: dec!(150),
                },
                Despesa {
                    descricao: "ART".into(),
                    valor: dec!(99.64),
                },
            ],
            impostos_pct: dec!(6),
            margem_pct: dec!(30),
        };
        let p = calcular(&c, Some(dec!(150)), dec!(6000));
        assert_eq!(p.horas, dec!(20));
        assert_eq!(p.custo_horas, dec!(3000));
        assert_eq!(p.custo_total, dec!(3249.64));
        // 3249,64 / 0,64
        assert_eq!(p.preco_sugerido, Some(dec!(5077.56)));
        assert_eq!(p.impostos, dec!(360));
        assert_eq!(p.lucro, dec!(2390.36));
        assert_eq!(p.margem_real_pct, Some(dec!(39.8)));
        assert!(!p.prejuizo);
        let p = calcular(&c, Some(dec!(150)), dec!(3000));
        assert!(p.prejuizo);
        // custo da hora próprio da proposta vale mais que o do escritório
        let c2 = Composicao {
            custo_hora: Some(dec!(100)),
            ..c.clone()
        };
        assert_eq!(
            calcular(&c2, Some(dec!(150)), dec!(1)).custo_horas,
            dec!(2000)
        );
        assert!(validar(&Composicao {
            margem_pct: dec!(100),
            ..c
        })
        .is_err());
    }
}
