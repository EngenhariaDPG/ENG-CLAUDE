//! Os títulos, as baixas, as contas, as categorias e as despesas fixas, e as regras de cada um (sem
//! banco, testável sozinho).

use chrono::NaiveDate;
use eng_plataforma::campos::opcional;
use eng_plataforma::dinheiro::arredondar;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

enum_texto! {
    /// A receber (do cliente) ou a pagar (ao fornecedor).
    #[derive(Default)]
    TipoTitulo {
        /// Entra dinheiro.
        #[default]
        Receber => "receber",
        /// Sai dinheiro.
        Pagar => "pagar",
    }
}

enum_texto! {
    /// Em que pé está o título (as baixas decidem, menos o cancelado).
    #[derive(Default)]
    StatusTitulo {
        /// Nada pago.
        #[default]
        Aberto => "aberto",
        /// Pago em parte.
        Parcial => "parcial",
        /// Quitado.
        Pago => "pago",
        /// Não vale mais (com o motivo).
        Cancelado => "cancelado",
    }
}

enum_texto! {
    /// Como o dinheiro entrou ou saiu.
    #[derive(Default)]
    FormaPagamento {
        /// PIX.
        #[default]
        Pix => "pix",
        /// Boleto.
        Boleto => "boleto",
        /// Transferência (TED/DOC).
        Transferencia => "transferencia",
        /// Dinheiro.
        Dinheiro => "dinheiro",
        /// Cartão.
        Cartao => "cartao",
        /// Cheque.
        Cheque => "cheque",
        /// Outro.
        Outro => "outro",
    }
}

/// O que se edita num título lançado à mão (o que vem do ERP só muda pelo ERP).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosTitulo {
    /// A receber ou a pagar.
    pub tipo: TipoTitulo,
    /// O cliente ou o fornecedor.
    pub pessoa: String,
    /// CNPJ ou CPF (só os números).
    pub pessoa_documento: Option<String>,
    /// O que é.
    pub descricao: String,
    /// A categoria (plano de contas).
    pub categoria_id: Option<i64>,
    /// O mês a que se refere (vazio = o do vencimento).
    pub competencia: Option<NaiveDate>,
    /// O vencimento.
    pub vencimento: Option<NaiveDate>,
    /// O valor.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// O que o cliente retém na nota.
    #[ts(type = "string")]
    pub retencoes: Decimal,
    /// O detalhe das retenções (`{"iss": "50.00"}`), quando calculadas pelas regras (Financeiro 1.1);
    /// com detalhe, `retencoes` é a soma dele.
    #[ts(type = "Record<string, string> | null")]
    pub retencoes_detalhe: Option<BTreeMap<String, Decimal>>,
    /// O número da nota fiscal emitida fora.
    pub documento_fiscal: Option<String>,
    /// Observações.
    pub observacoes: Option<String>,
    /// O projeto do ERP (1.3): a despesa ou a receita lançada nele.
    #[ts(optional = nullable)]
    pub projeto_id: Option<i64>,
    /// O nome do projeto para mostrar ("PRJ-2026-0007 · Inspeção NR-13").
    #[ts(optional = nullable)]
    pub projeto: Option<String>,
}

/// Uma baixa nova (pagamento ou recebimento).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct NovaBaixa {
    /// A conta por onde passou (vazia = a padrão).
    pub conta_id: Option<i64>,
    /// O dia (vazio = hoje).
    pub data: Option<NaiveDate>,
    /// O que abate do título (vazio = o saldo inteiro).
    #[ts(type = "string | null")]
    pub valor: Option<Decimal>,
    /// Juros cobrados ou pagos.
    #[ts(type = "string")]
    pub juros: Decimal,
    /// Multa.
    #[ts(type = "string")]
    pub multa: Decimal,
    /// Desconto dado ou recebido (abate do título sem entrar dinheiro).
    #[ts(type = "string")]
    pub desconto: Decimal,
    /// Como.
    pub forma: FormaPagamento,
    /// Observação.
    pub obs: Option<String>,
}

/// O que se edita numa conta bancária ou no caixa.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosConta {
    /// Nome ("Banco do Brasil PJ", "Caixa").
    pub nome: String,
    /// `banco` ou `caixa`.
    pub tipo: String,
    /// Banco.
    pub banco: Option<String>,
    /// Agência.
    pub agencia: Option<String>,
    /// Número da conta.
    pub numero: Option<String>,
    /// O saldo no dia `saldo_em`.
    #[ts(type = "string")]
    pub saldo_inicial: Decimal,
    /// O dia do saldo de partida (vazio = hoje).
    pub saldo_em: Option<NaiveDate>,
    /// A que vem escolhida na baixa.
    pub padrao: bool,
}

/// O que se edita numa categoria do plano de contas.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosCategoria {
    /// Nome.
    pub nome: String,
    /// `receita` ou `despesa`.
    pub tipo: String,
    /// A linha do DRE (`receita_servicos`, `impostos`, `custo_servicos`…).
    pub grupo: String,
    /// Entra na folha do fator R do Simples (pró-labore, salários e encargos).
    pub folha: bool,
}

/// O que se edita numa despesa fixa.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosRecorrencia {
    /// O que é ("Aluguel da sala").
    pub descricao: String,
    /// A quem se paga.
    pub pessoa: Option<String>,
    /// A categoria.
    pub categoria_id: Option<i64>,
    /// O valor de cada mês.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// O dia do vencimento (31 vira o último dia nos meses curtos).
    pub dia_vencimento: i16,
    /// O primeiro mês.
    pub inicio: Option<NaiveDate>,
    /// O último (vazio = sem fim).
    pub fim: Option<NaiveDate>,
}

/// Por que um título não vale mais, ou por que uma baixa foi desfeita.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Motivo {
    /// O motivo (obrigatório).
    pub motivo: String,
    /// Quando (vazio = hoje).
    pub em: Option<NaiveDate>,
}

/// Os grupos do DRE que uma categoria pode ter.
pub const GRUPOS: &[&str] = &[
    "receita_servicos",
    "outras_receitas",
    "impostos",
    "custo_servicos",
    "despesas_operacionais",
    "despesas_financeiras",
    "investimentos",
    "retiradas",
];

/// O valor em reais com duas casas ("900" vira "900.00").
pub fn dinheiro(v: Decimal) -> Decimal {
    let mut v = arredondar(v);
    v.rescale(2);
    v
}

/// O dia 1 do mês de `d`.
pub fn mes(d: NaiveDate) -> NaiveDate {
    use chrono::Datelike;
    d.with_day(1).unwrap_or(d)
}

/// Confere o título lançado à mão: pessoa, descrição, vencimento e valor maior que zero
/// obrigatórios; retenções não negativas e menores que o valor; a competência vira o dia 1 do mês
/// (vazia = o mês do vencimento); documento só com números.
pub fn conferir_titulo(mut d: DadosTitulo) -> Resultado<DadosTitulo> {
    // sem projeto, sem o nome dele (o nome só acompanha o id)
    if d.projeto_id.is_none() {
        d.projeto = None;
    }
    d.pessoa = d.pessoa.trim().to_string();
    if d.pessoa.is_empty() {
        let quem = if d.tipo == TipoTitulo::Receber {
            "o cliente"
        } else {
            "o fornecedor"
        };
        return Err(Erro::validacao("pessoa", format!("Informe {quem}")));
    }
    d.descricao = d.descricao.trim().to_string();
    if d.descricao.is_empty() {
        return Err(Erro::validacao("descricao", "Diga o que é"));
    }
    let venc = d
        .vencimento
        .ok_or_else(|| Erro::validacao("vencimento", "Informe o vencimento"))?;
    if d.valor <= Decimal::ZERO {
        return Err(Erro::validacao("valor", "O valor é maior que zero"));
    }
    // com o detalhe, o total retido é a soma dele (sem as que ficaram em zero)
    if let Some(det) = d.retencoes_detalhe.take() {
        let det: BTreeMap<String, Decimal> = det
            .into_iter()
            .filter(|(_, v)| *v > Decimal::ZERO)
            .map(|(k, v)| (k, dinheiro(v)))
            .collect();
        d.retencoes = det.values().copied().sum();
        d.retencoes_detalhe = (!det.is_empty()).then_some(det);
    }
    if d.retencoes < Decimal::ZERO || d.retencoes >= d.valor {
        return Err(Erro::validacao(
            "retencoes",
            "As retenções ficam entre zero e o valor",
        ));
    }
    d.valor = dinheiro(d.valor);
    d.retencoes = dinheiro(d.retencoes);
    d.competencia = Some(mes(d.competencia.unwrap_or(venc)));
    d.pessoa_documento = opcional(&d.pessoa_documento)
        .map(|x| x.chars().filter(char::is_ascii_digit).collect::<String>())
        .filter(|x| !x.is_empty());
    d.documento_fiscal = opcional(&d.documento_fiscal);
    d.observacoes = opcional(&d.observacoes);
    Ok(d)
}

/// As contas de um título pelas baixas que valem: (quitado, saldo, status). Quitado é o valor das
/// baixas mais os descontos; o saldo é o líquido (valor − retenções) menos o quitado.
pub fn situacao(
    valor: Decimal,
    retencoes: Decimal,
    baixas: &[(Decimal, Decimal)],
) -> (Decimal, Decimal, StatusTitulo) {
    let quitado: Decimal = baixas.iter().map(|(v, desconto)| v + desconto).sum();
    let saldo = (valor - retencoes - quitado).max(Decimal::ZERO);
    let status = if saldo.is_zero() {
        StatusTitulo::Pago
    } else if quitado > Decimal::ZERO {
        StatusTitulo::Parcial
    } else {
        StatusTitulo::Aberto
    };
    (dinheiro(quitado), dinheiro(saldo), status)
}

/// Confere a baixa contra o `saldo` do título: vazia = o saldo inteiro; valor maior que zero;
/// juros, multa e desconto não negativos; valor + desconto até o saldo (o que passar é juros ou
/// multa); a data não é futura (vazia = hoje).
pub fn conferir_baixa(mut b: NovaBaixa, saldo: Decimal, hoje: NaiveDate) -> Resultado<NovaBaixa> {
    if saldo <= Decimal::ZERO {
        return Err(Erro::Regra("O título já está quitado".into()));
    }
    let valor = dinheiro(b.valor.unwrap_or(saldo - b.desconto));
    if valor <= Decimal::ZERO {
        return Err(Erro::validacao("valor", "O valor é maior que zero"));
    }
    if [b.juros, b.multa, b.desconto]
        .iter()
        .any(|x| *x < Decimal::ZERO)
    {
        return Err(Erro::validacao(
            "juros",
            "Juros, multa e desconto não são negativos",
        ));
    }
    if valor + b.desconto > saldo {
        return Err(Erro::validacao(
            "valor",
            format!("Passa do saldo do título ({saldo}); o que for a mais é juros ou multa"),
        ));
    }
    let data = b.data.unwrap_or(hoje);
    if data > hoje {
        return Err(Erro::validacao("data", "A data não pode ser futura"));
    }
    b.valor = Some(valor);
    b.data = Some(data);
    b.juros = dinheiro(b.juros);
    b.multa = dinheiro(b.multa);
    b.desconto = dinheiro(b.desconto);
    b.obs = opcional(&b.obs);
    Ok(b)
}

/// Confere um motivo (cancelar título, estornar baixa): obrigatório; data não futura.
pub fn conferir_motivo(mut m: Motivo, hoje: NaiveDate) -> Resultado<Motivo> {
    m.motivo = m.motivo.trim().to_string();
    if m.motivo.is_empty() {
        return Err(Erro::validacao("motivo", "Diga o motivo"));
    }
    let em = m.em.unwrap_or(hoje);
    if em > hoje {
        return Err(Erro::validacao("em", "A data não pode ser futura"));
    }
    m.em = Some(em);
    Ok(m)
}

/// Confere a conta: nome; tipo banco ou caixa; saldo de partida com duas casas (vazio o dia = hoje).
pub fn conferir_conta(mut d: DadosConta, hoje: NaiveDate) -> Resultado<DadosConta> {
    d.nome = d.nome.trim().to_string();
    if d.nome.is_empty() {
        return Err(Erro::validacao("nome", "Dê um nome à conta"));
    }
    if d.tipo.is_empty() {
        d.tipo = "banco".into();
    }
    if !matches!(d.tipo.as_str(), "banco" | "caixa") {
        return Err(Erro::validacao("tipo", "Banco ou caixa"));
    }
    for t in [&mut d.banco, &mut d.agencia, &mut d.numero] {
        *t = opcional(t);
    }
    d.saldo_inicial = dinheiro(d.saldo_inicial);
    d.saldo_em = Some(d.saldo_em.unwrap_or(hoje));
    Ok(d)
}

/// Confere a categoria: nome; tipo receita ou despesa; um grupo do DRE conhecido.
pub fn conferir_categoria(mut d: DadosCategoria) -> Resultado<DadosCategoria> {
    d.nome = d.nome.trim().to_string();
    if d.nome.is_empty() {
        return Err(Erro::validacao("nome", "Dê um nome à categoria"));
    }
    if !matches!(d.tipo.as_str(), "receita" | "despesa") {
        return Err(Erro::validacao("tipo", "Receita ou despesa"));
    }
    if !GRUPOS.contains(&d.grupo.as_str()) {
        return Err(Erro::validacao("grupo", "Escolha a linha do DRE"));
    }
    // só despesa entra na folha do fator R
    d.folha = d.folha && d.tipo == "despesa";
    Ok(d)
}

/// Confere a despesa fixa: descrição, valor maior que zero, dia de 1 a 31, início; o fim não vem
/// antes do início; o fim vira o dia 1 do mês (o início fica no dia: o vencimento antes dele não conta).
pub fn conferir_recorrencia(mut d: DadosRecorrencia) -> Resultado<DadosRecorrencia> {
    d.descricao = d.descricao.trim().to_string();
    if d.descricao.is_empty() {
        return Err(Erro::validacao("descricao", "Diga o que é"));
    }
    if d.valor <= Decimal::ZERO {
        return Err(Erro::validacao("valor", "O valor é maior que zero"));
    }
    if !(1..=31).contains(&d.dia_vencimento) {
        return Err(Erro::validacao("dia_vencimento", "O dia vai de 1 a 31"));
    }
    let inicio = d
        .inicio
        .ok_or_else(|| Erro::validacao("inicio", "Informe o primeiro mês"))?;
    d.inicio = Some(inicio);
    d.fim = d.fim.map(mes);
    if d.fim.is_some_and(|f| f < mes(inicio)) {
        return Err(Erro::validacao(
            "fim",
            "O último mês vem depois do primeiro",
        ));
    }
    d.valor = dinheiro(d.valor);
    d.pessoa = opcional(&d.pessoa);
    Ok(d)
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    fn dia(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, d).unwrap()
    }

    fn titulo() -> DadosTitulo {
        DadosTitulo {
            pessoa: "Condomínio Exemplo".into(),
            descricao: "Laudo".into(),
            vencimento: Some(dia(20)),
            valor: dec!(1000),
            ..Default::default()
        }
    }

    #[test]
    fn titulo_obrigatorios_e_competencia() {
        assert!(conferir_titulo(DadosTitulo {
            pessoa: " ".into(),
            ..titulo()
        })
        .is_err());
        assert!(conferir_titulo(DadosTitulo {
            vencimento: None,
            ..titulo()
        })
        .is_err());
        assert!(conferir_titulo(DadosTitulo {
            valor: dec!(0),
            ..titulo()
        })
        .is_err());
        assert!(conferir_titulo(DadosTitulo {
            retencoes: dec!(1000),
            ..titulo()
        })
        .is_err());
        let t = conferir_titulo(DadosTitulo {
            pessoa_documento: Some("11.222.333/0001-xx".into()),
            ..titulo()
        })
        .unwrap();
        assert_eq!((t.competencia, t.valor), (Some(dia(1)), dec!(1000.00)));
        assert_eq!(t.pessoa_documento.as_deref(), Some("112223330001"));
    }

    #[test]
    fn situacao_pelas_baixas() {
        assert_eq!(
            situacao(dec!(1000), dec!(0), &[]),
            (dec!(0.00), dec!(1000.00), StatusTitulo::Aberto)
        );
        assert_eq!(
            situacao(dec!(1000), dec!(110), &[(dec!(400), dec!(0))]).2,
            StatusTitulo::Parcial
        );
        // 1.000 com 110 retidos: o líquido 890 quita (400 + 480 + 10 de desconto)
        let (q, s, st) = situacao(
            dec!(1000),
            dec!(110),
            &[(dec!(400), dec!(0)), (dec!(480), dec!(10))],
        );
        assert_eq!((q, s, st), (dec!(890.00), dec!(0.00), StatusTitulo::Pago));
    }

    #[test]
    fn baixa_no_saldo() {
        let b = conferir_baixa(NovaBaixa::default(), dec!(890), dia(14)).unwrap();
        assert_eq!(
            (b.valor, b.data),
            (Some(dec!(890.00)), Some(dia(14))),
            "vazia = o saldo"
        );
        let com_desconto = NovaBaixa {
            desconto: dec!(10),
            ..Default::default()
        };
        assert_eq!(
            conferir_baixa(com_desconto, dec!(890), dia(14))
                .unwrap()
                .valor,
            Some(dec!(880.00))
        );
        let demais = NovaBaixa {
            valor: Some(dec!(900)),
            ..Default::default()
        };
        assert!(conferir_baixa(demais, dec!(890), dia(14)).is_err());
        let futura = NovaBaixa {
            data: Some(dia(15)),
            ..Default::default()
        };
        assert!(conferir_baixa(futura, dec!(890), dia(14)).is_err());
        assert!(
            conferir_baixa(NovaBaixa::default(), dec!(0), dia(14)).is_err(),
            "quitado"
        );
        let juros = NovaBaixa {
            valor: Some(dec!(890)),
            juros: dec!(8.9),
            multa: dec!(17.8),
            ..Default::default()
        };
        assert!(
            conferir_baixa(juros, dec!(890), dia(14)).is_ok(),
            "o que passa é juros e multa"
        );
    }

    #[test]
    fn cadastros() {
        assert!(conferir_motivo(Motivo::default(), dia(14)).is_err());
        assert!(conferir_conta(DadosConta::default(), dia(14)).is_err());
        let c = conferir_conta(
            DadosConta {
                nome: "Caixa".into(),
                tipo: "caixa".into(),
                ..Default::default()
            },
            dia(14),
        )
        .unwrap();
        assert_eq!(c.saldo_em, Some(dia(14)));
        assert!(conferir_categoria(DadosCategoria {
            nome: "X".into(),
            tipo: "receita".into(),
            grupo: "lucro".into(),
            ..Default::default()
        })
        .is_err());
        let r = DadosRecorrencia {
            descricao: "Aluguel".into(),
            valor: dec!(1200),
            dia_vencimento: 5,
            inicio: Some(dia(14)),
            ..Default::default()
        };
        assert_eq!(
            conferir_recorrencia(r.clone()).unwrap().inicio,
            Some(dia(14)),
            "o início fica no dia (o vencimento antes dele não conta)"
        );
        assert!(conferir_recorrencia(DadosRecorrencia {
            dia_vencimento: 0,
            ..r.clone()
        })
        .is_err());
        assert!(conferir_recorrencia(DadosRecorrencia {
            fim: NaiveDate::from_ymd_opt(2026, 10, 1),
            ..r
        })
        .is_err());
    }
}
