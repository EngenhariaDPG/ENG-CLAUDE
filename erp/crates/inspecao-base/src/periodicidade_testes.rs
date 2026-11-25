//! Testes da periodicidade [F8-R02] (7 dias, 2 semanas, 1 mês, o fim do mês, a saída da obra) e da
//! situação do prazo [F8-R03] (atrasada, dentro do aviso, depois).

use super::*;

fn dia(m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, d).unwrap()
}

fn p(numero: i32, unidade: Unidade) -> Periodicidade {
    Periodicidade { numero, unidade }
}

/// [F8-R02] sem inspeção feita, a próxima conta da liberação inicial.
#[test]
fn f8_r02_conta_da_liberacao_inicial() {
    let lib = dia(11, 10);
    assert_eq!(
        proxima(p(7, Unidade::Dias), lib, None, None),
        Some(dia(11, 17))
    );
    assert_eq!(
        proxima(p(2, Unidade::Semanas), lib, None, None),
        Some(dia(11, 24))
    );
    assert_eq!(
        proxima(p(1, Unidade::Meses), lib, None, None),
        Some(dia(12, 10))
    );
    assert_eq!(
        Periodicidade::default(),
        p(1, Unidade::Meses),
        "o padrão é 1 mês"
    );
}

/// [F8-R02] com uma inspeção feita, a próxima conta da última.
#[test]
fn f8_r02_conta_da_ultima_inspecao() {
    let lib = dia(11, 10);
    let mes = p(1, Unidade::Meses);
    assert_eq!(
        proxima(mes, lib, Some(dia(12, 12)), None),
        Some(NaiveDate::from_ymd_opt(2027, 1, 12).unwrap())
    );
    assert_eq!(
        proxima(p(7, Unidade::Dias), lib, Some(dia(11, 18)), None),
        Some(dia(11, 25))
    );
    // uma inspeção anotada antes da liberação não puxa o prazo para trás
    assert_eq!(proxima(mes, lib, Some(dia(11, 1)), None), Some(dia(12, 10)));
}

/// [F8-R02] o mês soma pelo calendário: 31/01 mais 1 mês é o último dia de fevereiro.
#[test]
fn f8_r02_fim_do_mes() {
    assert_eq!(
        proxima(p(1, Unidade::Meses), dia(1, 31), None, None),
        Some(dia(2, 28))
    );
    assert_eq!(
        proxima(p(3, Unidade::Meses), dia(1, 31), None, None),
        Some(dia(4, 30))
    );
}

/// [F8-R02] fora da obra, não há próxima inspeção.
#[test]
fn f8_r02_para_quando_sai_da_obra() {
    assert_eq!(
        proxima(
            p(1, Unidade::Meses),
            dia(11, 10),
            Some(dia(12, 10)),
            Some(dia(12, 20))
        ),
        None
    );
}

/// [F8-R02] a periodicidade vai de 1 a 999 e se escreve para a tela.
#[test]
fn f8_r02_conferir_e_texto() {
    assert!(p(0, Unidade::Dias).conferir().is_err());
    assert!(p(1000, Unidade::Dias).conferir().is_err());
    assert!(p(15, Unidade::Dias).conferir().is_ok());
    assert_eq!(p(1, Unidade::Meses).texto(), "a cada 1 mês");
    assert_eq!(p(2, Unidade::Semanas).texto(), "a cada 2 semanas");
    assert_eq!(p(7, Unidade::Dias).texto(), "a cada 7 dias");
}

/// [F8-R03] atrasada antes de hoje; dentro do aviso (7 dias por padrão) é próxima; depois, azul.
#[test]
fn f8_r03_situacao_do_prazo() {
    let hoje = dia(11, 22);
    assert_eq!(situacao(dia(11, 21), hoje, 7), Situacao::Atrasada);
    assert_eq!(
        situacao(dia(11, 22), hoje, 7),
        Situacao::Proxima,
        "vence hoje"
    );
    assert_eq!(
        situacao(dia(11, 29), hoje, 7),
        Situacao::Proxima,
        "o sétimo dia ainda avisa"
    );
    assert_eq!(situacao(dia(11, 30), hoje, 7), Situacao::Depois);
    // o aviso muda nos ajustes (F8-R09)
    assert_eq!(situacao(dia(11, 30), hoje, 10), Situacao::Proxima);
    assert_eq!(situacao(dia(11, 23), hoje, 0), Situacao::Depois);
}

/// [F8-R03] o calendário do mês mostra os ciclos seguintes dentro do mês.
#[test]
fn f8_r03_datas_no_periodo() {
    let semana = p(7, Unidade::Dias);
    assert_eq!(
        datas_no_periodo(dia(11, 3), semana, dia(11, 1), dia(11, 30)),
        [dia(11, 3), dia(11, 10), dia(11, 17), dia(11, 24)]
    );
    assert_eq!(
        datas_no_periodo(dia(10, 27), semana, dia(11, 1), dia(11, 30)),
        [dia(11, 3), dia(11, 10), dia(11, 17), dia(11, 24)]
    );
    assert_eq!(
        datas_no_periodo(dia(11, 10), p(1, Unidade::Meses), dia(11, 1), dia(11, 30)),
        [dia(11, 10)]
    );
    assert!(datas_no_periodo(dia(12, 10), semana, dia(11, 1), dia(11, 30)).is_empty());
}
