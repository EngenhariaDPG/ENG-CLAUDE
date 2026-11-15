//! Custo da hora: o modelo e a conta (sem banco, testável sozinho).
//!
//! O **seu** custo da hora é o que o mês custa (pró-labore, aluguel, carro, contador, software,
//! encargos) dividido pelas horas que você consegue **vender** no mês (não as horas trabalhadas:
//! deslocamento, administração e proposta não entram). O de **terceiro** é o que ele cobra por hora.

use eng_plataforma::campos::opcional;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// De quem é a hora.
    #[derive(Default)]
    TipoCustoHora {
        /// A sua (ou de alguém da empresa): calculada do custo do mês ÷ horas vendidas.
        #[default]
        Proprio => "proprio",
        /// De quem você contrata: o valor que ele cobra por hora.
        Terceiro => "terceiro",
    }
}

/// Horas de um mês inteiro (31 × 24): mais que isso não existe.
pub const HORAS_NO_MES: Decimal = Decimal::from_parts(744, 0, 0, false, 0);

/// O que se edita num custo da hora.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosCustoHora {
    /// Nome ("Engenheiro — eu", "Técnico de refrigeração terceirizado").
    pub nome: String,
    /// Própria ou de terceiro.
    pub tipo: TipoCustoHora,
    /// Só na própria: o custo do mês.
    #[ts(type = "string | null")]
    pub custo_mensal: Option<Decimal>,
    /// Só na própria: as horas vendáveis do mês.
    #[ts(type = "string | null")]
    pub horas_mes: Option<Decimal>,
    /// O valor da hora. Na própria é calculado (o que vier é ignorado); na de terceiro, obrigatório.
    #[ts(type = "string | null")]
    pub valor_hora: Option<Decimal>,
    /// A hora que entra sozinha nos serviços novos (só uma).
    pub padrao: bool,
    /// Observação (o que entrou na conta, por exemplo).
    pub observacao: Option<String>,
}

/// Confere e completa o custo da hora:
///
/// - nome obrigatório;
/// - própria: custo do mês maior que zero e horas entre 1 e 744; o valor da hora é
///   custo ÷ horas, arredondado no centavo (meio para cima);
/// - de terceiro: valor da hora obrigatório (zero ou mais); custo do mês e horas ficam vazios.
pub fn conferir(mut d: DadosCustoHora) -> Resultado<DadosCustoHora> {
    d.nome = d.nome.trim().to_string();
    if d.nome.is_empty() {
        return Err(Erro::validacao(
            "nome",
            "Dê um nome para esse custo da hora",
        ));
    }
    d.observacao = opcional(&d.observacao);
    match d.tipo {
        TipoCustoHora::Proprio => {
            let custo = d
                .custo_mensal
                .filter(|c| *c > Decimal::ZERO)
                .ok_or_else(|| {
                    Erro::validacao(
                        "custo_mensal",
                        "Informe quanto o mês custa (maior que zero)",
                    )
                })?;
            let horas = d
                .horas_mes
                .filter(|h| *h >= Decimal::ONE && *h <= HORAS_NO_MES)
                .ok_or_else(|| {
                    Erro::validacao("horas_mes", "As horas vendidas no mês vão de 1 a 744")
                })?;
            d.valor_hora = Some(
                (custo / horas).round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero),
            );
        }
        TipoCustoHora::Terceiro => {
            d.custo_mensal = None;
            d.horas_mes = None;
            if !d.valor_hora.is_some_and(|v| v >= Decimal::ZERO) {
                return Err(Erro::validacao(
                    "valor_hora",
                    "Informe quanto o terceiro cobra por hora",
                ));
            }
        }
    }
    Ok(d)
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn a_propria_e_custo_do_mes_dividido_pelas_horas_vendidas() {
        let d = DadosCustoHora {
            nome: "Engenheiro".into(),
            custo_mensal: Some(dec!(12000)),
            horas_mes: Some(dec!(110)),
            valor_hora: Some(dec!(1)), // ignorado: a própria é calculada
            ..Default::default()
        };
        assert_eq!(conferir(d).unwrap().valor_hora, Some(dec!(109.09)));
    }

    #[test]
    fn a_propria_precisa_de_custo_e_horas_validas() {
        let mut d = DadosCustoHora {
            nome: "Eu".into(),
            custo_mensal: Some(dec!(5000)),
            horas_mes: Some(dec!(0)),
            ..Default::default()
        };
        assert!(conferir(d.clone()).is_err());
        d.horas_mes = Some(dec!(745));
        assert!(conferir(d.clone()).is_err());
        d.horas_mes = Some(dec!(100));
        d.custo_mensal = None;
        assert!(conferir(d).is_err());
    }

    #[test]
    fn a_de_terceiro_e_o_valor_cobrado() {
        let d = DadosCustoHora {
            nome: " Técnico terceirizado ".into(),
            tipo: TipoCustoHora::Terceiro,
            custo_mensal: Some(dec!(9000)),
            horas_mes: Some(dec!(100)),
            valor_hora: Some(dec!(85)),
            ..Default::default()
        };
        let c = conferir(d.clone()).unwrap();
        assert_eq!(c.nome, "Técnico terceirizado");
        assert_eq!(
            (c.custo_mensal, c.horas_mes, c.valor_hora),
            (None, None, Some(dec!(85)))
        );
        let sem_valor = DadosCustoHora {
            valor_hora: None,
            ..d
        };
        assert!(conferir(sem_valor).is_err());
    }
}
