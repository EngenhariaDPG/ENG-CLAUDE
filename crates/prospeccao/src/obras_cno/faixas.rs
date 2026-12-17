//! O tamanho e a pessoa das obras do CNO (fase 25, F25-R01), como no JF Obras: as faixas de m² da configuração
//! (o padrão é até 500, até 2.000 e acima), o recorte por m², a pessoa responsável (jurídica = com CNPJ no CNO,
//! física = sem) e a ordem da lista. Aqui só as regras; o SQL fica em `repositorio.rs`.

use eng_plataforma::erro::Resultado;
pub use eng_plataforma::faixas::Faixa as FaixaArea;
use eng_plataforma::faixas::{self, faixa};

/// As faixas de quem ainda não mudou: pequena até 500 m², média até 2.000 m², grande acima.
pub fn faixas_padrao() -> Vec<FaixaArea> {
    vec![
        faixa("Pequena", Some(500.0)),
        faixa("Média", Some(2000.0)),
        faixa("Grande", None),
    ]
}

/// Confere as faixas de m² (as regras são as de `eng_plataforma::faixas`).
pub fn conferir_faixas(l: Vec<FaixaArea>) -> Resultado<Vec<FaixaArea>> {
    faixas::conferir("faixas", "m²", l)
}

/// O `ORDER BY` da ordem pedida (padrão: o início mais novo, como antes da fase 25).
pub fn ordenacao(ordem: Option<&str>) -> &'static str {
    match ordem {
        Some("novas") => "o.encontrada_em DESC, o.cno",
        Some("maior_area") => "o.area DESC NULLS LAST, o.cno",
        Some("menor_area") => "o.area ASC NULLS LAST, o.cno",
        Some("responsavel") => "eng_norm(o.nome_empresarial) NULLS LAST, o.cno",
        Some("juridica_primeiro") => {
            "(o.cnpj_responsavel IS NULL), o.inicio DESC NULLS LAST, o.cno"
        }
        Some("fisica_primeiro") => {
            "(o.cnpj_responsavel IS NOT NULL), o.inicio DESC NULLS LAST, o.cno"
        }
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
        assert_eq!(
            conferir_faixas(l).unwrap()[2].ate,
            None,
            "a última fica sem limite"
        );
        let fora = vec![
            FaixaArea {
                nome: "A".into(),
                ate: Some(900.0),
            },
            FaixaArea {
                nome: "B".into(),
                ate: Some(100.0),
            },
            FaixaArea {
                nome: "C".into(),
                ate: None,
            },
        ];
        assert!(conferir_faixas(fora).is_err());
        assert!(conferir_faixas(vec![]).is_err());
    }

    /// [F25-R01] a ordem e a pessoa viram SQL só de textos fixos (o pedido não entra no SQL).
    #[test]
    fn f25_r01_ordem_e_pessoa() {
        assert_eq!(ordenacao(None), "o.inicio DESC NULLS LAST, o.cno");
        assert_eq!(
            ordenacao(Some("maior_area")),
            "o.area DESC NULLS LAST, o.cno"
        );
        assert_eq!(
            ordenacao(Some("'; DROP TABLE x")),
            "o.inicio DESC NULLS LAST, o.cno"
        );
        assert_eq!(
            condicao_pessoa(Some("fisica")),
            " AND o.cnpj_responsavel IS NULL"
        );
        assert_eq!(condicao_pessoa(Some("x")), "");
    }
}
