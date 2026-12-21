//! Testes sem banco da aba Vistorias (fase 31, F31-R01): o agrupamento, a ordem dos grupos, os totais e a
//! conferência do período. Dados fictícios.

use super::*;

fn dia(m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, d).unwrap()
}

/// Uma vistoria do equipamento `eq` do cliente `cli`, na obra `obra`.
fn v(
    id: i64,
    data: NaiveDate,
    eq: i64,
    cli: (i64, &str),
    obra: (i64, &str),
    nc: i64,
) -> VistoriaNaLista {
    VistoriaNaLista {
        id,
        codigo: format!("INS-2026-{id:04}"),
        data,
        equipamento_id: eq,
        equipamento: format!("Elevador {eq}"),
        tipo: "Elevador cremalheira".into(),
        parceiro_id: cli.0,
        cliente: cli.1.into(),
        obra_id: obra.0,
        obra: obra.1.into(),
        rt_nome: Some("Eng. Exemplo".into()),
        conformes: 10,
        nao_conformes: nc,
        nao_se_aplica: 1,
        pendencias_abertas: nc,
        pendencias_corrigidas: 1,
    }
}

/// A lista como o banco devolve: da mais nova para a mais antiga.
fn lista() -> Vec<VistoriaNaLista> {
    let zeta = (1, "Zeta Locações");
    let alfa = (2, "Ágape Locações");
    vec![
        v(4, dia(12, 10), 1, zeta, (10, "Obra Norte"), 0),
        v(3, dia(12, 2), 2, alfa, (11, "Obra Sul"), 2),
        v(2, dia(11, 20), 1, zeta, (11, "Obra Sul"), 1),
        v(1, dia(10, 5), 3, alfa, (10, "Obra Norte"), 0),
    ]
}

/// [F31-R01] por cliente: ordem alfabética sem acento ("Ágape" antes de "Zeta"); dentro, a mais nova primeiro.
#[test]
fn f31_r01_agrupar_por_cliente() {
    let g = agrupar(lista(), Agrupar::Cliente);
    let titulos: Vec<&str> = g.iter().map(|x| x.titulo.as_str()).collect();
    assert_eq!(titulos, ["Ágape Locações", "Zeta Locações"]);
    let ids: Vec<i64> = g[1].vistorias.iter().map(|x| x.id).collect();
    assert_eq!(ids, [4, 2]);
    assert_eq!(g[0].chave, "2");
}

/// [F31-R01] por obra, por equipamento (com o tipo) e por mês (o mais novo primeiro, "dezembro de 2026").
#[test]
fn f31_r01_agrupar_por_obra_equipamento_e_mes() {
    let obras = agrupar(lista(), Agrupar::Obra);
    assert_eq!(
        (
            obras.len(),
            obras[0].titulo.as_str(),
            obras[0].vistorias.len()
        ),
        (2, "Obra Norte", 2)
    );
    let eqs = agrupar(lista(), Agrupar::Equipamento);
    assert_eq!(eqs[0].titulo, "Elevador 1 (Elevador cremalheira)");
    assert_eq!(eqs[0].vistorias.len(), 2);
    let meses = agrupar(lista(), Agrupar::Mes);
    let titulos: Vec<&str> = meses.iter().map(|x| x.titulo.as_str()).collect();
    assert_eq!(
        titulos,
        ["dezembro de 2026", "novembro de 2026", "outubro de 2026"]
    );
    assert_eq!(meses[0].chave, "2026-12");
    assert!(agrupar(vec![], Agrupar::Mes).is_empty());
}

/// [F31-R01] os totais contam cada equipamento uma vez.
#[test]
fn f31_r01_totais() {
    let t = totais(&lista());
    assert_eq!(
        (
            t.vistorias,
            t.equipamentos,
            t.nao_conformes,
            t.pendencias_abertas,
            t.pendencias_corrigidas
        ),
        (4, 3, 3, 3, 4)
    );
}

/// [F31-R01] o período: o fim não vem antes do começo e tem até 5 anos; o agrupamento vazio é o cliente.
#[test]
fn f31_r01_conferir_periodo() {
    let f = |de, ate| FiltroVistorias {
        de,
        ate,
        parceiro_id: None,
        obra_id: None,
        equipamento_id: None,
        agrupar: Agrupar::default(),
    };
    assert!(conferir(&f(dia(12, 1), dia(12, 31))).is_ok());
    assert!(conferir(&f(dia(12, 1), dia(12, 1))).is_ok());
    assert!(conferir(&f(dia(12, 2), dia(12, 1))).is_err());
    assert!(conferir(&f(NaiveDate::from_ymd_opt(2019, 1, 1).unwrap(), dia(12, 1))).is_err());
    let lido: FiltroVistorias =
        serde_json::from_str(r#"{"de":"2026-12-01","ate":"2026-12-31"}"#).unwrap();
    assert_eq!(lido.agrupar, Agrupar::Cliente);
    assert_eq!(Agrupar::Mes.nome(), "mês");
}
