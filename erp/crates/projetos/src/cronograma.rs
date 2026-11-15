//! O cronograma do projeto (ERP 1.2, ADR 0047): as etapas com duração, dependências (termina→inicia,
//! inicia→inicia, termina→termina, com folga), marcos (duração 0), grupos (etapas de nível maior logo
//! abaixo de uma etapa viram o grupo dela), % feito e datas reais, e a linha de base. Sem banco: só a
//! conta, como no MS Project.
//!
//! **A conta.** As datas viram números de dia no calendário do projeto ([`Calendario`]: dias úteis, de
//! segunda a sexta, ou corridos). A ida (ordem das dependências) acha o começo mais cedo de cada etapa;
//! a volta acha o fim mais tarde sem atrasar o projeto. A diferença é a folga; folga zero é o caminho
//! crítico. O fim é "exclusivo" por dentro (o dia seguinte ao último dia de trabalho), o que deixa o
//! marco (duração 0) terminar no mesmo dia em que começa.

use chrono::{Datelike, NaiveDate};
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use ts_rs::TS;

/// No máximo tantas etapas num cronograma.
pub const MAX_ETAPAS: usize = 500;
/// Maior duração de uma etapa (dias).
pub const MAX_DURACAO: i32 = 3650;

enum_texto! {
    /// Os dias que contam nas durações.
    #[derive(Default)]
    Calendario {
        /// Segunda a sexta (o sábado e o domingo não contam).
        #[default]
        Uteis => "uteis",
        /// Todos os dias.
        Corridos => "corridos",
    }
}

enum_texto! {
    /// Como uma etapa depende da outra.
    #[derive(Default)]
    TipoDependencia {
        /// Termina → inicia: só começa depois que a outra termina (o comum).
        #[default]
        Ti => "ti",
        /// Inicia → inicia: começa junto com a outra (ou depois da folga).
        Ii => "ii",
        /// Termina → termina: termina junto com a outra (ou depois da folga).
        Tt => "tt",
    }
}

/// Uma dependência: de qual etapa e como, com folga em dias (negativa = adianta).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Dependencia {
    /// O id da etapa de que depende.
    pub etapa: u32,
    /// Como depende.
    pub tipo: TipoDependencia,
    /// Dias de folga (espera) depois da regra; negativa adianta.
    pub folga: i32,
}

/// Uma etapa como a tela edita e o banco guarda.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Etapa {
    /// Id que não muda (as dependências apontam para ele).
    pub id: u32,
    /// O que é ("Vistoria", "Ensaio de pressão", "Emitir ART").
    pub nome: String,
    /// Recuo na lista (0 = de primeiro nível); a etapa seguida de outras mais recuadas é um grupo.
    pub nivel: u8,
    /// Duração em dias do calendário (0 = marco).
    pub duracao: i32,
    /// Não começar antes deste dia.
    pub inicio_fixo: Option<NaiveDate>,
    /// De quais etapas depende.
    pub depende_de: Vec<Dependencia>,
    /// Quanto já foi feito (0 a 100).
    pub percentual: u8,
    /// Quando começou de verdade.
    pub iniciada_em: Option<NaiveDate>,
    /// Quando terminou de verdade.
    pub concluida_em: Option<NaiveDate>,
    /// Quem faz.
    pub responsavel: Option<String>,
    /// Começo na linha de base (o planejado guardado).
    pub base_inicio: Option<NaiveDate>,
    /// Fim na linha de base.
    pub base_fim: Option<NaiveDate>,
    /// Observação.
    pub observacao: Option<String>,
}

/// Uma etapa com as datas calculadas.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct EtapaCalculada {
    /// O id da etapa.
    pub id: u32,
    /// Começo.
    pub inicio: NaiveDate,
    /// Último dia.
    pub fim: NaiveDate,
    /// Dias que pode atrasar sem atrasar o projeto.
    pub folga: i32,
    /// No caminho crítico (folga zero, não concluída).
    pub critica: bool,
    /// É um grupo (as datas vêm das etapas de dentro).
    pub grupo: bool,
    /// Passou do fim e não terminou.
    pub atrasada: bool,
    /// Dias de diferença do fim para a linha de base (positivo = atrasou).
    pub desvio: Option<i32>,
    /// % feito (no grupo, a média pela duração das de dentro).
    pub percentual: u8,
}

/// O cronograma calculado.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct Calculo {
    /// As etapas, na ordem da lista.
    pub etapas: Vec<EtapaCalculada>,
    /// Começo do projeto (a primeira etapa).
    pub inicio: Option<NaiveDate>,
    /// Fim do projeto (a última etapa).
    pub fim: Option<NaiveDate>,
    /// % feito do projeto (pela duração).
    pub percentual: u8,
    /// Etapas atrasadas.
    pub atrasadas: usize,
    /// Dias do fim do projeto além da linha de base.
    pub desvio: Option<i32>,
}

/// Uma segunda-feira qualquer, para contar os dias úteis.
fn segunda_base() -> NaiveDate {
    NaiveDate::from_ymd_opt(2000, 1, 3).expect("data fixa")
}

impl Calendario {
    /// O número do dia no calendário (sábado e domingo caem na segunda seguinte, nos dias úteis).
    pub fn indice(self, d: NaiveDate) -> i64 {
        let n = (d - segunda_base()).num_days();
        match self {
            Calendario::Corridos => n,
            Calendario::Uteis => n.div_euclid(7) * 5 + n.rem_euclid(7).min(5),
        }
    }

    /// O dia de um número do calendário.
    pub fn data(self, i: i64) -> NaiveDate {
        let dias = match self {
            Calendario::Corridos => i,
            Calendario::Uteis => i.div_euclid(5) * 7 + i.rem_euclid(5),
        };
        segunda_base() + chrono::Duration::days(dias)
    }
}

/// Texto aparado; vazio vira nada.
fn limpo(t: &Option<String>) -> Option<String> {
    t.as_deref()
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
}

/// Quais etapas são grupo (a seguinte é mais recuada).
pub fn grupos(etapas: &[Etapa]) -> Vec<bool> {
    (0..etapas.len())
        .map(|i| etapas.get(i + 1).is_some_and(|p| p.nivel > etapas[i].nivel))
        .collect()
}

/// Confere a lista e devolve arrumada (nomes aparados, % e datas reais coerentes).
pub fn conferir(mut etapas: Vec<Etapa>) -> Resultado<Vec<Etapa>> {
    if etapas.len() > MAX_ETAPAS {
        return Err(Erro::validacao(
            "cronograma",
            format!("No máximo {MAX_ETAPAS} etapas"),
        ));
    }
    let mut ids = HashMap::new();
    for (n, e) in etapas.iter_mut().enumerate() {
        e.nome = e.nome.trim().chars().take(200).collect();
        if e.nome.is_empty() {
            return Err(Erro::validacao(
                "cronograma",
                format!("Dê um nome à etapa {}", n + 1),
            ));
        }
        if ids.insert(e.id, n).is_some() {
            return Err(Erro::validacao(
                "cronograma",
                format!("Etapa {} repetida", n + 1),
            ));
        }
        if !(0..=MAX_DURACAO).contains(&e.duracao) {
            return Err(Erro::validacao(
                "cronograma",
                format!("{}: duração de 0 a {MAX_DURACAO} dias", e.nome),
            ));
        }
        e.responsavel = limpo(&e.responsavel);
        e.observacao = limpo(&e.observacao);
        conferir_real(e)?;
    }
    conferir_niveis(&etapas)?;
    conferir_dependencias(&etapas, &ids)?;
    Ok(etapas)
}

/// As datas reais e o %: concluída é 100%; 100% sem data fica sem data (a tela pede).
fn conferir_real(e: &mut Etapa) -> Resultado<()> {
    if e.percentual > 100 {
        return Err(Erro::validacao(
            "cronograma",
            format!("{}: % feito vai até 100", e.nome),
        ));
    }
    if let (Some(i), Some(c)) = (e.iniciada_em, e.concluida_em) {
        if c < i {
            return Err(Erro::validacao(
                "cronograma",
                format!("{}: terminou antes de começar", e.nome),
            ));
        }
    }
    if e.concluida_em.is_some() {
        e.percentual = 100;
    }
    Ok(())
}

/// O recuo: a primeira é do primeiro nível e cada uma recua no máximo um a mais que a de cima.
fn conferir_niveis(etapas: &[Etapa]) -> Resultado<()> {
    let mut antes = 0u8;
    for (n, e) in etapas.iter().enumerate() {
        if e.nivel > 5 || (n == 0 && e.nivel != 0) || (n > 0 && e.nivel > antes + 1) {
            return Err(Erro::validacao(
                "cronograma",
                format!("{}: recuo fora de ordem", e.nome),
            ));
        }
        antes = e.nivel;
    }
    Ok(())
}

/// As dependências: de etapas que existem, não de si mesma nem de grupo, e o grupo não depende.
fn conferir_dependencias(etapas: &[Etapa], ids: &HashMap<u32, usize>) -> Resultado<()> {
    let g = grupos(etapas);
    for (n, e) in etapas.iter().enumerate() {
        if g[n] && !e.depende_de.is_empty() {
            return Err(Erro::validacao(
                "cronograma",
                format!("{}: é um grupo; ligue as etapas de dentro", e.nome),
            ));
        }
        for d in &e.depende_de {
            let Some(&p) = ids.get(&d.etapa) else {
                return Err(Erro::validacao(
                    "cronograma",
                    format!("{}: depende de uma etapa que não existe", e.nome),
                ));
            };
            if p == n || g[p] {
                return Err(Erro::validacao(
                    "cronograma",
                    format!("{}: não pode depender de si mesma nem de um grupo", e.nome),
                ));
            }
        }
    }
    ordem(etapas, &g).map(|_| ())
}

/// A ordem das dependências (cada etapa depois das que ela espera); erro se há volta.
fn ordem(etapas: &[Etapa], g: &[bool]) -> Resultado<Vec<usize>> {
    let pos: HashMap<u32, usize> = etapas.iter().enumerate().map(|(i, e)| (e.id, i)).collect();
    let mut faltam: Vec<usize> = etapas.iter().map(|e| e.depende_de.len()).collect();
    let mut depois: Vec<Vec<usize>> = vec![Vec::new(); etapas.len()];
    for (i, e) in etapas.iter().enumerate() {
        for d in &e.depende_de {
            depois[pos[&d.etapa]].push(i);
        }
    }
    let mut fila: Vec<usize> = (0..etapas.len())
        .filter(|&i| faltam[i] == 0 && !g[i])
        .collect();
    fila.reverse();
    let mut l = Vec::new();
    while let Some(i) = fila.pop() {
        l.push(i);
        for &s in &depois[i] {
            faltam[s] -= 1;
            if faltam[s] == 0 {
                fila.push(s);
            }
        }
    }
    let total = g.iter().filter(|x| !**x).count();
    if l.len() < total {
        let presa = (0..etapas.len())
            .find(|&i| !g[i] && faltam[i] > 0)
            .unwrap_or(0);
        return Err(Erro::validacao(
            "cronograma",
            format!(
                "Dependência em círculo passando por \"{}\"",
                etapas[presa].nome
            ),
        ));
    }
    Ok(l)
}

/// Começo e fim (exclusivo) de cada etapa, em números de dia.
type Datas = Vec<(i64, i64)>;

/// O marco que vem logo depois do fim de outra etapa fica no último dia dela (como no MS Project), e
/// não no dia seguinte: `pelo_fim` diz que o começo veio de um "termina → inicia" ou "termina → termina".
fn dia_do_marco(cal: Calendario, s: i64, pelo_fim: bool) -> NaiveDate {
    cal.data(if pelo_fim { s - 1 } else { s })
}

/// A ida: o começo mais cedo de cada etapa (ou o real, se já começou).
fn ida(
    etapas: &[Etapa],
    ordem: &[usize],
    cal: Calendario,
    inicio: NaiveDate,
) -> (Datas, Vec<bool>) {
    let pos: HashMap<u32, usize> = etapas.iter().enumerate().map(|(i, e)| (e.id, i)).collect();
    let mut d: Datas = vec![(0, 0); etapas.len()];
    let mut pelo_fim = vec![false; etapas.len()];
    for &i in ordem {
        let e = &etapas[i];
        let mut es = cal.indice(e.inicio_fixo.unwrap_or(inicio).max(inicio));
        for dep in &e.depende_de {
            let (ps, pf) = d[pos[&dep.etapa]];
            let f = dep.folga as i64;
            let limite = match dep.tipo {
                TipoDependencia::Ti => pf + f,
                TipoDependencia::Ii => ps + f,
                TipoDependencia::Tt => pf + f - e.duracao as i64,
            };
            // a dependência que manda no começo diz se o marco fica no último dia da outra
            if limite >= es {
                pelo_fim[i] = dep.tipo != TipoDependencia::Ii && pf > ps;
            }
            es = es.max(limite);
        }
        let dur = e.duracao as i64;
        d[i] = match (e.iniciada_em, e.concluida_em) {
            (Some(a), Some(b)) => (cal.indice(a), cal.indice(b) + 1),
            (None, Some(b)) => (
                (cal.indice(b) + 1 - dur).min(cal.indice(b)),
                cal.indice(b) + 1,
            ),
            (Some(a), None) => (cal.indice(a), cal.indice(a) + dur),
            (None, None) => (es, es + dur),
        };
    }
    (d, pelo_fim)
}

/// A volta: o fim mais tarde (exclusivo) de cada etapa sem atrasar o fim do projeto.
fn volta(etapas: &[Etapa], ordem: &[usize], fim: i64) -> Vec<i64> {
    let pos: HashMap<u32, usize> = etapas.iter().enumerate().map(|(i, e)| (e.id, i)).collect();
    let mut lf = vec![fim; etapas.len()];
    for &i in ordem.iter().rev() {
        let ls = lf[i] - etapas[i].duracao as i64;
        for dep in &etapas[i].depende_de {
            let p = pos[&dep.etapa];
            let f = dep.folga as i64;
            let limite = match dep.tipo {
                TipoDependencia::Ti => ls - f,
                TipoDependencia::Ii => ls - f + etapas[p].duracao as i64,
                TipoDependencia::Tt => lf[i] - f,
            };
            lf[p] = lf[p].min(limite);
        }
    }
    lf
}

/// O último dia de trabalho a partir do começo e do fim exclusivo (o marco termina no dia em que começa).
fn ultimo_dia(cal: Calendario, (s, f): (i64, i64)) -> NaiveDate {
    cal.data(if f > s { f - 1 } else { s })
}

/// Calcula o cronograma (a lista já conferida) a partir do começo do projeto.
pub fn calcular(
    etapas: &[Etapa],
    cal: Calendario,
    inicio: NaiveDate,
    hoje: NaiveDate,
) -> Resultado<Calculo> {
    let g = grupos(etapas);
    let ord = ordem(etapas, &g)?;
    let (d, pelo_fim) = ida(etapas, &ord, cal, inicio);
    let fim_projeto = ord.iter().map(|&i| d[i].1.max(d[i].0)).max().unwrap_or(0);
    let lf = volta(etapas, &ord, fim_projeto);
    let mut l: Vec<EtapaCalculada> = etapas
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let folga = (lf[i] - d[i].1.max(d[i].0)) as i32;
            let marco = e.duracao == 0 && e.concluida_em.is_none();
            let fim = if marco {
                dia_do_marco(cal, d[i].0, pelo_fim[i])
            } else {
                ultimo_dia(cal, d[i])
            };
            EtapaCalculada {
                id: e.id,
                inicio: if marco { fim } else { cal.data(d[i].0) },
                fim,
                folga,
                critica: folga <= 0 && e.concluida_em.is_none(),
                grupo: false,
                atrasada: e.concluida_em.is_none() && fim < hoje,
                desvio: e.base_fim.map(|b| (cal.indice(fim) - cal.indice(b)) as i32),
                percentual: e.percentual,
            }
        })
        .collect();
    fechar_grupos(etapas, &g, &mut l, cal);
    Ok(resumir(etapas, &g, l, cal))
}

/// Os grupos: do começo mais cedo ao fim mais tarde das de dentro; % pela duração.
fn fechar_grupos(etapas: &[Etapa], g: &[bool], l: &mut [EtapaCalculada], cal: Calendario) {
    for i in (0..etapas.len()).rev() {
        if !g[i] {
            continue;
        }
        let dentro: Vec<usize> = (i + 1..etapas.len())
            .take_while(|&j| etapas[j].nivel > etapas[i].nivel)
            .filter(|&j| etapas[j].nivel == etapas[i].nivel + 1)
            .collect();
        let peso = |j: usize| etapas[j].duracao.max(1) as u32;
        let total: u32 = dentro.iter().map(|&j| peso(j)).sum();
        let feito: u32 = dentro
            .iter()
            .map(|&j| peso(j) * l[j].percentual as u32)
            .sum();
        let inicio = dentro
            .iter()
            .map(|&j| l[j].inicio)
            .min()
            .unwrap_or(l[i].inicio);
        let fim = dentro.iter().map(|&j| l[j].fim).max().unwrap_or(l[i].fim);
        l[i] = EtapaCalculada {
            id: etapas[i].id,
            inicio,
            fim,
            folga: dentro.iter().map(|&j| l[j].folga).min().unwrap_or(0),
            critica: dentro.iter().any(|&j| l[j].critica),
            grupo: true,
            atrasada: dentro.iter().any(|&j| l[j].atrasada),
            desvio: etapas[i]
                .base_fim
                .map(|b| (cal.indice(fim) - cal.indice(b)) as i32),
            percentual: (feito / total.max(1)) as u8,
        };
    }
}

/// O resumo do projeto a partir das etapas de primeiro nível.
fn resumir(etapas: &[Etapa], g: &[bool], l: Vec<EtapaCalculada>, cal: Calendario) -> Calculo {
    let topo: Vec<usize> = (0..etapas.len())
        .filter(|&i| etapas[i].nivel == 0)
        .collect();
    let peso = |i: usize| etapas[i].duracao.max(1) as u32;
    let peso_topo = |i: usize| {
        if g[i] {
            (cal.indice(l[i].fim) - cal.indice(l[i].inicio) + 1).max(1) as u32
        } else {
            peso(i)
        }
    };
    let total: u32 = topo.iter().map(|&i| peso_topo(i)).sum();
    let feito: u32 = topo
        .iter()
        .map(|&i| peso_topo(i) * l[i].percentual as u32)
        .sum();
    let fim = l.iter().map(|e| e.fim).max();
    let base = etapas.iter().filter_map(|e| e.base_fim).max();
    Calculo {
        inicio: l.iter().map(|e| e.inicio).min(),
        fim,
        percentual: (feito / total.max(1)) as u8,
        atrasadas: l.iter().zip(g).filter(|(e, g)| e.atrasada && !**g).count(),
        desvio: base
            .zip(fim)
            .map(|(b, f)| (cal.indice(f) - cal.indice(b)) as i32),
        etapas: l,
    }
}

/// Guarda as datas calculadas como linha de base (o planejado para comparar depois).
pub fn com_linha_base(mut etapas: Vec<Etapa>, c: &Calculo) -> Vec<Etapa> {
    for (e, x) in etapas.iter_mut().zip(&c.etapas) {
        e.base_inicio = Some(x.inicio);
        e.base_fim = Some(x.fim);
    }
    etapas
}

/// O dia da semana conta? (para a tela pintar o fim de semana).
pub fn dia_util(d: NaiveDate) -> bool {
    d.weekday().number_from_monday() <= 5
}

#[cfg(test)]
#[path = "cronograma_testes.rs"]
mod testes;
