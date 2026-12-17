//! O tamanho e a pessoa das obras do CNO (fase 25, F25-R01), como no JF Obras: as faixas de m² da configuração
//! (o padrão é até 500, até 2.000 e acima), o recorte por m², a pessoa responsável (jurídica = com CNPJ no CNO,
//! física = sem) e a ordem da lista. Aqui só as regras; o SQL fica em `repositorio.rs`.

use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Uma faixa de tamanho pela área ("Pequena", até 500 m²).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct FaixaArea {
    /// O nome ("Pequena", "Média", "Grande").
    pub nome: String,
    /// Até quantos m² (vazio = sem limite: a última faixa).
    #[ts(optional = nullable)]
    pub ate: Option<f64>,
}

/// As faixas de quem ainda não mudou: pequena até 500 m², média até 2.000 m², grande acima.
pub fn faixas_padrao() -> Vec<FaixaArea> {
    vec![
        FaixaArea { nome: "Pequena".into(), ate: Some(500.0) },
        FaixaArea { nome: "Média".into(), ate: Some(2000.0) },
        FaixaArea { nome: "Grande".into(), ate: None },
    ]
}

/// Confere as faixas: de 1 a 8, nome de 1 a 30 letras, limites positivos e crescentes; a última fica sem limite.
pub fn conferir_faixas(faixas: Vec<FaixaArea>) -> Resultado<Vec<FaixaArea>> {
    let mut l: Vec<FaixaArea> = faixas
        .into_iter()
        .map(|f| FaixaArea { nome: f.nome.trim().to_string(), ate: f.ate })
        .collect();
    if l.is_empty() || l.len() > 8 {
        return Err(Erro::validacao("faixas", "De 1 a 8 faixas de tamanho"));
    }
    if let Some(ultima) = l.last_mut() {
        ultima.ate = None;
    }
    let mut anterior = 0.0;
    for (i, f) in l.iter().enumerate() {
        if !(1..=30).contains(&f.nome.chars().count()) {
            return Err(Erro::validacao("faixas", "Cada faixa precisa de um nome (até 30 letras)"));
        }
        match f.ate {
            Some(a) if a > anterior && a.is_finite() => anterior = a,
            None if i == l.len() - 1 => {}
            _ => return Err(Erro::validacao("faixas", "Os limites das faixas sobem de uma para a outra (em m²)")),
        }
    }
    Ok(l)
}

/// O `ORDER BY` da ordem pedida (padrão: o início mais novo, como antes da fase 25).
pub fn ordenacao(ordem: Option<&str>) -> &'static str {
    match ordem {
        Some("novas") => "o.encontrada_em DESC, o.cno",
        Some("maior_area") => "o.area DESC NULLS LAST, o.cno",
        Some("menor_area") => "o.area ASC NULLS LAST, o.cno",
        Some("responsavel") => "eng_norm(o.nome_empresarial) NULLS LAST, o.cno",
        Some("juridica_primeiro") => "(o.cnpj_responsavel IS NULL), o.inicio DESC NULLS LAST, o.cno",
        Some("fisica_primeiro") => "(o.cnpj_responsavel IS NOT NULL), o.inicio DESC NULLS LAST, o.cno",
        _ => "o.inicio DESC NULLS LAST, o.cno",
    }
}

/// A condição da pessoa responsável (vazio = as duas).
pub fn condicao_pessoa(pessoa: Option<&str>) -> &'static str {
    match pessoa {
        Some("juridica") => " AND o.cnpj_responsavel IS NOT NULL",
        Some("fisica") => " AND o.cnpj_responsavel IS NULL",
        _ => "",
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F25-R01] as faixas padrão, a última sem limite e a recusa dos limites fora de ordem.
    #[test]
    fn f25_r01_faixas_de_tamanho() {
        assert_eq!(conferir_faixas(faixas_padrao()).unwrap(), faixas_padrao());
        let mut l = faixas_padrao();
        l[2].ate = Some(99.0);
        assert_eq!(conferir_faixas(l).unwrap()[2].ate, None, "a última fica sem limite");
        let fora = vec![
            FaixaArea { nome: "A".into(), ate: Some(900.0) },
            FaixaArea { nome: "B".into(), ate: Some(100.0) },
            FaixaArea { nome: "C".into(), ate: None },
        ];
        assert!(conferir_faixas(fora).is_err());
        assert!(conferir_faixas(vec![]).is_err());
    }

    /// [F25-R01] a ordem e a pessoa viram SQL só de textos fixos (o pedido não entra no SQL).
    #[test]
    fn f25_r01_ordem_e_pessoa() {
        assert_eq!(ordenacao(None), "o.inicio DESC NULLS LAST, o.cno");
        assert_eq!(ordenacao(Some("maior_area")), "o.area DESC NULLS LAST, o.cno");
        assert_eq!(ordenacao(Some("'; DROP TABLE x")), "o.inicio DESC NULLS LAST, o.cno");
        assert_eq!(condicao_pessoa(Some("fisica")), " AND o.cnpj_responsavel IS NULL");
        assert_eq!(condicao_pessoa(Some("x")), "");
    }
}
