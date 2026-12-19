//! Testes das regras das obras do CNO no Eng CRM (sem banco). Dados fictícios.

use super::*;

/// [F9-R03] a configuração: UF válida, cidade com nome, sem repetir (sem acento e sem maiúsculas), situações.
#[test]
fn f9_r03_configuracao() {
    let c = ConfigObrasCno {
        cidades: vec![
            CidadeCno {
                uf: "mg".into(),
                nome: " Juiz de Fora ".into(),
            },
            CidadeCno {
                uf: "MG".into(),
                nome: "JUIZ DE FORA".into(),
            },
        ],
        situacoes: vec![Situacao::Ativa, Situacao::Ativa],
        meses: 500,
        faixas: faixas::faixas_padrao(),
    }
    .conferir()
    .unwrap();
    assert_eq!(
        c.cidades,
        [CidadeCno {
            uf: "MG".into(),
            nome: "Juiz de Fora".into()
        }],
        "a repetida sai"
    );
    assert_eq!(c.situacoes, [Situacao::Ativa]);
    assert_eq!(c.meses, 240);
    let sem_uf = ConfigObrasCno {
        cidades: vec![CidadeCno {
            uf: "XX".into(),
            nome: "Lugar".into(),
        }],
        ..Default::default()
    };
    assert!(sem_uf.conferir().is_err());
    let sem_situacao = ConfigObrasCno {
        situacoes: vec![],
        ..Default::default()
    };
    assert!(sem_situacao.conferir().is_err());
    assert_eq!(situacao_texto(Situacao::Paralisada), "paralisada");
}

/// [F30-R01] o padrão é qualquer início (como no JF Obras); a configuração gravada sem os meses também.
#[test]
fn f30_r01_padrao_qualquer_inicio() {
    assert_eq!(ConfigObrasCno::default().meses, 0);
    let c: ConfigObrasCno = serde_json::from_str(r#"{"cidades":[],"situacoes":["ativa"]}"#).unwrap();
    assert_eq!(c.meses, 0);
}
