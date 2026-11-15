//! As parcelas previstas do contrato: as datas (competência e vencimento) e a geração a partir do
//! plano de pagamento. Funções puras, testáveis sem banco.
//!
//! **Competência** é o mês do serviço, guardada como o dia 1 do mês. No recorrente, as competências
//! saem de uma grade fixa a partir do mês do início, de `periodicidade_meses` em
//! `periodicidade_meses` meses, enquanto couberem na vigência (um pedaço de mês conta como um mês).
//! Renovar ou mudar o prazo é só recalcular a grade com o fim novo: as competências que já existem
//! continuam as mesmas.

use crate::modelo::{DadosContrato, Retencoes, TipoContrato};
use chrono::{Datelike, Months, NaiveDate};
use eng_plataforma::dinheiro::arredondar;
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Uma parcela a gravar (ou a mostrar na prévia antes de ativar).
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct NovaParcela {
    /// O que é ("PMOC do bloco B — nov/2026", "Entrada").
    pub descricao: String,
    /// O mês do serviço (só nas do período do recorrente).
    pub competencia: Option<NaiveDate>,
    /// Vencimento (vazio = sem data ainda).
    pub vencimento: Option<NaiveDate>,
    /// Valor.
    #[ts(type = "string")]
    pub valor: Decimal,
}

/// Uma parcela gravada.
#[derive(Debug, Clone, PartialEq, Serialize, TS, sqlx::FromRow)]
pub struct Parcela {
    /// Id.
    pub id: i64,
    /// O que é.
    pub descricao: String,
    /// O mês do serviço (só nas do período do recorrente).
    pub competencia: Option<NaiveDate>,
    /// Vencimento (vazio = sem data ainda).
    pub vencimento: Option<NaiveDate>,
    /// Valor.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// `prevista` ou `cancelada` (o Financeiro acrescenta `faturada` e `paga`).
    pub status: String,
    /// De onde veio: `contrato`, `aditivo` ou `renovacao`.
    pub origem: String,
}

impl Parcela {
    /// Ainda prevista (nem cancelada nem, no futuro, faturada).
    pub fn prevista(&self) -> bool {
        self.status == "prevista"
    }
}

/// O que fazer com uma parcela quando o contrato termina.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destino {
    /// Deixa de valer.
    Cancelar,
    /// Vence na data do encerramento (a "na entrega" do serviço concluído).
    Vencer(NaiveDate),
}

/// O que acontece com as parcelas previstas quando o contrato termina em `em`:
///
/// - as do período com competência depois do mês de `em` são canceladas (o serviço não acontece);
/// - **encerrado**: a combinada sem data ("na entrega") passa a vencer em `em`; as com data ficam;
/// - **cancelado**: a combinada sem data ou que vence depois de `em` é cancelada.
pub fn ao_terminar(parcelas: &[Parcela], cancelado: bool, em: NaiveDate) -> Vec<(i64, Destino)> {
    let mes = primeiro_dia(em);
    parcelas
        .iter()
        .filter(|p| p.prevista())
        .filter_map(|p| match (p.competencia, p.vencimento) {
            (Some(c), _) if c > mes => Some((p.id, Destino::Cancelar)),
            (Some(_), _) => None,
            (None, None) if cancelado => Some((p.id, Destino::Cancelar)),
            (None, None) => Some((p.id, Destino::Vencer(em))),
            (None, Some(v)) if cancelado && v > em => Some((p.id, Destino::Cancelar)),
            (None, Some(_)) => None,
        })
        .collect()
}

/// As parcelas previstas do período que ficam fora da vigência nova (competência depois da última
/// competência da grade nova): o aditivo que encurta o prazo as cancela.
pub fn fora_da_vigencia(parcelas: &[Parcela], grade: &[NaiveDate]) -> Vec<i64> {
    let Some(ultima) = grade.last() else {
        return Vec::new();
    };
    parcelas
        .iter()
        .filter(|p| p.prevista() && p.competencia.is_some_and(|c| c > *ultima))
        .map(|p| p.id)
        .collect()
}

/// As parcelas previstas do período com competência a partir do mês de `desde`: as que mudam de
/// valor num aditivo de valor ou num reajuste.
pub fn do_periodo_desde(parcelas: &[Parcela], desde: NaiveDate) -> Vec<&Parcela> {
    let mes = primeiro_dia(desde);
    parcelas
        .iter()
        .filter(|p| p.prevista() && p.competencia.is_some_and(|c| c >= mes))
        .collect()
}

/// A última competência prevista (a renovação e o aditivo de prazo continuam dela).
pub fn ultima_competencia(parcelas: &[Parcela]) -> Option<NaiveDate> {
    parcelas
        .iter()
        .filter(|p| p.prevista())
        .filter_map(|p| p.competencia)
        .max()
}

/// `d` mais `n` meses (negativo volta); o dia que não existe no mês vira o último (31/01 + 1 = 28/02).
pub fn somar_meses(d: NaiveDate, n: i32) -> Option<NaiveDate> {
    if n >= 0 {
        d.checked_add_months(Months::new(n as u32))
    } else {
        d.checked_sub_months(Months::new(n.unsigned_abs()))
    }
}

/// O dia 1 do mês de `d`.
pub fn primeiro_dia(d: NaiveDate) -> NaiveDate {
    d.with_day(1).unwrap_or(d)
}

/// O dia `dia` do mês que começa em `mes` (31 vira o último dia nos meses curtos).
pub fn dia_do_mes(mes: NaiveDate, dia: u32) -> NaiveDate {
    let mes = primeiro_dia(mes);
    let ultimo = somar_meses(mes, 1)
        .and_then(|p| p.pred_opt())
        .map(|d| d.day())
        .unwrap_or(28);
    mes.with_day(dia.clamp(1, ultimo)).unwrap_or(mes)
}

/// nov/2026.
pub fn mes_ano(competencia: NaiveDate) -> String {
    const MESES: [&str; 12] = [
        "jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez",
    ];
    format!(
        "{}/{}",
        MESES[competencia.month0() as usize],
        competencia.year()
    )
}

/// Quantos meses a vigência tem, contando o pedaço de mês que sobra como um mês inteiro
/// (01/11/2026 a 31/10/2027 = 12; 15/11/2026 a 31/12/2027 = 14). No mínimo 1.
pub fn meses_de_vigencia(inicio: NaiveDate, fim: NaiveDate) -> i32 {
    let depois = fim.succ_opt().unwrap_or(fim);
    let mut m =
        (depois.year() - inicio.year()) * 12 + depois.month() as i32 - inicio.month() as i32;
    if depois.day() < inicio.day() {
        m -= 1;
    }
    if somar_meses(inicio, m).is_some_and(|d| d < depois) {
        m += 1; // o pedaço que sobra conta como um mês
    }
    m.max(1)
}

/// As competências do recorrente na vigência: a partir do mês do início, de `periodicidade` em
/// `periodicidade` meses, uma para cada período que cabe (o último pode ser incompleto).
pub fn competencias(inicio: NaiveDate, fim: NaiveDate, periodicidade: i16) -> Vec<NaiveDate> {
    let p = i32::from(periodicidade.max(1));
    let n = (meses_de_vigencia(inicio, fim) + p - 1) / p;
    let base = primeiro_dia(inicio);
    (0..n).filter_map(|k| somar_meses(base, k * p)).collect()
}

/// O vencimento da parcela da competência: no dia combinado do mês da competência, ou do mês
/// seguinte ao fim do período quando o contrato vence "no mês seguinte".
pub fn vencimento(d: &DadosContrato, competencia: NaiveDate) -> NaiveDate {
    let meses = if d.vence_mes_seguinte {
        i32::from(d.periodicidade_meses.max(1))
    } else {
        0
    };
    let mes = somar_meses(competencia, meses).unwrap_or(competencia);
    dia_do_mes(mes, d.dia_vencimento.clamp(1, 31) as u32)
}

/// A parcela do período que começa na `competencia`, pelo valor do período de agora.
pub fn do_periodo(d: &DadosContrato, competencia: NaiveDate) -> NovaParcela {
    let p = i32::from(d.periodicidade_meses.max(1));
    let quando = if p == 1 {
        mes_ano(competencia)
    } else {
        let ultimo = somar_meses(competencia, p - 1).unwrap_or(competencia);
        format!("{} a {}", mes_ano(competencia), mes_ano(ultimo))
    };
    NovaParcela {
        descricao: format!("{} — {quando}", d.titulo),
        competencia: Some(competencia),
        vencimento: Some(vencimento(d, competencia)),
        valor: d.valor_periodo.unwrap_or_default(),
    }
}

/// As parcelas do período do recorrente com competência depois de `depois_de` (vazio = todas), até o
/// fim da vigência. É o que a ativação, a renovação e o aditivo de prazo usam.
pub fn do_periodo_ate_o_fim(d: &DadosContrato, depois_de: Option<NaiveDate>) -> Vec<NovaParcela> {
    let (Some(inicio), Some(fim), TipoContrato::Recorrente) = (d.inicio, d.fim, d.tipo) else {
        return Vec::new();
    };
    competencias(inicio, fim, d.periodicidade_meses)
        .into_iter()
        .filter(|c| depois_de.is_none_or(|u| *c > u))
        .map(|c| do_periodo(d, c))
        .collect()
}

/// Todas as parcelas que o contrato gera ao ser ativado: as combinadas à parte (na ordem em que
/// foram escritas) e, no recorrente, uma por período da vigência.
pub fn gerar(d: &DadosContrato) -> Vec<NovaParcela> {
    let mut l: Vec<NovaParcela> = d
        .parcelas_avulsas
        .iter()
        .map(|p| NovaParcela {
            descricao: p.descricao.clone(),
            competencia: None,
            vencimento: p.vencimento,
            valor: p.valor,
        })
        .collect();
    l.extend(do_periodo_ate_o_fim(d, None));
    l
}

/// A soma dos valores.
pub fn total(parcelas: &[NovaParcela]) -> Decimal {
    parcelas.iter().map(|p| p.valor).sum()
}

/// O valor em reais com duas casas, arredondado no centavo (meio para cima): "900" vira "900.00",
/// para a tela e o banco mostrarem igual.
pub fn dinheiro(v: Decimal) -> Decimal {
    let mut v = arredondar(v);
    v.rescale(2);
    v
}

/// O que sobra depois das retenções na nota (arredondado em centavos).
pub fn liquido(valor: Decimal, r: &Retencoes) -> Decimal {
    dinheiro(valor - valor * r.total() / Decimal::ONE_HUNDRED)
}

/// O valor reajustado em `percentual` % (arredondado em centavos; percentual negativo reduz).
pub fn reajustar(valor: Decimal, percentual: Decimal) -> Decimal {
    dinheiro(valor * (Decimal::ONE + percentual / Decimal::ONE_HUNDRED))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::testes::{avulso, recorrente};
    use rust_decimal_macros::dec;

    fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, dia).unwrap()
    }

    #[test]
    fn datas() {
        assert_eq!(somar_meses(d(2026, 1, 31), 1), Some(d(2026, 2, 28)));
        assert_eq!(somar_meses(d(2026, 3, 15), -3), Some(d(2025, 12, 15)));
        assert_eq!(dia_do_mes(d(2027, 2, 1), 31), d(2027, 2, 28));
        assert_eq!(dia_do_mes(d(2028, 2, 10), 30), d(2028, 2, 29));
        assert_eq!(mes_ano(d(2026, 11, 1)), "nov/2026");
    }

    #[test]
    fn meses_da_vigencia() {
        assert_eq!(meses_de_vigencia(d(2026, 11, 1), d(2027, 10, 31)), 12);
        assert_eq!(meses_de_vigencia(d(2026, 11, 15), d(2027, 11, 14)), 12);
        assert_eq!(meses_de_vigencia(d(2026, 11, 15), d(2027, 12, 31)), 14);
        assert_eq!(meses_de_vigencia(d(2026, 11, 1), d(2026, 11, 10)), 1);
    }

    #[test]
    fn competencias_mensais_e_trimestrais() {
        let c = competencias(d(2026, 11, 15), d(2027, 11, 14), 1);
        assert_eq!((c.len(), c[0], c[11]), (12, d(2026, 11, 1), d(2027, 10, 1)));
        let t = competencias(d(2026, 11, 1), d(2027, 10, 31), 3);
        assert_eq!(
            t,
            vec![d(2026, 11, 1), d(2027, 2, 1), d(2027, 5, 1), d(2027, 8, 1)]
        );
    }

    #[test]
    fn recorrente_gera_a_implantacao_e_um_por_mes() {
        let p = gerar(&recorrente());
        assert_eq!(p.len(), 13);
        assert_eq!(
            (p[0].descricao.as_str(), p[0].competencia),
            ("Implantação", None)
        );
        assert_eq!(p[1].descricao, "PMOC do bloco B — nov/2026");
        assert_eq!(
            p[1].vencimento,
            Some(d(2026, 12, 10)),
            "vence no mês seguinte"
        );
        assert_eq!(p[12].vencimento, Some(d(2027, 11, 10)));
        assert_eq!(total(&p), dec!(11300));
        let mesmo_mes = DadosContrato {
            vence_mes_seguinte: false,
            dia_vencimento: 31,
            ..recorrente()
        };
        assert_eq!(gerar(&mesmo_mes)[1].vencimento, Some(d(2026, 11, 30)));
    }

    #[test]
    fn trimestral_descreve_o_periodo() {
        let t = DadosContrato {
            periodicidade_meses: 3,
            ..recorrente()
        };
        let p = do_periodo_ate_o_fim(&t, None);
        assert_eq!(p[0].descricao, "PMOC do bloco B — nov/2026 a jan/2027");
        assert_eq!(p[0].vencimento, Some(d(2027, 2, 10)));
        let depois = do_periodo_ate_o_fim(&t, Some(d(2027, 2, 1)));
        assert_eq!(
            depois.len(),
            2,
            "só as que vêm depois da última que já existe"
        );
    }

    #[test]
    fn avulso_so_tem_as_parcelas_combinadas() {
        let p = gerar(&avulso());
        assert_eq!(p.len(), 2);
        assert_eq!(p[1].vencimento, None);
        assert_eq!(total(&p), dec!(3000));
    }

    fn parcela(id: i64, competencia: Option<NaiveDate>, vencimento: Option<NaiveDate>) -> Parcela {
        Parcela {
            id,
            descricao: String::new(),
            competencia,
            vencimento,
            valor: dec!(900),
            status: "prevista".into(),
            origem: "contrato".into(),
        }
    }

    #[test]
    fn o_que_sobra_ao_terminar() {
        let l = vec![
            parcela(1, Some(d(2026, 11, 1)), Some(d(2026, 12, 10))),
            parcela(2, Some(d(2026, 12, 1)), Some(d(2027, 1, 10))),
            parcela(3, None, None),
            parcela(4, None, Some(d(2026, 12, 20))),
            parcela(5, None, Some(d(2026, 11, 5))),
        ];
        let em = d(2026, 11, 20);
        assert_eq!(
            ao_terminar(&l, false, em),
            vec![(2, Destino::Cancelar), (3, Destino::Vencer(em))],
            "encerrado: o mês do encerramento fica; a 'na entrega' vence hoje; as com data ficam"
        );
        assert_eq!(
            ao_terminar(&l, true, em),
            vec![
                (2, Destino::Cancelar),
                (3, Destino::Cancelar),
                (4, Destino::Cancelar)
            ],
            "cancelado: só fica o que venceu até o dia"
        );
        let mut cancelada = parcela(6, Some(d(2027, 1, 1)), None);
        cancelada.status = "cancelada".into();
        assert!(ao_terminar(&[cancelada], true, em).is_empty());
    }

    #[test]
    fn prazo_valor_e_ultima_competencia() {
        let l = vec![
            parcela(1, Some(d(2026, 11, 1)), None),
            parcela(2, Some(d(2026, 12, 1)), None),
            parcela(3, Some(d(2027, 1, 1)), None),
            parcela(4, None, None),
        ];
        assert_eq!(
            fora_da_vigencia(&l, &[d(2026, 11, 1), d(2026, 12, 1)]),
            vec![3]
        );
        let ids: Vec<i64> = do_periodo_desde(&l, d(2026, 12, 15))
            .iter()
            .map(|p| p.id)
            .collect();
        assert_eq!(ids, vec![2, 3]);
        assert_eq!(ultima_competencia(&l), Some(d(2027, 1, 1)));
    }

    #[test]
    fn liquido_e_reajuste() {
        let r = Retencoes {
            inss: Some(dec!(11)),
            ir: Some(dec!(1.5)),
            ..Default::default()
        };
        assert_eq!(liquido(dec!(900), &r), dec!(787.50));
        assert_eq!(reajustar(dec!(900), dec!(4.68)), dec!(942.12));
        assert_eq!(reajustar(dec!(900), dec!(-1)), dec!(891.00));
    }
}
