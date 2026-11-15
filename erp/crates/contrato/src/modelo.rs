//! O contrato, o escopo, o plano de pagamento e as regras para gravar (sem banco, testável sozinho).

use crate::parcelas::dinheiro;
use chrono::NaiveDate;
use eng_erp_catalogo::servico::modelo::DocumentoServico;
use eng_plataforma::campos::opcional;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// Avulso (um laudo, um projeto) ou recorrente (PMOC mensal, manutenção, RT mensal).
    #[derive(Default)]
    TipoContrato {
        /// Um serviço com começo e fim; o pagamento é uma lista de parcelas.
        #[default]
        Avulso => "avulso",
        /// Um valor por período durante a vigência.
        Recorrente => "recorrente",
    }
}

enum_texto! {
    /// Em que pé está o contrato.
    #[derive(Default)]
    StatusContrato {
        /// Sendo montado: edita-se à vontade e ainda não gerou parcelas.
        #[default]
        Rascunho => "rascunho",
        /// Valendo: gerou as parcelas; muda só por aditivo, reajuste ou renovação.
        Ativo => "ativo",
        /// Terminou (cumprido ou fim da vigência).
        Encerrado => "encerrado",
        /// Interrompido antes do fim, com motivo.
        Cancelado => "cancelado",
    }
}

enum_texto! {
    /// O índice do reajuste anual.
    #[derive(Default)]
    IndiceReajuste {
        /// IPCA (IBGE), o mais usado em serviços.
        #[default]
        Ipca => "ipca",
        /// IGP-M (FGV).
        Igpm => "igpm",
        /// INCC (FGV), construção civil.
        Incc => "incc",
        /// INPC (IBGE).
        Inpc => "inpc",
        /// Sem reajuste.
        Nenhum => "nenhum",
    }
}

impl IndiceReajuste {
    /// O nome para o usuário e o documento.
    pub fn rotulo(&self) -> &'static str {
        match self {
            IndiceReajuste::Ipca => "IPCA (IBGE)",
            IndiceReajuste::Igpm => "IGP-M (FGV)",
            IndiceReajuste::Incc => "INCC (FGV)",
            IndiceReajuste::Inpc => "INPC (IBGE)",
            IndiceReajuste::Nenhum => "sem reajuste",
        }
    }
}

/// Um item do escopo: o serviço contratado (copiado da opção aceita do orçamento, sem a composição
/// de custo — o custo fica somado em [`DadosContrato::custo_previsto`]).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct ItemContrato {
    /// O serviço do catálogo (vazio = avulso). As OS da 0.5 puxam o checklist daqui.
    pub servico_id: Option<i64>,
    /// O que é (obrigatório).
    pub descricao: String,
    /// O escopo detalhado.
    pub detalhe: Option<String>,
    /// Quantidade.
    #[ts(type = "string")]
    pub quantidade: Decimal,
    /// Unidade ("mês", "visita", "un").
    pub unidade: Option<String>,
    /// Preço de uma unidade (o combinado no aceite).
    #[ts(type = "string | null")]
    pub preco_unitario: Option<Decimal>,
    /// Precisa de ART.
    pub exige_art: bool,
    /// Documentos que gera ou exige.
    pub documentos: Vec<DocumentoServico>,
    /// Serviço que se repete (gera as OS do período na 0.5).
    pub recorrente: bool,
    /// De quantos em quantos meses, no recorrente.
    pub periodicidade_meses: Option<i16>,
}

/// Uma parcela combinada à parte: o pagamento do avulso ("50% na assinatura", "50% na entrega") ou
/// uma cobrança única do recorrente ("implantação do PMOC").
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct ParcelaPlano {
    /// O que é ("Entrada", "Na entrega").
    pub descricao: String,
    /// Valor.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// Vencimento (vazio = sem data ainda, como "na entrega").
    pub vencimento: Option<NaiveDate>,
}

/// O que o cliente retém na nota (em % do valor): ficam no contrato para o Financeiro (0.6) e para
/// mostrar o líquido previsto de cada parcela.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Retencoes {
    /// ISS retido pelo tomador (2 a 5 %).
    #[ts(type = "string | null")]
    pub iss: Option<Decimal>,
    /// INSS (11 % na cessão de mão de obra).
    #[ts(type = "string | null")]
    pub inss: Option<Decimal>,
    /// IR na fonte (1,5 % em serviços profissionais).
    #[ts(type = "string | null")]
    pub ir: Option<Decimal>,
    /// PIS, COFINS e CSLL na fonte (4,65 %).
    #[ts(type = "string | null")]
    pub pcc: Option<Decimal>,
}

impl Retencoes {
    /// A soma das retenções em %.
    pub fn total(&self) -> Decimal {
        [self.iss, self.inss, self.ir, self.pcc]
            .into_iter()
            .flatten()
            .sum()
    }
}

/// O que se edita num contrato.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosContrato {
    /// O cliente.
    pub parceiro_id: i64,
    /// A pessoa de contato do cliente.
    pub contato_id: Option<i64>,
    /// O orçamento aceito de onde veio.
    pub orcamento_id: Option<i64>,
    /// Título ("PMOC dos aparelhos do bloco B").
    pub titulo: String,
    /// Avulso ou recorrente.
    pub tipo: TipoContrato,
    /// Início da vigência.
    pub inicio: Option<NaiveDate>,
    /// Fim da vigência (obrigatório no recorrente; no avulso, o prazo previsto).
    pub fim: Option<NaiveDate>,
    /// Recorrente: o valor de cada período.
    #[ts(type = "string | null")]
    pub valor_periodo: Option<Decimal>,
    /// Recorrente: o período, em meses (1 = mensal, 3 = trimestral…).
    pub periodicidade_meses: i16,
    /// Dia do vencimento (31 vira o último dia nos meses curtos).
    pub dia_vencimento: i16,
    /// Recorrente: vence no mês seguinte ao do serviço.
    pub vence_mes_seguinte: bool,
    /// O pagamento do avulso, ou as cobranças únicas do recorrente.
    pub parcelas_avulsas: Vec<ParcelaPlano>,
    /// O escopo.
    pub itens: Vec<ItemContrato>,
    /// O custo orçado (do orçamento aceito).
    #[ts(type = "string | null")]
    pub custo_previsto: Option<Decimal>,
    /// Índice do reajuste anual.
    pub indice_reajuste: IndiceReajuste,
    /// A próxima data-base do reajuste (vazia = um ano depois do início).
    pub proximo_reajuste: Option<NaiveDate>,
    /// Com quantos dias de antecedência avisar da renovação e do reajuste.
    pub aviso_dias: i16,
    /// Retenções na nota.
    pub retencoes: Retencoes,
    /// Cláusulas a mais (entram no documento).
    pub condicoes: Option<String>,
    /// Observações internas.
    pub observacoes: Option<String>,
}

/// O que pede atenção num contrato ativo.
#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
pub struct Avisos {
    /// Recorrente perto do fim (dentro do aviso) ou já vencido: hora de renovar.
    pub renovar: bool,
    /// A vigência (ou o prazo do avulso) já passou.
    pub vencido: bool,
    /// A data-base do reajuste está perto (dentro do aviso) ou passou.
    pub reajustar: bool,
}

/// Os avisos do contrato em `hoje` (só o ativo avisa).
pub fn avisos(d: &DadosContrato, status: StatusContrato, hoje: NaiveDate) -> Avisos {
    if status != StatusContrato::Ativo {
        return Avisos::default();
    }
    let perto = |data: NaiveDate| (data - hoje).num_days() <= i64::from(d.aviso_dias);
    Avisos {
        renovar: d.tipo == TipoContrato::Recorrente && d.fim.is_some_and(perto),
        vencido: d.fim.is_some_and(|f| f < hoje),
        reajustar: d.proximo_reajuste.is_some_and(perto),
    }
}

/// Teto da soma das retenções (acima disso o líquido não faz sentido).
pub const TETO_RETENCOES: Decimal = Decimal::from_parts(50, 0, 0, false, 0);

/// Os padrões de um contrato novo: mensal, vence dia 10 do mês seguinte, IPCA, aviso de 30 dias.
pub fn padrao() -> DadosContrato {
    DadosContrato {
        periodicidade_meses: 1,
        dia_vencimento: 10,
        vence_mes_seguinte: true,
        aviso_dias: 30,
        ..Default::default()
    }
}

/// Confere e arruma o contrato antes de gravar:
///
/// - cliente, título e início obrigatórios; o fim, quando há, não vem antes do início;
/// - recorrente: fim, valor do período (não negativo), período de 1 a 12 meses;
/// - avulso: pelo menos uma parcela (é o pagamento); recorrente pode não ter nenhuma;
/// - parcela sem nada sai; parcela com dados precisa de descrição e valor não negativo;
/// - dia do vencimento de 1 a 31; aviso de 0 a 180 dias;
/// - item sem nada sai; item com dados precisa de descrição e quantidade maior que zero;
/// - retenções não negativas e, somadas, abaixo de 50 %;
/// - sem reajuste, sem data-base; com reajuste e sem data, a data-base é um ano depois do início.
pub fn conferir(mut d: DadosContrato) -> Resultado<DadosContrato> {
    if d.parceiro_id <= 0 {
        return Err(Erro::validacao("parceiro_id", "Escolha o cliente"));
    }
    d.titulo = d.titulo.trim().to_string();
    if d.titulo.is_empty() {
        return Err(Erro::validacao("titulo", "Dê um título ao contrato"));
    }
    let inicio = d
        .inicio
        .ok_or_else(|| Erro::validacao("inicio", "Informe o início da vigência"))?;
    if d.fim.is_some_and(|f| f < inicio) {
        return Err(Erro::validacao("fim", "O fim vem depois do início"));
    }
    conferir_pagamento(&mut d)?;
    if !(1..=31).contains(&d.dia_vencimento) {
        return Err(Erro::validacao(
            "dia_vencimento",
            "O dia do vencimento vai de 1 a 31",
        ));
    }
    if !(0..=180).contains(&d.aviso_dias) {
        return Err(Erro::validacao("aviso_dias", "O aviso vai de 0 a 180 dias"));
    }
    d.itens = conferir_itens(std::mem::take(&mut d.itens))?;
    // dinheiro sempre com duas casas (a tela mostra igual ao que o banco devolve)
    d.valor_periodo = d.valor_periodo.map(dinheiro);
    d.custo_previsto = d.custo_previsto.map(dinheiro);
    for p in &mut d.parcelas_avulsas {
        p.valor = dinheiro(p.valor);
    }
    conferir_retencoes(&d.retencoes)?;
    d.proximo_reajuste = match d.indice_reajuste {
        IndiceReajuste::Nenhum => None,
        _ => d
            .proximo_reajuste
            .or_else(|| crate::parcelas::somar_meses(inicio, 12)),
    };
    for t in [&mut d.condicoes, &mut d.observacoes] {
        *t = opcional(t);
    }
    Ok(d)
}

/// O plano de pagamento: o recorrente precisa de fim, valor e período; o avulso, de parcelas.
fn conferir_pagamento(d: &mut DadosContrato) -> Resultado<()> {
    d.parcelas_avulsas.retain(|p| {
        !(p.descricao.trim().is_empty() && p.valor.is_zero() && p.vencimento.is_none())
    });
    for (n, p) in d.parcelas_avulsas.iter_mut().enumerate() {
        p.descricao = p.descricao.trim().to_string();
        if p.descricao.is_empty() || p.valor < Decimal::ZERO {
            return Err(Erro::validacao(
                "parcelas_avulsas",
                format!(
                    "Parcela {}: precisa do que é e de um valor não negativo",
                    n + 1
                ),
            ));
        }
    }
    match d.tipo {
        TipoContrato::Avulso => {
            if d.parcelas_avulsas.is_empty() {
                return Err(Erro::validacao(
                    "parcelas_avulsas",
                    "Diga como o cliente paga: pelo menos uma parcela",
                ));
            }
            d.valor_periodo = None;
        }
        TipoContrato::Recorrente => {
            if d.fim.is_none() {
                return Err(Erro::validacao(
                    "fim",
                    "O contrato recorrente precisa do fim da vigência",
                ));
            }
            if !d.valor_periodo.is_some_and(|v| v >= Decimal::ZERO) {
                return Err(Erro::validacao(
                    "valor_periodo",
                    "Informe o valor de cada período",
                ));
            }
            if !(1..=12).contains(&d.periodicidade_meses) {
                return Err(Erro::validacao(
                    "periodicidade_meses",
                    "O período vai de 1 a 12 meses",
                ));
            }
        }
    }
    Ok(())
}

/// Itens vazios saem; os outros precisam de descrição e quantidade maior que zero.
pub fn conferir_itens(itens: Vec<ItemContrato>) -> Resultado<Vec<ItemContrato>> {
    let mut saida = Vec::new();
    for mut i in itens {
        i.descricao = i.descricao.trim().to_string();
        if i.descricao.is_empty() && i.servico_id.is_none() && i.quantidade.is_zero() {
            continue;
        }
        if i.descricao.is_empty() || i.quantidade <= Decimal::ZERO {
            return Err(Erro::validacao(
                "itens",
                format!(
                    "Item {}: precisa do que é e de uma quantidade",
                    saida.len() + 1
                ),
            ));
        }
        if i.preco_unitario.is_some_and(|p| p < Decimal::ZERO) {
            return Err(Erro::validacao(
                "itens",
                format!("{}: preço negativo", i.descricao),
            ));
        }
        i.preco_unitario = i.preco_unitario.map(dinheiro);
        i.detalhe = opcional(&i.detalhe);
        i.unidade = opcional(&i.unidade);
        saida.push(i);
    }
    Ok(saida)
}

/// Cada retenção de 0 a 100 e a soma abaixo de [`TETO_RETENCOES`].
fn conferir_retencoes(r: &Retencoes) -> Resultado<()> {
    let negativa = [r.iss, r.inss, r.ir, r.pcc]
        .into_iter()
        .flatten()
        .any(|p| p < Decimal::ZERO);
    if negativa || r.total() >= TETO_RETENCOES {
        return Err(Erro::validacao(
            "retencoes",
            "As retenções não são negativas e, somadas, ficam abaixo de 50%",
        ));
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    /// 1º de novembro de 2026 + `d` dias.
    pub fn dia(d: i64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, 1).unwrap() + chrono::Duration::days(d)
    }

    /// Um PMOC mensal de R$ 900 por 12 meses (nov/2026 a out/2027) com implantação de R$ 500.
    pub fn recorrente() -> DadosContrato {
        DadosContrato {
            parceiro_id: 1,
            titulo: "PMOC do bloco B".into(),
            tipo: TipoContrato::Recorrente,
            inicio: Some(dia(0)),
            fim: NaiveDate::from_ymd_opt(2027, 10, 31),
            valor_periodo: Some(dec!(900)),
            parcelas_avulsas: vec![ParcelaPlano {
                descricao: "Implantação".into(),
                valor: dec!(500),
                vencimento: Some(dia(9)),
            }],
            itens: vec![ItemContrato {
                descricao: "PMOC mensal".into(),
                quantidade: dec!(12),
                recorrente: true,
                ..Default::default()
            }],
            ..padrao()
        }
    }

    /// Um laudo avulso de R$ 3.000 em duas parcelas (a segunda sem data: na entrega).
    pub fn avulso() -> DadosContrato {
        DadosContrato {
            parceiro_id: 1,
            titulo: "Laudo NR-13".into(),
            inicio: Some(dia(0)),
            parcelas_avulsas: vec![
                ParcelaPlano {
                    descricao: "Entrada".into(),
                    valor: dec!(1500),
                    vencimento: Some(dia(5)),
                },
                ParcelaPlano {
                    descricao: "Na entrega".into(),
                    valor: dec!(1500),
                    vencimento: None,
                },
            ],
            ..padrao()
        }
    }

    #[test]
    fn cliente_titulo_e_vigencia() {
        assert!(conferir(DadosContrato {
            parceiro_id: 0,
            ..avulso()
        })
        .is_err());
        assert!(conferir(DadosContrato {
            titulo: "  ".into(),
            ..avulso()
        })
        .is_err());
        assert!(conferir(DadosContrato {
            inicio: None,
            ..avulso()
        })
        .is_err());
        assert!(conferir(DadosContrato {
            fim: Some(dia(-1)),
            ..avulso()
        })
        .is_err());
        assert!(conferir(avulso()).is_ok());
    }

    #[test]
    fn avulso_precisa_de_parcela_e_recorrente_de_fim_e_valor() {
        let mut a = avulso();
        a.parcelas_avulsas = vec![ParcelaPlano::default()];
        assert!(
            conferir(a).is_err(),
            "a parcela vazia sai e não sobra nenhuma"
        );
        let mut a = avulso();
        a.parcelas_avulsas[0].descricao = String::new();
        assert!(conferir(a).is_err());
        assert!(conferir(DadosContrato {
            fim: None,
            ..recorrente()
        })
        .is_err());
        assert!(conferir(DadosContrato {
            valor_periodo: None,
            ..recorrente()
        })
        .is_err());
        assert!(conferir(DadosContrato {
            periodicidade_meses: 13,
            ..recorrente()
        })
        .is_err());
        let r = conferir(DadosContrato {
            parcelas_avulsas: vec![],
            ..recorrente()
        });
        assert!(r.is_ok(), "recorrente sem cobrança única");
    }

    #[test]
    fn avulso_nao_guarda_valor_de_periodo() {
        let a = conferir(DadosContrato {
            valor_periodo: Some(dec!(10)),
            ..avulso()
        })
        .unwrap();
        assert_eq!(a.valor_periodo, None);
    }

    #[test]
    fn itens_retencoes_e_aviso() {
        let mut d = recorrente();
        d.itens.push(ItemContrato::default());
        assert_eq!(conferir(d).unwrap().itens.len(), 1, "item vazio sai");
        let mut d = recorrente();
        d.itens[0].quantidade = Decimal::ZERO;
        assert!(conferir(d).is_err());
        let mut d = recorrente();
        d.retencoes = Retencoes {
            inss: Some(dec!(11)),
            ir: Some(dec!(1.5)),
            ..Default::default()
        };
        assert_eq!(conferir(d).unwrap().retencoes.total(), dec!(12.5));
        let mut d = recorrente();
        d.retencoes.iss = Some(dec!(-1));
        assert!(conferir(d).is_err());
        let mut d = recorrente();
        d.retencoes.inss = Some(dec!(50));
        assert!(conferir(d).is_err());
        assert!(conferir(DadosContrato {
            dia_vencimento: 0,
            ..recorrente()
        })
        .is_err());
        assert!(conferir(DadosContrato {
            aviso_dias: 181,
            ..recorrente()
        })
        .is_err());
    }

    #[test]
    fn avisos_de_renovar_e_reajustar() {
        let d = conferir(recorrente()).unwrap(); // fim 31/10/2027, reajuste 01/11/2027, aviso 30
        let em = |a, m, dd| {
            avisos(
                &d,
                StatusContrato::Ativo,
                NaiveDate::from_ymd_opt(a, m, dd).unwrap(),
            )
        };
        assert_eq!(em(2027, 9, 1), Avisos::default());
        assert_eq!(
            em(2027, 10, 2),
            Avisos {
                renovar: true,
                vencido: false,
                reajustar: true
            }
        );
        assert!(em(2027, 11, 1).vencido);
        assert_eq!(
            avisos(&d, StatusContrato::Rascunho, dia(400)),
            Avisos::default(),
            "só o ativo avisa"
        );
    }

    #[test]
    fn data_base_do_reajuste() {
        let d = conferir(recorrente()).unwrap();
        assert_eq!(d.proximo_reajuste, NaiveDate::from_ymd_opt(2027, 11, 1));
        let d = conferir(DadosContrato {
            indice_reajuste: IndiceReajuste::Nenhum,
            proximo_reajuste: Some(dia(3)),
            ..recorrente()
        })
        .unwrap();
        assert_eq!(d.proximo_reajuste, None);
    }
}
