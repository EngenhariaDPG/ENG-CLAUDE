//! O contrato a partir do orçamento aceito: o escopo vem da opção aceita e o pagamento sai sugerido
//! (você confere e muda o que quiser antes de ativar). Função pura, testável sem banco.
//!
//! - Sem item recorrente, o contrato é **avulso**: uma parcela única do valor aceito, sem data (a
//!   tela ajuda a dividir).
//! - Com item recorrente, é **recorrente**: o valor do mês soma o preço de uma vez de cada item
//!   recorrente (quantidade em "mês" ou "visita" conta como a duração, não como multiplicador),
//!   dividido pela periodicidade do item (a visita trimestral de 1.200 pesa 400 por mês); a vigência
//!   é a maior quantidade em meses dos itens mensais (ou 12); os itens não recorrentes viram cobranças
//!   únicas ("implantação").

use crate::modelo::{self, DadosContrato, ItemContrato, ParcelaPlano, TipoContrato};
use crate::parcelas::{dinheiro, somar_meses};
use chrono::NaiveDate;
use eng_erp_orcamento::aceite::Aceite;
use eng_erp_orcamento::calculo::TotaisOpcao;
use eng_erp_orcamento::modelo::{DadosOrcamento, ItemOrcamento};
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;

/// A unidade conta tempo (a quantidade é a duração, não um multiplicador do preço do período).
fn unidade_de_tempo(i: &ItemOrcamento) -> bool {
    matches!(i.unidade.as_deref(), Some("mês" | "mes" | "visita"))
}

/// O item do escopo a partir do item do orçamento, com o preço que valeu no aceite.
fn item(i: &ItemOrcamento, preco: Decimal) -> ItemContrato {
    ItemContrato {
        servico_id: i.servico_id,
        descricao: i.descricao.clone(),
        detalhe: i.detalhe.clone(),
        quantidade: i.quantidade,
        unidade: i.unidade.clone(),
        preco_unitario: Some(dinheiro(preco)),
        exige_art: i.exige_art,
        documentos: i.documentos.clone(),
        recorrente: i.recorrente,
        periodicidade_meses: i.periodicidade_meses,
    }
}

/// O rascunho do contrato a partir do orçamento aceito (`dados`, a conta de cada opção e o aceite),
/// com o início em `hoje`. Erro se a opção aceita não existir.
pub fn do_orcamento(
    orcamento_id: i64,
    dados: &DadosOrcamento,
    totais: &[TotaisOpcao],
    aceite: &Aceite,
    hoje: NaiveDate,
) -> Resultado<DadosContrato> {
    let (Some(opcao), Some(conta)) = (dados.opcoes.get(aceite.opcao), totais.get(aceite.opcao))
    else {
        return Err(Erro::Regra("A opção aceita não está no orçamento".into()));
    };
    let precos: Vec<Decimal> = conta.itens.iter().map(|t| t.preco_unitario).collect();
    let itens: Vec<ItemContrato> = opcao
        .itens
        .iter()
        .zip(&precos)
        .map(|(i, p)| item(i, *p))
        .collect();
    let mut d = DadosContrato {
        parceiro_id: dados.parceiro_id,
        contato_id: dados.contato_id,
        orcamento_id: Some(orcamento_id),
        titulo: dados.titulo.clone(),
        inicio: Some(hoje),
        custo_previsto: Some(dinheiro(conta.custo)),
        observacoes: dados
            .condicoes_pagamento
            .as_ref()
            .map(|c| format!("Condições de pagamento da proposta: {c}")),
        itens,
        ..modelo::padrao()
    };
    if opcao.itens.iter().any(|i| i.recorrente) {
        recorrente(&mut d, &opcao.itens, &precos, hoje);
    } else {
        d.parcelas_avulsas = vec![ParcelaPlano {
            descricao: "Parcela única".into(),
            valor: dinheiro(aceite.valor.unwrap_or(conta.preco)),
            vencimento: None,
        }];
    }
    Ok(d)
}

/// Preenche o recorrente: valor do mês, vigência e as cobranças únicas.
fn recorrente(d: &mut DadosContrato, itens: &[ItemOrcamento], precos: &[Decimal], hoje: NaiveDate) {
    let mut valor = Decimal::ZERO;
    let mut meses = 0i64;
    for (i, preco) in itens.iter().zip(precos) {
        if i.recorrente {
            let vezes = if unidade_de_tempo(i) {
                Decimal::ONE
            } else {
                i.quantidade
            };
            let periodo = Decimal::from(i.periodicidade_meses.unwrap_or(1).max(1));
            valor += preco * vezes / periodo;
            if unidade_de_tempo(i) && i.unidade.as_deref() != Some("visita") {
                meses = meses.max(i.quantidade.trunc().try_into().unwrap_or(0));
            }
        } else {
            d.parcelas_avulsas.push(ParcelaPlano {
                descricao: i.descricao.clone(),
                valor: dinheiro(preco * i.quantidade),
                vencimento: None,
            });
        }
    }
    let meses = if meses > 1 { meses.min(120) as i32 } else { 12 };
    d.tipo = TipoContrato::Recorrente;
    d.valor_periodo = Some(dinheiro(valor));
    d.fim = somar_meses(hoje, meses).and_then(|f| f.pred_opt());
}

#[cfg(test)]
mod testes {
    use super::*;
    use eng_erp_orcamento::calculo;
    use eng_erp_orcamento::modelo::OpcaoOrcamento;
    use rust_decimal_macros::dec;

    fn hoje() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, 15).unwrap()
    }

    fn orc(itens: Vec<ItemOrcamento>) -> DadosOrcamento {
        DadosOrcamento {
            parceiro_id: 7,
            titulo: "Manutenção".into(),
            condicoes_pagamento: Some("30 dias".into()),
            opcoes: vec![OpcaoOrcamento {
                itens,
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    fn it(
        descricao: &str,
        qtd: Decimal,
        unidade: &str,
        preco: Decimal,
        rec: Option<i16>,
    ) -> ItemOrcamento {
        ItemOrcamento {
            descricao: descricao.into(),
            quantidade: qtd,
            unidade: Some(unidade.into()),
            preco_unitario: Some(dinheiro(preco)),
            recorrente: rec.is_some(),
            periodicidade_meses: rec,
            ..Default::default()
        }
    }

    #[test]
    fn sem_recorrente_vira_avulso_de_parcela_unica() {
        let o = orc(vec![it("Laudo", dec!(2), "serviço", dec!(1500), None)]);
        let t = calculo::totais(&o);
        let aceite = Aceite {
            valor: Some(dec!(3000)),
            ..Default::default()
        };
        let d = do_orcamento(9, &o, &t, &aceite, hoje()).unwrap();
        assert_eq!(
            (d.tipo, d.orcamento_id, d.parceiro_id),
            (TipoContrato::Avulso, Some(9), 7)
        );
        assert_eq!(d.parcelas_avulsas.len(), 1);
        assert_eq!(d.parcelas_avulsas[0].valor, dec!(3000));
        assert_eq!(d.itens[0].preco_unitario, Some(dec!(1500)));
        assert_eq!(
            d.observacoes.as_deref(),
            Some("Condições de pagamento da proposta: 30 dias")
        );
        assert!(modelo::conferir(d).is_ok());
    }

    #[test]
    fn recorrente_soma_o_mes_e_separa_a_implantacao() {
        let o = orc(vec![
            it("PMOC", dec!(24), "mês", dec!(900), Some(1)),
            it("Visita trimestral", dec!(1), "visita", dec!(1200), Some(3)),
            it("Filtros", dec!(5), "un", dec!(20), Some(1)),
            it("Elaboração do PMOC", dec!(1), "serviço", dec!(500), None),
        ]);
        let t = calculo::totais(&o);
        let d = do_orcamento(1, &o, &t, &Aceite::default(), hoje()).unwrap();
        assert_eq!(d.tipo, TipoContrato::Recorrente);
        assert_eq!(
            d.valor_periodo,
            Some(dec!(1400)),
            "900 + 1.200 ÷ 3 + 5 × 20"
        );
        assert_eq!(d.fim, NaiveDate::from_ymd_opt(2028, 11, 14), "24 meses");
        assert_eq!(d.parcelas_avulsas.len(), 1);
        assert_eq!(d.parcelas_avulsas[0].descricao, "Elaboração do PMOC");
        assert!(modelo::conferir(d).is_ok());
    }

    #[test]
    fn sem_meses_vale_um_ano_e_opcao_errada_falha() {
        let o = orc(vec![it("RT mensal", dec!(1), "mês", dec!(600), Some(1))]);
        let t = calculo::totais(&o);
        let d = do_orcamento(1, &o, &t, &Aceite::default(), hoje()).unwrap();
        assert_eq!(d.fim, NaiveDate::from_ymd_opt(2027, 11, 14));
        let errada = Aceite {
            opcao: 3,
            ..Default::default()
        };
        assert!(do_orcamento(1, &o, &t, &errada, hoje()).is_err());
    }
}
