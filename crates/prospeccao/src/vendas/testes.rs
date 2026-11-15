//! Testes de vendas (sem banco).

use super::*;
use eng_sistema::config::ConfigVendas;
use rust_decimal::Decimal;

#[test]
fn forca_sem_referencia_vale_no_maximo_2() {
    assert_eq!(
        forca_efetiva(TipoMotivo::ObrigacaoFiscalizada, None, Some("NR-12")),
        5
    );
    assert_eq!(
        forca_efetiva(TipoMotivo::ObrigacaoFiscalizada, None, None),
        2
    );
    assert_eq!(
        forca_efetiva(TipoMotivo::ExigenciaTerceiro, Some(5), Some("contrato")),
        4
    );
    assert_eq!(forca_efetiva(TipoMotivo::Evento, None, None), 4);
    assert_eq!(forca_efetiva(TipoMotivo::SeriaBom, Some(3), None), 1);
}

#[test]
fn confianca_limita_vendas_e_faixa() {
    let ev = |v: &[(&str, i32)]| {
        v.iter()
            .map(|(a, b)| (a.to_string(), *b))
            .collect::<Vec<_>>()
    };
    assert_eq!(confianca(&[]), 20);
    assert_eq!(
        confianca(&ev(&[
            ("venda_propria", 15),
            ("venda_propria", 15),
            ("venda_propria", 15)
        ])),
        50
    );
    assert_eq!(confianca(&ev(&[("contra", -25)])), 0);
    assert_eq!(
        confianca(&ev(&[
            ("piloto_bom", 25),
            ("venda_propria", 15),
            ("pedido_orcamento", 10),
            ("conversa_dor", 10),
            ("fiscalizacao_noticia", 10),
            ("concorrente", 5),
            ("piloto_bom", 25)
        ])),
        100
    );
}

#[test]
fn potencial_e_prioridade() {
    let cfg = ConfigVendas::default();
    // 400 padarias × 3% × R$ 2.500 = R$ 30.000; confiança 30 → prioridade 9.000
    let c = calcular(
        &cfg,
        5,
        Some(400),
        Decimal::from(2500),
        None,
        &[("conversa_dor".into(), 10)],
    );
    assert_eq!(c.potencial, Decimal::from(30000));
    assert_eq!(c.confianca, 30);
    assert_eq!(c.prioridade, Decimal::from(9000));
    // taxa real substitui a esperada
    let c = calcular(
        &cfg,
        5,
        Some(400),
        Decimal::from(2500),
        Some(Decimal::new(1, 0)),
        &[],
    );
    assert_eq!(c.potencial, Decimal::from(10000));
    assert!(c.taxa_e_real);
}

#[test]
fn sugestao_do_piloto() {
    let cfg = ConfigVendas::default();
    let p = |abord, resp, prop| Placar {
        abordadas: abord,
        responderam: resp,
        propostas: prop,
        taxa_resposta_pct: if abord > 0 {
            resp as f64 * 100.0 / abord as f64
        } else {
            0.0
        },
        ..Default::default()
    };
    assert_eq!(
        sugerir(&cfg, &p(10, 2, 0), 25, 15, 1, false).0,
        "em_andamento"
    );
    assert_eq!(sugerir(&cfg, &p(25, 5, 1), 25, 15, 1, false).0, "escalar");
    assert_eq!(sugerir(&cfg, &p(25, 1, 0), 25, 15, 1, false).0, "abandonar");
    assert_eq!(sugerir(&cfg, &p(25, 3, 0), 25, 15, 1, false).0, "ajustar");
    assert_eq!(sugerir(&cfg, &p(5, 0, 0), 25, 15, 1, true).0, "abandonar");
}
