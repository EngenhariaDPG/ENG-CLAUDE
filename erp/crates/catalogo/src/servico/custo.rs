//! A conta do custo de um serviço pela composição padrão (sem banco, testável sozinho).
//!
//! Cada linha custa quantidade × custo unitário; nas horas com custo da hora do Cadastro, o
//! custo unitário é o valor atual daquela hora. A margem é sobre o preço base, antes dos impostos
//! (os impostos entram no orçamento, na 0.3).

use super::modelo::{DadosServico, ItemComposicao, TipoItemCusto};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Serialize;
use std::collections::HashMap;
use ts_rs::TS;

/// O valor de cada custo da hora: id → (nome, valor da hora, arquivado).
pub type ValoresHora = HashMap<i64, (String, Decimal, bool)>;

/// Uma linha da composição já com o custo.
#[derive(Debug, Clone, Serialize, PartialEq, TS)]
pub struct LinhaCusto {
    /// Descrição da linha.
    pub descricao: String,
    /// Custo de uma unidade usado na conta.
    #[ts(type = "string")]
    pub custo_unitario: Decimal,
    /// Quantidade × custo unitário.
    #[ts(type = "string")]
    pub total: Decimal,
}

/// O custo do serviço pela composição.
#[derive(Debug, Clone, Serialize, PartialEq, TS)]
pub struct CustoServico {
    /// As linhas com o custo de cada uma.
    pub linhas: Vec<LinhaCusto>,
    /// Soma das linhas.
    #[ts(type = "string")]
    pub total: Decimal,
    /// Soma das horas de trabalho.
    #[ts(type = "string")]
    pub horas: Decimal,
    /// (preço base − custo) ÷ preço base, em %; vazio sem preço base.
    #[ts(type = "string | null")]
    pub margem_percentual: Option<Decimal>,
    /// O que merece atenção (custo da hora arquivado, ART sem taxa, preço abaixo do custo…).
    pub avisos: Vec<String>,
}

/// Arredonda no centavo (meio para cima).
pub fn centavos(v: Decimal) -> Decimal {
    v.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

/// O custo de uma lista de linhas de composição (o do serviço e o de um item do orçamento).
#[derive(Debug, Clone, PartialEq)]
pub struct CustoComposicao {
    /// As linhas com o custo de cada uma.
    pub linhas: Vec<LinhaCusto>,
    /// Soma das linhas.
    pub total: Decimal,
    /// Soma das horas de trabalho.
    pub horas: Decimal,
    /// Custo da hora arquivado ou que não existe mais.
    pub avisos: Vec<String>,
}

/// Soma a composição: quantidade × custo de cada linha; nas horas com custo da hora do Cadastro,
/// o valor atual daquela hora (o orçamento congela esse valor ao copiar a composição).
pub fn custo_composicao(itens: &[ItemComposicao], horas: &ValoresHora) -> CustoComposicao {
    let mut avisos = Vec::new();
    let mut linhas = Vec::with_capacity(itens.len());
    let mut total_horas = Decimal::ZERO;
    for i in itens {
        let unitario = match i.custo_hora_id {
            Some(id) => match horas.get(&id) {
                Some((nome, valor, arquivado)) => {
                    if *arquivado {
                        avisos.push(format!(
                            "\"{}\" usa o custo da hora \"{nome}\", que está arquivado",
                            i.descricao
                        ));
                    }
                    *valor
                }
                None => {
                    avisos.push(format!(
                        "\"{}\": o custo da hora escolhido não existe mais",
                        i.descricao
                    ));
                    Decimal::ZERO
                }
            },
            None => i.custo_unitario.unwrap_or_default(),
        };
        if i.tipo == TipoItemCusto::Hora {
            total_horas += i.quantidade;
        }
        linhas.push(LinhaCusto {
            descricao: i.descricao.clone(),
            custo_unitario: unitario,
            total: centavos(i.quantidade * unitario),
        });
    }
    CustoComposicao {
        total: linhas.iter().map(|l| l.total).sum(),
        linhas,
        horas: total_horas,
        avisos,
    }
}

/// Calcula o custo do serviço `d` com os valores atuais das horas e a margem sobre o preço base.
pub fn calcular(d: &DadosServico, horas: &ValoresHora) -> CustoServico {
    let c = custo_composicao(&d.composicao, horas);
    let mut avisos = c.avisos;
    let total = c.total;
    if d.exige_art && !d.composicao.iter().any(|i| i.tipo == TipoItemCusto::Art) {
        avisos.push("O serviço exige ART, mas a composição não tem a taxa da ART".into());
    }
    let margem_percentual = d.preco_base.filter(|p| *p > Decimal::ZERO).map(|p| {
        if total > p {
            avisos.push("O preço base está abaixo do custo".into());
        }
        centavos((p - total) / p * Decimal::ONE_HUNDRED)
    });
    CustoServico {
        linhas: c.linhas,
        total,
        horas: c.horas,
        margem_percentual,
        avisos,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    fn servico() -> DadosServico {
        DadosServico {
            nome: "Laudo".into(),
            exige_art: true,
            preco_base: Some(dec!(1500)),
            composicao: vec![
                ItemComposicao {
                    descricao: "Horas de campo e relatório".into(),
                    quantidade: dec!(6),
                    custo_hora_id: Some(1),
                    ..Default::default()
                },
                ItemComposicao {
                    tipo: TipoItemCusto::Deslocamento,
                    descricao: "Deslocamento".into(),
                    quantidade: dec!(40),
                    unidade: Some("km".into()),
                    custo_unitario: Some(dec!(1.35)),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }
    }

    fn horas(arquivado: bool) -> ValoresHora {
        HashMap::from([(1, ("Engenheiro".to_string(), dec!(110), arquivado))])
    }

    #[test]
    fn soma_horas_pelo_cadastro_e_os_outros_itens() {
        let c = calcular(&servico(), &horas(false));
        assert_eq!(c.linhas[0].total, dec!(660));
        assert_eq!(c.linhas[1].total, dec!(54));
        assert_eq!(c.total, dec!(714));
        assert_eq!(c.horas, dec!(6));
        // (1500 − 714) ÷ 1500 = 52,4 %
        assert_eq!(c.margem_percentual, Some(dec!(52.40)));
        assert_eq!(
            c.avisos,
            ["O serviço exige ART, mas a composição não tem a taxa da ART"]
        );
    }

    #[test]
    fn avisa_hora_arquivada_ou_sumida_e_preco_abaixo_do_custo() {
        let mut d = servico();
        d.exige_art = false;
        d.preco_base = Some(dec!(500));
        let c = calcular(&d, &horas(true));
        assert!(c.avisos.iter().any(|a| a.contains("arquivado")));
        assert!(c.avisos.iter().any(|a| a.contains("abaixo do custo")));
        assert!(c.margem_percentual.unwrap() < Decimal::ZERO);
        let c = calcular(&d, &HashMap::new());
        assert!(c.avisos.iter().any(|a| a.contains("não existe mais")));
        assert_eq!(c.linhas[0].total, Decimal::ZERO);
    }

    #[test]
    fn sem_preco_sem_margem() {
        let mut d = servico();
        d.preco_base = None;
        assert_eq!(calcular(&d, &horas(false)).margem_percentual, None);
    }
}
