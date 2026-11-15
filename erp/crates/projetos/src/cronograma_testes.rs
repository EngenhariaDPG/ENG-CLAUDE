//! Testes do cronograma: o calendário, a ida e a volta, o caminho crítico, os tipos de dependência,
//! o marco, os grupos, as datas reais, a linha de base e as recusas.

use super::*;

fn dia(m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, d).unwrap()
}

/// Uma etapa com id, nome, duração e "depende de" (termina → inicia, sem folga).
fn e(id: u32, dur: i32, dep: &[u32]) -> Etapa {
    Etapa {
        id,
        nome: format!("Etapa {id}"),
        duracao: dur,
        depende_de: dep
            .iter()
            .map(|&p| Dependencia {
                etapa: p,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

fn calc(l: &[Etapa]) -> Calculo {
    let l = conferir(l.to_vec()).unwrap();
    calcular(&l, Calendario::Uteis, dia(11, 16), dia(11, 16)).unwrap()
}

#[test]
fn dias_uteis_pulam_o_fim_de_semana() {
    let c = Calendario::Uteis;
    assert_eq!(
        c.data(c.indice(dia(11, 20)) + 1),
        dia(11, 23),
        "sexta + 1 = segunda"
    );
    assert_eq!(
        c.indice(dia(11, 21)),
        c.indice(dia(11, 23)),
        "sábado conta como a segunda"
    );
    for d in 1..=30 {
        let x = dia(11, d);
        if dia_util(x) {
            assert_eq!(c.data(c.indice(x)), x);
        }
    }
    let k = Calendario::Corridos;
    assert_eq!(k.data(k.indice(dia(11, 20)) + 1), dia(11, 21));
}

#[test]
fn caminho_critico_pela_maior_sequencia() {
    // A(3) → B(2) → D(1); A → C(1) → D: C tem 1 dia de folga
    let c = calc(&[e(1, 3, &[]), e(2, 2, &[1]), e(3, 1, &[1]), e(4, 1, &[2, 3])]);
    let datas: Vec<_> = c.etapas.iter().map(|x| (x.inicio, x.fim)).collect();
    assert_eq!(
        datas,
        [
            (dia(11, 16), dia(11, 18)),
            (dia(11, 19), dia(11, 20)),
            (dia(11, 19), dia(11, 19)),
            (dia(11, 23), dia(11, 23))
        ]
    );
    assert_eq!(
        c.etapas.iter().map(|x| x.critica).collect::<Vec<_>>(),
        [true, true, false, true]
    );
    assert_eq!(c.etapas[2].folga, 1);
    assert_eq!((c.inicio, c.fim), (Some(dia(11, 16)), Some(dia(11, 23))));
}

#[test]
fn marco_fica_no_ultimo_dia_da_anterior() {
    let c = calc(&[e(1, 5, &[]), e(2, 0, &[1])]);
    assert_eq!(
        (c.etapas[1].inicio, c.etapas[1].fim),
        (dia(11, 20), dia(11, 20))
    );
    let so = calc(&[e(1, 0, &[])]);
    assert_eq!(
        so.etapas[0].fim,
        dia(11, 16),
        "marco sem dependência fica no começo"
    );
}

#[test]
fn inicia_junto_termina_junto_e_folga() {
    let mut b = e(2, 2, &[]);
    b.depende_de = vec![Dependencia {
        etapa: 1,
        tipo: TipoDependencia::Ii,
        folga: 1,
    }];
    let mut c3 = e(3, 1, &[]);
    c3.depende_de = vec![Dependencia {
        etapa: 1,
        tipo: TipoDependencia::Tt,
        folga: 0,
    }];
    let mut d = e(4, 1, &[]);
    d.depende_de = vec![Dependencia {
        etapa: 1,
        tipo: TipoDependencia::Ti,
        folga: 2,
    }];
    let c = calc(&[e(1, 3, &[]), b, c3, d]);
    assert_eq!(c.etapas[1].inicio, dia(11, 17), "II + 1");
    assert_eq!(c.etapas[2].fim, dia(11, 18), "TT: termina junto");
    assert_eq!(
        c.etapas[3].inicio,
        dia(11, 23),
        "TI + 2 dias úteis: a outra termina na quarta; quinta e sexta de espera"
    );
}

#[test]
fn grupo_soma_as_de_dentro() {
    let mut g = e(1, 0, &[]);
    g.nome = "Campo".into();
    let mut a = e(2, 2, &[]);
    a.nivel = 1;
    a.percentual = 100;
    a.concluida_em = Some(dia(11, 17));
    a.iniciada_em = Some(dia(11, 16));
    let mut b = e(3, 2, &[2]);
    b.nivel = 1;
    let c = calc(&[g, a, b, e(4, 1, &[3])]);
    let x = &c.etapas[0];
    assert!(x.grupo);
    assert_eq!(
        (x.inicio, x.fim, x.percentual),
        (dia(11, 16), dia(11, 19), 50)
    );
    assert_eq!(c.etapas[3].inicio, dia(11, 20));
}

#[test]
fn datas_reais_movem_as_seguintes() {
    let mut a = e(1, 3, &[]);
    a.iniciada_em = Some(dia(11, 16));
    a.concluida_em = Some(dia(11, 24)); // atrasou: terminou na terça seguinte
    let c = calc(&[a, e(2, 2, &[1])]);
    assert_eq!(c.etapas[0].percentual, 100);
    assert_eq!(
        (c.etapas[1].inicio, c.etapas[1].fim),
        (dia(11, 25), dia(11, 26))
    );
}

#[test]
fn linha_de_base_e_atraso() {
    let l = conferir(vec![e(1, 3, &[]), e(2, 2, &[1])]).unwrap();
    let c = calcular(&l, Calendario::Uteis, dia(11, 16), dia(11, 16)).unwrap();
    let mut l = com_linha_base(l, &c);
    assert_eq!(l[1].base_fim, Some(dia(11, 20)));
    l[0].iniciada_em = Some(dia(11, 16));
    l[0].duracao = 5; // a primeira cresceu dois dias
    let c = calcular(&l, Calendario::Uteis, dia(11, 16), dia(11, 25)).unwrap();
    assert_eq!(c.etapas[1].desvio, Some(2));
    assert_eq!(c.desvio, Some(2));
    assert!(c.etapas[0].atrasada, "o fim (20/11) passou e não terminou");
    assert_eq!(c.atrasadas, 2, "a segunda (fim 24/11) também passou");
}

#[test]
fn recusas() {
    let circulo = vec![e(1, 1, &[2]), e(2, 1, &[1])];
    assert!(conferir(circulo)
        .unwrap_err()
        .to_string()
        .contains("círculo"));
    let mut g = vec![e(1, 0, &[]), e(2, 1, &[]), e(3, 1, &[1])];
    g[1].nivel = 1;
    assert!(conferir(g).is_err(), "depender de grupo");
    let mut pulo = vec![e(1, 1, &[]), e(2, 1, &[])];
    pulo[1].nivel = 2;
    assert!(conferir(pulo).is_err(), "recuo de dois de uma vez");
    let mut pct = e(1, 1, &[]);
    pct.percentual = 120;
    assert!(conferir(vec![pct]).is_err());
    assert!(
        conferir(vec![e(1, 1, &[9])]).is_err(),
        "depende de quem não existe"
    );
    assert!(
        conferir(vec![e(1, 1, &[]), e(1, 1, &[])]).is_err(),
        "id repetido"
    );
}
