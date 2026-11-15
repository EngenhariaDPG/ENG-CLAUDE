//! As tabelas fiscais como dados (Financeiro 1.1): o regime da empresa, as faixas do Simples, os
//! tributos fora do Simples e as retenções na nota. Cada linha vale a partir de `vigente_desde`: a
//! regra de um dia é a linha de maior `vigente_desde` até aquele dia ([`vigente`]). Lei nova = linha
//! nova; a antiga continua valendo para trás. Sem banco, testável sozinho.

use crate::modelo::{dinheiro, mes};
use chrono::NaiveDate;
use eng_plataforma::campos::opcional;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// O regime tributário da empresa.
    #[derive(Default)]
    RegimeTributario {
        /// Simples Nacional (um DAS por mês, pelas faixas do anexo).
        #[default]
        Simples => "simples",
        /// Lucro presumido (PIS, COFINS e ISS por mês; IRPJ e CSLL por trimestre).
        Presumido => "presumido",
    }
}

enum_texto! {
    /// Quando a receita conta para o imposto.
    #[derive(Default)]
    BaseApuracao {
        /// Pela nota (o mês de competência do título).
        #[default]
        Competencia => "competencia",
        /// Pelo recebimento (o mês da baixa).
        Caixa => "caixa",
    }
}

/// O que se grava no regime a partir de um mês.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosRegime {
    /// A partir de quando (vira o dia 1 do mês).
    pub vigente_desde: Option<NaiveDate>,
    /// Simples ou presumido.
    pub regime: RegimeTributario,
    /// O anexo do Simples (`III`, `IV` ou `V`).
    pub anexo: Option<String>,
    /// Sujeito ao fator R (folha de 12 meses ≥ 28 % da receita: Anexo III; abaixo: Anexo V).
    pub fator_r: bool,
    /// Competência ou caixa.
    pub apuracao: BaseApuracao,
    /// Quando a empresa começou (para a receita de 12 meses proporcional do primeiro ano).
    pub inicio_atividade: Option<NaiveDate>,
    /// Observações.
    pub observacoes: Option<String>,
}

/// Uma faixa do Simples.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosFaixa {
    /// `III`, `IV` ou `V`.
    pub anexo: String,
    /// 1 a 6.
    pub faixa: i16,
    /// Receita de 12 meses até (R$).
    #[ts(type = "string")]
    pub receita_ate: Decimal,
    /// Alíquota nominal (%).
    #[ts(type = "string")]
    pub aliquota: Decimal,
    /// Parcela a deduzir (R$).
    #[ts(type = "string")]
    pub deduzir: Decimal,
    /// A partir de quando.
    pub vigente_desde: Option<NaiveDate>,
}

/// Um tributo calculado sobre a receita (fora do Simples, ou em todo regime).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosTributo {
    /// O código (`pis`, `irpj`…): a linha nova com o mesmo código substitui a antiga dali em diante.
    pub codigo: String,
    /// O nome.
    pub nome: String,
    /// `simples`, `presumido` ou `todos`.
    pub regime: String,
    /// `mensal` ou `trimestral`.
    pub periodo: String,
    /// Alíquota (%).
    #[ts(type = "string")]
    pub aliquota: Decimal,
    /// Presunção (% da receita que vira base; 100 = a receita inteira).
    #[ts(type = "string")]
    pub presuncao: Decimal,
    /// Só a receita acima deste valor no período entra (R$).
    #[ts(type = "string")]
    pub receita_acima: Decimal,
    /// Parte da base que não paga (R$ no período; o adicional do IRPJ: 60 mil no trimestre).
    #[ts(type = "string")]
    pub base_isenta: Decimal,
    /// O dia do vencimento no mês seguinte ao período.
    pub vence_dia: i16,
    /// A partir de quando.
    pub vigente_desde: Option<NaiveDate>,
    /// Observações.
    pub observacoes: Option<String>,
}

/// Uma retenção na nota.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosRetencao {
    /// `iss`, `inss`, `irrf` ou `pcc`.
    pub codigo: String,
    /// O nome.
    pub nome: String,
    /// Alíquota (%).
    #[ts(type = "string")]
    pub aliquota: Decimal,
    /// Retenção até este valor é dispensada (R$).
    #[ts(type = "string")]
    pub minimo: Decimal,
    /// Vale também para a empresa do Simples.
    pub no_simples: bool,
    /// A partir de quando.
    pub vigente_desde: Option<NaiveDate>,
    /// Observações.
    pub observacoes: Option<String>,
}

/// O que se grava na receita (e na folha) de um mês de antes de usar o programa.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosReceitaAnterior {
    /// O mês (vira o dia 1).
    pub mes: Option<NaiveDate>,
    /// A receita bruta do mês.
    #[ts(type = "string")]
    pub receita: Decimal,
    /// A folha do mês (pró-labore, salários e encargos), para o fator R.
    #[ts(type = "string")]
    pub folha: Decimal,
}

/// Os anexos que o programa calcula.
pub const ANEXOS: &[&str] = &["III", "IV", "V"];
/// Os códigos de retenção.
pub const RETENCOES: &[&str] = &["iss", "inss", "irrf", "pcc"];

/// Uma linha com data de início e uma chave (o código, ou o anexo e a faixa).
pub trait Vigente {
    /// A chave: duas linhas com a mesma chave se substituem no tempo.
    fn chave(&self) -> String;
    /// A partir de quando vale.
    fn desde(&self) -> NaiveDate;
}

/// As linhas que valem no dia `dia`: para cada chave, a de maior `vigente_desde` até o dia.
pub fn vigente<T: Vigente + Clone>(linhas: &[T], dia: NaiveDate) -> Vec<T> {
    let mut l: Vec<&T> = linhas.iter().filter(|x| x.desde() <= dia).collect();
    l.sort_by_key(|x| (x.chave(), std::cmp::Reverse(x.desde())));
    l.dedup_by_key(|x| x.chave());
    l.into_iter().cloned().collect()
}

/// A data de início obrigatória.
fn desde(d: Option<NaiveDate>) -> Resultado<NaiveDate> {
    d.ok_or_else(|| Erro::validacao("vigente_desde", "Informe a partir de quando vale"))
}

/// Percentual de 0 (incluído) a 100 (excluído).
fn percentual(campo: &str, v: Decimal) -> Resultado<Decimal> {
    if v < Decimal::ZERO || v >= Decimal::ONE_HUNDRED {
        return Err(Erro::validacao(campo, "Use um percentual de 0 a 99,99"));
    }
    Ok(v.round_dp(4))
}

/// Valor em reais não negativo, com duas casas.
fn nao_negativo(campo: &str, v: Decimal) -> Resultado<Decimal> {
    if v < Decimal::ZERO {
        return Err(Erro::validacao(campo, "O valor não pode ser negativo"));
    }
    Ok(dinheiro(v))
}

/// Confere o regime: data (vira o dia 1 do mês); no Simples, o anexo; o fator R só entre III e V.
pub fn conferir_regime(mut d: DadosRegime) -> Resultado<DadosRegime> {
    d.vigente_desde = Some(mes(desde(d.vigente_desde)?));
    d.anexo = opcional(&d.anexo).map(|a| a.to_uppercase());
    d.observacoes = opcional(&d.observacoes);
    match d.regime {
        RegimeTributario::Simples => {
            let a = d.anexo.as_deref().unwrap_or("");
            if !ANEXOS.contains(&a) {
                return Err(Erro::validacao("anexo", "Escolha o anexo do Simples"));
            }
            if d.fator_r && a == "IV" {
                return Err(Erro::validacao(
                    "fator_r",
                    "O fator R escolhe entre os anexos III e V",
                ));
            }
        }
        RegimeTributario::Presumido => {
            d.anexo = None;
            d.fator_r = false;
        }
    }
    Ok(d)
}

/// Confere a faixa do Simples.
pub fn conferir_faixa(mut d: DadosFaixa) -> Resultado<DadosFaixa> {
    d.vigente_desde = Some(desde(d.vigente_desde)?);
    d.anexo = d.anexo.trim().to_uppercase();
    if !ANEXOS.contains(&d.anexo.as_str()) {
        return Err(Erro::validacao("anexo", "Use o anexo III, IV ou V"));
    }
    if !(1..=6).contains(&d.faixa) {
        return Err(Erro::validacao("faixa", "A faixa vai de 1 a 6"));
    }
    if d.receita_ate <= Decimal::ZERO {
        return Err(Erro::validacao(
            "receita_ate",
            "Informe até que receita vale a faixa",
        ));
    }
    d.receita_ate = dinheiro(d.receita_ate);
    d.aliquota = percentual("aliquota", d.aliquota)?;
    d.deduzir = nao_negativo("deduzir", d.deduzir)?;
    Ok(d)
}

/// Confere o tributo: código e nome, regime, período, percentuais, dia do vencimento.
pub fn conferir_tributo(mut d: DadosTributo) -> Resultado<DadosTributo> {
    d.vigente_desde = Some(desde(d.vigente_desde)?);
    d.codigo = d.codigo.trim().to_lowercase().replace(' ', "_");
    d.nome = d.nome.trim().to_string();
    d.observacoes = opcional(&d.observacoes);
    if d.codigo.is_empty() || d.codigo.len() > 20 || d.codigo == "simples" {
        return Err(Erro::validacao(
            "codigo",
            "Dê um código curto (até 20 letras; \"simples\" é o DAS)",
        ));
    }
    if d.nome.is_empty() {
        return Err(Erro::validacao("nome", "Dê um nome ao tributo"));
    }
    if !["simples", "presumido", "todos"].contains(&d.regime.as_str()) {
        return Err(Erro::validacao("regime", "Escolha em que regime vale"));
    }
    if !["mensal", "trimestral"].contains(&d.periodo.as_str()) {
        return Err(Erro::validacao("periodo", "Mensal ou trimestral"));
    }
    d.aliquota = percentual("aliquota", d.aliquota)?;
    if d.presuncao <= Decimal::ZERO || d.presuncao > Decimal::ONE_HUNDRED {
        return Err(Erro::validacao(
            "presuncao",
            "A presunção vai de 0,01 a 100 %",
        ));
    }
    d.presuncao = d.presuncao.round_dp(4);
    d.receita_acima = nao_negativo("receita_acima", d.receita_acima)?;
    d.base_isenta = nao_negativo("base_isenta", d.base_isenta)?;
    if !(1..=31).contains(&d.vence_dia) {
        return Err(Erro::validacao("vence_dia", "O dia vai de 1 a 31"));
    }
    Ok(d)
}

/// Confere a retenção.
pub fn conferir_retencao(mut d: DadosRetencao) -> Resultado<DadosRetencao> {
    d.vigente_desde = Some(desde(d.vigente_desde)?);
    d.codigo = d.codigo.trim().to_lowercase();
    d.nome = d.nome.trim().to_string();
    d.observacoes = opcional(&d.observacoes);
    if !RETENCOES.contains(&d.codigo.as_str()) {
        return Err(Erro::validacao("codigo", "Use ISS, INSS, IRRF ou PCC"));
    }
    if d.nome.is_empty() {
        return Err(Erro::validacao("nome", "Dê um nome à retenção"));
    }
    d.aliquota = percentual("aliquota", d.aliquota)?;
    d.minimo = nao_negativo("minimo", d.minimo)?;
    Ok(d)
}

/// Confere a receita anterior: o mês (vira o dia 1) e valores não negativos.
pub fn conferir_receita_anterior(mut d: DadosReceitaAnterior) -> Resultado<DadosReceitaAnterior> {
    d.mes = Some(mes(d
        .mes
        .ok_or_else(|| Erro::validacao("mes", "Informe o mês"))?));
    d.receita = nao_negativo("receita", d.receita)?;
    d.folha = nao_negativo("folha", d.folha)?;
    Ok(d)
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    #[derive(Clone, Debug, PartialEq)]
    struct L(&'static str, NaiveDate, i32);
    impl Vigente for L {
        fn chave(&self) -> String {
            self.0.into()
        }
        fn desde(&self) -> NaiveDate {
            self.1
        }
    }

    fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, dia).unwrap()
    }

    #[test]
    fn vale_a_linha_mais_nova_ate_o_dia() {
        let l = [
            L("iss", d(2003, 1, 1), 5),
            L("iss", d(2027, 1, 1), 3),
            L("pis", d(2003, 1, 1), 1),
        ];
        let antes: Vec<i32> = vigente(&l, d(2026, 12, 31)).iter().map(|x| x.2).collect();
        assert_eq!(antes, [5, 1], "a regra antiga vale até a véspera da troca");
        let depois: Vec<i32> = vigente(&l, d(2027, 1, 1)).iter().map(|x| x.2).collect();
        assert_eq!(depois, [3, 1]);
        assert!(vigente(&l, d(2002, 1, 1)).is_empty());
    }

    #[test]
    fn regime_e_tabelas_conferidos() {
        let r = conferir_regime(DadosRegime {
            vigente_desde: Some(d(2026, 3, 17)),
            anexo: Some("v".into()),
            fator_r: true,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(r.vigente_desde, Some(d(2026, 3, 1)));
        assert_eq!(r.anexo.as_deref(), Some("V"));
        let sem_anexo = conferir_regime(DadosRegime {
            vigente_desde: Some(d(2026, 1, 1)),
            ..Default::default()
        });
        assert!(matches!(sem_anexo, Err(Erro::Validacao { .. })));
        let presumido = conferir_regime(DadosRegime {
            vigente_desde: Some(d(2026, 1, 1)),
            regime: RegimeTributario::Presumido,
            anexo: Some("III".into()),
            fator_r: true,
            ..Default::default()
        })
        .unwrap();
        assert_eq!((presumido.anexo, presumido.fator_r), (None, false));
        let t = conferir_tributo(DadosTributo {
            codigo: "CBS teste".into(),
            nome: "CBS".into(),
            regime: "todos".into(),
            periodo: "mensal".into(),
            aliquota: dec!(0.9),
            presuncao: dec!(100),
            vence_dia: 25,
            vigente_desde: Some(d(2027, 1, 1)),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(t.codigo, "cbs_teste");
        let ret = conferir_retencao(DadosRetencao {
            codigo: "csll".into(),
            nome: "x".into(),
            vigente_desde: Some(d(2026, 1, 1)),
            ..Default::default()
        });
        assert!(ret.is_err(), "CSLL entra no PCC");
    }
}
