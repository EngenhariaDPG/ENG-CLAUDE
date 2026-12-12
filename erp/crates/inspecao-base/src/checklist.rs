//! A pergunta do checklist (o modelo do tipo ou o do equipamento), igual no ERP e no celular.
//!
//! Desde a fase 11 (F11-R01) a pergunta tem o formato da resposta: conformidade (o de sempre), medição (o número com a
//! unidade e a faixa aceitável), sim ou não (com a resposta certa), lista (as opções) e texto. Também tem a seção, a
//! referência da norma, a ajuda e a foto obrigatória. Tudo fica em [`DefinicaoItem`], achatado no JSON: o checklist
//! antigo (`{id, texto}`) continua valendo como conformidade.
//!
//! Desde a fase 18 (F18-R02) a pergunta também diz de quem costuma ser a pendência ([`Responsavel`]): o dono do
//! equipamento (a locadora) ou a obra. Sem nada, o dono do equipamento.

use crate::inspecao::Resposta;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// O formato da resposta de uma pergunta.
    Formato {
        /// Conforme, não conforme ou não se aplica (o RT escolhe).
        Conformidade => "conformidade",
        /// Um número com unidade: fora da faixa aceitável é não conforme.
        Medicao => "medicao",
        /// Sim ou não: a resposta diferente da certa é não conforme.
        SimNao => "sim_nao",
        /// Uma das opções (só informa).
        Lista => "lista",
        /// Um texto (só informa).
        Texto => "texto",
    }
}

enum_texto! {
    /// Quem resolve a pendência (fase 18, F18-R01): o dono do equipamento ou a obra onde ele está.
    Responsavel {
        /// O cliente dono do equipamento (a locadora): o padrão, também para as pendências antigas.
        Dono => "dono",
        /// A obra (a construtora): o guarda-corpo do pavimento, o isolamento da área, a energia.
        Obra => "obra",
    }
}

impl Default for Responsavel {
    fn default() -> Self {
        Responsavel::Dono
    }
}

impl Default for Formato {
    fn default() -> Self {
        Formato::Conformidade
    }
}

/// Como a pergunta se responde e onde ela fica no checklist (F11-R01).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Default)]
pub struct DefinicaoItem {
    /// O formato da resposta (sem nada: conformidade).
    #[serde(default)]
    #[ts(as = "Option<Formato>", optional)]
    pub formato: Formato,
    /// A seção ("Estrutura", "Freios", "Elétrica").
    #[serde(default)]
    #[ts(optional = nullable)]
    pub secao: Option<String>,
    /// A referência da norma ("NR-18", "NBR 16200").
    #[serde(default)]
    #[ts(optional = nullable)]
    pub referencia: Option<String>,
    /// A ajuda para quem inspeciona (como medir, o que olhar).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub ajuda: Option<String>,
    /// A unidade da medição ("V", "mm", "kgf").
    #[serde(default)]
    #[ts(optional = nullable)]
    pub unidade: Option<String>,
    /// O menor valor aceitável da medição.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub minimo: Option<f64>,
    /// O maior valor aceitável da medição.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub maximo: Option<f64>,
    /// As opções da lista.
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub opcoes: Vec<String>,
    /// No sim ou não, a resposta certa (`true` = sim). Sem ela, a resposta só informa.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub esperado: Option<bool>,
    /// O item só fecha com foto (a não ser "não se aplica").
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub foto_obrigatoria: bool,
    /// De quem é a pendência quando a resposta é não conforme (F18-R02): no modelo, o padrão; na inspeção, o que o
    /// RT escolheu. Sem nada, o dono do equipamento.
    #[serde(default)]
    #[ts(as = "Option<Responsavel>", optional)]
    pub responsavel: Responsavel,
}

/// Uma pergunta do checklist (o modelo do tipo ou o do equipamento). Nas telas é `ItemChecklistEquipamento`
/// (o catálogo já tem um `ItemChecklist`).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(rename = "ItemChecklistEquipamento")]
pub struct ItemChecklist {
    /// Identificador do item (as respostas da inspeção usam ele).
    pub id: String,
    /// O que verificar.
    pub texto: String,
    /// O formato da resposta, a seção, a referência e o resto (F11-R01).
    #[serde(flatten)]
    #[ts(flatten)]
    pub definicao: DefinicaoItem,
}

impl ItemChecklist {
    /// Uma pergunta de conformidade (o checklist de sempre).
    pub fn simples(id: impl Into<String>, texto: impl Into<String>) -> Self {
        ItemChecklist {
            id: id.into(),
            texto: texto.into(),
            definicao: DefinicaoItem::default(),
        }
    }
}

/// Um texto aparado e cortado em `max` letras; vazio = `None`.
fn curto(t: Option<String>, max: usize) -> Option<String> {
    t.map(|t| t.trim().chars().take(max).collect::<String>())
        .filter(|t| !t.is_empty())
}

/// Confere o formato de uma pergunta (F11-R01): os textos aparados e o que o formato pede. O que o formato não usa
/// fica limpo (a lista sem opções não fica com a faixa da medição).
pub fn conferir_pergunta(i: &mut ItemChecklist) -> Resultado<()> {
    let d = &mut i.definicao;
    let erro = |m: &str| Erro::validacao("itens", format!("\"{}\": {m}", i.texto));
    d.secao = curto(d.secao.take(), 80);
    d.referencia = curto(d.referencia.take(), 120);
    d.ajuda = curto(d.ajuda.take(), 500);
    d.unidade = curto(d.unidade.take(), 12);
    d.opcoes = d
        .opcoes
        .iter()
        .map(|o| o.trim().chars().take(80).collect::<String>())
        .filter(|o| !o.is_empty())
        .collect();
    d.opcoes.dedup();
    if d.formato != Formato::Medicao {
        (d.unidade, d.minimo, d.maximo) = (None, None, None);
    }
    if d.formato != Formato::Lista {
        d.opcoes.clear();
    }
    if d.formato != Formato::SimNao {
        d.esperado = None;
    }
    match d.formato {
        Formato::Medicao => {
            if [d.minimo, d.maximo]
                .iter()
                .flatten()
                .any(|n| !n.is_finite())
            {
                return Err(erro("a faixa tem de ser em números"));
            }
            if let (Some(a), Some(b)) = (d.minimo, d.maximo) {
                if a > b {
                    return Err(erro("o mínimo passa do máximo"));
                }
            }
        }
        Formato::Lista if d.opcoes.len() < 2 => {
            return Err(erro("a lista precisa de duas opções ou mais"))
        }
        Formato::Lista if d.opcoes.len() > 20 => return Err(erro("a lista vai até 20 opções")),
        _ => {}
    }
    Ok(())
}

/// Confere a lista de perguntas: os textos aparados, as vazias fora, os ids únicos (a que vem sem id ganha um) e
/// cada pergunta pelo formato. Até 300 perguntas.
pub fn conferir_lista(itens: Vec<ItemChecklist>) -> Resultado<Vec<ItemChecklist>> {
    let mut usados = std::collections::HashSet::new();
    let mut saida = Vec::new();
    for mut i in itens {
        i.texto = i.texto.trim().chars().take(300).collect();
        if i.texto.is_empty() {
            continue;
        }
        i.id = i.id.trim().chars().take(40).collect();
        if i.id.is_empty() || usados.contains(&i.id) {
            i.id = (1..)
                .map(|n| format!("c{n}"))
                .find(|c| !usados.contains(c))
                .unwrap_or_default();
        }
        conferir_pergunta(&mut i)?;
        usados.insert(i.id.clone());
        saida.push(i);
    }
    if saida.len() > 300 {
        return Err(Erro::validacao(
            "checklist",
            "O checklist vai até 300 itens",
        ));
    }
    Ok(saida)
}

/// O número escrito no celular ("12,5", "12.5", " 230 ").
pub fn numero(valor: &str) -> Option<f64> {
    valor
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
}

/// A resposta que o valor dá, pelo formato (F11-R01). `None`: o formato não calcula (conformidade) ou o valor não
/// serve (número que não é número, opção que não está na lista, texto vazio).
pub fn resposta_do_valor(d: &DefinicaoItem, valor: &str) -> Option<Resposta> {
    let v = valor.trim();
    match d.formato {
        Formato::Conformidade => None,
        Formato::Medicao => {
            let n = numero(v)?;
            let dentro = d.minimo.is_none_or(|m| n >= m) && d.maximo.is_none_or(|m| n <= m);
            Some(if dentro {
                Resposta::Conforme
            } else {
                Resposta::NaoConforme
            })
        }
        Formato::SimNao => {
            let sim = match v {
                "sim" => true,
                "nao" => false,
                _ => return None,
            };
            Some(match d.esperado {
                Some(e) if e == sim => Resposta::Conforme,
                Some(_) => Resposta::NaoConforme,
                None => Resposta::Informado,
            })
        }
        Formato::Lista => d
            .opcoes
            .iter()
            .any(|o| o == v)
            .then_some(Resposta::Informado),
        Formato::Texto => (!v.is_empty()).then_some(Resposta::Informado),
    }
}

/// A faixa aceitável da medição em texto ("de 200 a 240 V", "até 4 Ω", "a partir de 1500 kgf").
pub fn faixa(d: &DefinicaoItem) -> Option<String> {
    let num = |n: f64| {
        let t = format!("{n}");
        t.replace('.', ",")
    };
    let u = d
        .unidade
        .as_deref()
        .map(|u| format!(" {u}"))
        .unwrap_or_default();
    match (d.minimo, d.maximo) {
        (Some(a), Some(b)) => Some(format!("de {} a {}{u}", num(a), num(b))),
        (None, Some(b)) => Some(format!("até {}{u}", num(b))),
        (Some(a), None) => Some(format!("a partir de {}{u}", num(a))),
        (None, None) => None,
    }
}

/// O valor como sai no relatório: a medição com a unidade e a faixa ("232 V (de 200 a 240 V)"), o sim ou não por
/// extenso, o resto como foi escrito. Vazio = nada a mostrar.
pub fn valor_para_ler(d: &DefinicaoItem, valor: Option<&str>) -> Option<String> {
    let v = valor.map(str::trim).filter(|v| !v.is_empty())?;
    Some(match d.formato {
        Formato::Medicao => {
            let u = d
                .unidade
                .as_deref()
                .map(|u| format!(" {u}"))
                .unwrap_or_default();
            match faixa(d) {
                Some(f) => format!("{v}{u} ({f})"),
                None => format!("{v}{u}"),
            }
        }
        Formato::SimNao => match v {
            "sim" => "Sim".into(),
            "nao" => "Não".into(),
            outro => outro.into(),
        },
        _ => v.into(),
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F11-R01] a resposta pelo valor: medição na faixa, sim ou não com a resposta certa, lista e texto.
    #[test]
    fn f11_r01_resposta_pelo_valor() {
        let med = DefinicaoItem {
            formato: Formato::Medicao,
            unidade: Some("V".into()),
            minimo: Some(200.0),
            maximo: Some(240.0),
            ..Default::default()
        };
        assert_eq!(resposta_do_valor(&med, "220"), Some(Resposta::Conforme));
        assert_eq!(
            resposta_do_valor(&med, "245,5"),
            Some(Resposta::NaoConforme)
        );
        assert_eq!(resposta_do_valor(&med, "duzentos"), None);
        assert_eq!(faixa(&med).as_deref(), Some("de 200 a 240 V"));
        assert_eq!(
            valor_para_ler(&med, Some("232")).as_deref(),
            Some("232 V (de 200 a 240 V)")
        );
        assert_eq!(valor_para_ler(&med, Some(" ")), None);
        let sn = DefinicaoItem {
            formato: Formato::SimNao,
            esperado: Some(true),
            ..Default::default()
        };
        assert_eq!(resposta_do_valor(&sn, "sim"), Some(Resposta::Conforme));
        assert_eq!(resposta_do_valor(&sn, "nao"), Some(Resposta::NaoConforme));
        assert_eq!(valor_para_ler(&sn, Some("nao")).as_deref(), Some("Não"));
        let lista = DefinicaoItem {
            formato: Formato::Lista,
            opcoes: vec!["Magnético".into(), "Centrífugo".into()],
            ..Default::default()
        };
        assert_eq!(
            resposta_do_valor(&lista, "Centrífugo"),
            Some(Resposta::Informado)
        );
        assert_eq!(resposta_do_valor(&lista, "Outro"), None);
        // a conferência da pergunta: o que o formato não usa fica limpo; a faixa ao contrário e a lista curta, não
        let mut p = ItemChecklist {
            definicao: lista.clone(),
            ..ItemChecklist::simples("l", "Motor")
        };
        p.definicao.minimo = Some(1.0);
        conferir_pergunta(&mut p).unwrap();
        assert_eq!(p.definicao.minimo, None);
        p.definicao.opcoes.pop();
        assert!(conferir_pergunta(&mut p).is_err());
        let mut m = ItemChecklist {
            definicao: med.clone(),
            ..ItemChecklist::simples("m", "Tensão")
        };
        (m.definicao.minimo, m.definicao.maximo) = (Some(240.0), Some(200.0));
        assert!(conferir_pergunta(&mut m).is_err());
        assert_eq!(
            resposta_do_valor(
                &DefinicaoItem {
                    formato: Formato::Texto,
                    ..Default::default()
                },
                "  "
            ),
            None
        );
        assert_eq!(
            resposta_do_valor(&DefinicaoItem::default(), "sim"),
            None,
            "conformidade: o RT escolhe"
        );
        // o checklist antigo continua valendo
        let velho: ItemChecklist =
            serde_json::from_str(r#"{"id": "a", "texto": "Freio"}"#).unwrap();
        assert_eq!(velho, ItemChecklist::simples("a", "Freio"));
    }

    /// [F18-R02] a pergunta diz de quem costuma ser a pendência: sem nada (o checklist antigo), o dono do equipamento;
    /// "obra" vai e volta no JSON; todo modelo pronto tem perguntas do dono.
    #[test]
    fn f18_r02_responsavel_padrao() {
        let velho: ItemChecklist =
            serde_json::from_str(r#"{"id": "a", "texto": "Freio"}"#).unwrap();
        assert_eq!(velho.definicao.responsavel, Responsavel::Dono);
        let obra: ItemChecklist =
            serde_json::from_str(r#"{"id": "b", "texto": "Guarda-corpo", "responsavel": "obra"}"#)
                .unwrap();
        assert_eq!(obra.definicao.responsavel, Responsavel::Obra);
        let json = serde_json::to_value(&obra).unwrap();
        assert_eq!(json["responsavel"], "obra");
        // desde a fase 20 (F20-R01) os prontos de locação marcam as perguntas da obra (ver modelos_prontos.rs)
        for p in crate::modelos_prontos::todos() {
            assert!(
                p.dados
                    .itens
                    .iter()
                    .any(|i| i.definicao.responsavel == Responsavel::Dono),
                "{}",
                p.chave
            );
        }
    }
}
