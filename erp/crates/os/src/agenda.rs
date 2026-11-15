//! O cronograma das OS do contrato recorrente: quais OS cada contrato ativo pede até uma data.
//! Função pura, testável sem banco; quem grava é [`crate::servico::gerar`].
//!
//! Para cada serviço recorrente do escopo, uma OS a cada `periodicidade_meses` meses (vazia = todo
//! mês), contando do mês do início do contrato e dentro da vigência. A data prevista é o dia do
//! início naquele mês, levada para segunda-feira se cair no fim de semana (você muda na OS). Cada OS
//! tem a chave do serviço e a competência: a mesma não é gerada duas vezes.

use chrono::{Datelike, NaiveDate, Weekday};
use eng_erp_contrato::modelo::{DadosContrato, ItemContrato, TipoContrato};
use eng_erp_contrato::parcelas::{competencias, dia_do_mes, mes_ano, primeiro_dia};

/// Uma OS que o contrato pede.
#[derive(Debug, Clone, PartialEq)]
pub struct OsDoPeriodo {
    /// O serviço (s:<id do catálogo> ou d:<descrição>).
    pub chave: String,
    /// O mês do período.
    pub competencia: NaiveDate,
    /// "PMOC mensal — nov/2026".
    pub titulo: String,
    /// O dia previsto.
    pub data_prevista: NaiveDate,
    /// O serviço do catálogo (de onde vem o checklist).
    pub servico_id: Option<i64>,
    /// O escopo do item (vai na descrição da OS).
    pub detalhe: Option<String>,
}

/// A chave do serviço: o id do catálogo ou, no item avulso, a descrição (até 200 letras).
pub fn chave(item: &ItemContrato) -> String {
    match item.servico_id {
        Some(id) => format!("s:{id}"),
        None => format!("d:{}", item.descricao.chars().take(200).collect::<String>()),
    }
}

/// O dia útil mais próximo para frente (sábado e domingo vão para segunda).
pub fn dia_util(d: NaiveDate) -> NaiveDate {
    match d.weekday() {
        Weekday::Sat => d + chrono::Duration::days(2),
        Weekday::Sun => d + chrono::Duration::days(1),
        _ => d,
    }
}

/// As OS que o contrato recorrente pede com competência de `desde` (o mês) até `ate`. Contrato
/// avulso ou sem vigência não gera nada.
pub fn do_contrato(c: &DadosContrato, desde: NaiveDate, ate: NaiveDate) -> Vec<OsDoPeriodo> {
    let (Some(inicio), Some(fim), TipoContrato::Recorrente) = (c.inicio, c.fim, c.tipo) else {
        return Vec::new();
    };
    let desde = primeiro_dia(desde);
    let mut l = Vec::new();
    for (k, comp) in competencias(inicio, fim, 1).into_iter().enumerate() {
        if comp < desde || comp > ate {
            continue;
        }
        for item in c.itens.iter().filter(|i| i.recorrente) {
            let p = usize::from(item.periodicidade_meses.unwrap_or(1).max(1) as u16);
            if k % p != 0 {
                continue;
            }
            l.push(OsDoPeriodo {
                chave: chave(item),
                competencia: comp,
                titulo: format!("{} — {}", item.descricao, mes_ano(comp)),
                data_prevista: dia_util(dia_do_mes(comp, inicio.day())),
                servico_id: item.servico_id,
                detalhe: item.detalhe.clone(),
            });
        }
    }
    l
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, dia).unwrap()
    }

    /// PMOC mensal e visita trimestral, de 07/11/2026 a 06/11/2027.
    fn contrato() -> DadosContrato {
        DadosContrato {
            tipo: TipoContrato::Recorrente,
            inicio: Some(d(2026, 11, 7)),
            fim: Some(d(2027, 11, 6)),
            itens: vec![
                ItemContrato {
                    servico_id: Some(4),
                    descricao: "PMOC mensal".into(),
                    quantidade: dec!(12),
                    recorrente: true,
                    ..Default::default()
                },
                ItemContrato {
                    descricao: "Visita trimestral".into(),
                    quantidade: dec!(4),
                    recorrente: true,
                    periodicidade_meses: Some(3),
                    ..Default::default()
                },
                ItemContrato {
                    descricao: "Elaboração do PMOC".into(),
                    quantidade: dec!(1),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn o_mes_do_inicio_ate_o_horizonte() {
        let l = do_contrato(&contrato(), d(2026, 11, 14), d(2027, 1, 15));
        let t: Vec<&str> = l.iter().map(|o| o.titulo.as_str()).collect();
        assert_eq!(
            t,
            [
                "PMOC mensal — nov/2026",
                "Visita trimestral — nov/2026",
                "PMOC mensal — dez/2026",
                "PMOC mensal — jan/2027"
            ]
        );
        assert_eq!(l[0].chave, "s:4");
        assert_eq!(l[1].chave, "d:Visita trimestral");
        // 07/11/2026 é sábado: vai para segunda, 09/11
        assert_eq!(l[0].data_prevista, d(2026, 11, 9));
        assert_eq!(l[2].data_prevista, d(2026, 12, 7));
    }

    #[test]
    fn trimestral_a_cada_tres_meses_e_nada_fora_da_vigencia() {
        let l = do_contrato(&contrato(), d(2026, 1, 1), d(2030, 1, 1));
        let tri: Vec<NaiveDate> = l
            .iter()
            .filter(|o| o.chave.starts_with("d:"))
            .map(|o| o.competencia)
            .collect();
        assert_eq!(
            tri,
            [d(2026, 11, 1), d(2027, 2, 1), d(2027, 5, 1), d(2027, 8, 1)]
        );
        assert_eq!(l.iter().filter(|o| o.chave == "s:4").count(), 12);
        let avulso = DadosContrato {
            tipo: TipoContrato::Avulso,
            ..contrato()
        };
        assert!(do_contrato(&avulso, d(2026, 1, 1), d(2030, 1, 1)).is_empty());
    }

    #[test]
    fn fim_de_semana_vai_para_segunda() {
        assert_eq!(dia_util(d(2026, 11, 14)), d(2026, 11, 16));
        assert_eq!(dia_util(d(2026, 11, 15)), d(2026, 11, 16));
        assert_eq!(dia_util(d(2026, 11, 16)), d(2026, 11, 16));
    }
}
