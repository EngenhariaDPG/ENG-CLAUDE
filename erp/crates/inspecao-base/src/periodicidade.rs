//! A periodicidade das inspeções (F8-R02) e a situação de cada prazo (F8-R03). Sem banco: só as contas.
//!
//! A regra: a próxima inspeção é a última feita nesta obra mais o período; sem nenhuma feita ainda, é a
//! liberação inicial mais o período. Quando o equipamento sai da obra, não há próxima (o cálculo para).
//! Mês soma pelo calendário: 31/01 mais 1 mês dá 28/02 (ou 29/02), o último dia que existe.

use chrono::{Days, Months, NaiveDate};
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// A unidade da periodicidade.
    Unidade {
        /// A cada N dias.
        Dias => "dias",
        /// A cada N semanas.
        Semanas => "semanas",
        /// A cada N meses.
        Meses => "meses",
    }
}

/// "A cada N dias, semanas ou meses".
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
pub struct Periodicidade {
    /// O N (de 1 a 999).
    pub numero: i32,
    /// Dias, semanas ou meses.
    pub unidade: Unidade,
}

impl Default for Periodicidade {
    /// O padrão da fase: a cada 1 mês.
    fn default() -> Self {
        Periodicidade {
            numero: 1,
            unidade: Unidade::Meses,
        }
    }
}

impl Periodicidade {
    /// Confere o número (de 1 a 999).
    pub fn conferir(self) -> Resultado<Self> {
        if !(1..=999).contains(&self.numero) {
            return Err(Erro::validacao(
                "periodicidade",
                "A periodicidade vai de 1 a 999",
            ));
        }
        Ok(self)
    }

    /// A data mais um período.
    pub fn somar(self, data: NaiveDate) -> Option<NaiveDate> {
        let n = u32::try_from(self.numero).ok()?;
        match self.unidade {
            Unidade::Dias => data.checked_add_days(Days::new(n.into())),
            Unidade::Semanas => data.checked_add_days(Days::new(u64::from(n) * 7)),
            Unidade::Meses => data.checked_add_months(Months::new(n)),
        }
    }

    /// Como a tela escreve: "a cada 1 mês", "a cada 2 semanas".
    pub fn texto(self) -> String {
        let um = self.numero == 1;
        let unidade = match (self.unidade, um) {
            (Unidade::Dias, true) => "dia",
            (Unidade::Dias, false) => "dias",
            (Unidade::Semanas, true) => "semana",
            (Unidade::Semanas, false) => "semanas",
            (Unidade::Meses, true) => "mês",
            (Unidade::Meses, false) => "meses",
        };
        format!("a cada {} {unidade}", self.numero)
    }
}

/// A próxima inspeção de um equipamento numa obra: a última feita (ou a liberação inicial) mais o
/// período. `None` quando o equipamento já saiu da obra.
pub fn proxima(
    periodicidade: Periodicidade,
    liberacao_inicial: NaiveDate,
    ultima_feita: Option<NaiveDate>,
    saida: Option<NaiveDate>,
) -> Option<NaiveDate> {
    if saida.is_some() {
        return None;
    }
    // uma inspeção anotada antes da liberação (por engano) não puxa o prazo para trás
    let base = ultima_feita
        .filter(|u| *u >= liberacao_inicial)
        .unwrap_or(liberacao_inicial);
    periodicidade.somar(base)
}

/// Os prazos de `primeira` em diante, de período em período, que caem entre `de` e `ate` (o calendário
/// mostra os ciclos seguintes também: uma inspeção a cada 7 dias aparece quatro ou cinco vezes no mês).
pub fn datas_no_periodo(
    primeira: NaiveDate,
    p: Periodicidade,
    de: NaiveDate,
    ate: NaiveDate,
) -> Vec<NaiveDate> {
    let mut datas = Vec::new();
    let mut d = Some(primeira);
    // o limite de voltas protege contra um período absurdo
    for _ in 0..1000 {
        let Some(atual) = d.filter(|x| *x <= ate) else {
            break;
        };
        if atual >= de {
            datas.push(atual);
        }
        d = p.somar(atual);
    }
    datas
}

enum_texto! {
    /// A situação de uma inspeção no calendário (as cores de situação, F8-R03).
    Situacao {
        /// O prazo passou (vermelho).
        Atrasada => "atrasada",
        /// Vence dentro do aviso, 7 dias por padrão (amarelo).
        Proxima => "proxima",
        /// Vence depois do aviso (azul).
        Depois => "depois",
        /// Já feita (verde).
        Feita => "feita",
    }
}

/// A situação de um prazo em aberto, vista de `hoje`, com o aviso em dias.
pub fn situacao(prazo: NaiveDate, hoje: NaiveDate, aviso_dias: i32) -> Situacao {
    if prazo < hoje {
        return Situacao::Atrasada;
    }
    let limite = hoje
        .checked_add_days(Days::new(u64::try_from(aviso_dias.max(0)).unwrap_or(0)))
        .unwrap_or(hoje);
    if prazo <= limite {
        Situacao::Proxima
    } else {
        Situacao::Depois
    }
}

#[cfg(test)]
#[path = "periodicidade_testes.rs"]
mod testes;
