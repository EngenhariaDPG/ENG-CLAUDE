//! A ficha do projeto e a situação: o que a tela edita, a conferência e quais mudanças de situação
//! valem. Sem banco: só regras.

use crate::cronograma::Calendario;
use chrono::NaiveDate;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// A situação do projeto.
    StatusProjeto {
        /// Ainda não começou (orçando, esperando o aceite ou a data).
        Planejado => "planejado",
        /// Em andamento.
        EmAndamento => "em_andamento",
        /// Parado (com o motivo).
        Pausado => "pausado",
        /// Entregue.
        Concluido => "concluido",
        /// Cancelado (com o motivo).
        Cancelado => "cancelado",
    }
}

impl StatusProjeto {
    /// Para quais situações dá para ir a partir desta.
    pub fn proximas(self) -> &'static [StatusProjeto] {
        use StatusProjeto::*;
        match self {
            Planejado => &[EmAndamento, Cancelado],
            EmAndamento => &[Pausado, Concluido, Cancelado],
            Pausado => &[EmAndamento, Cancelado],
            Concluido => &[EmAndamento],
            Cancelado => &[Planejado],
        }
    }

    /// Esta mudança pede o motivo (parar e cancelar).
    pub fn pede_motivo(self) -> bool {
        matches!(self, StatusProjeto::Pausado | StatusProjeto::Cancelado)
    }
}

/// A ficha do projeto.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct DadosProjeto {
    /// O cliente.
    pub parceiro_id: i64,
    /// O título ("Inspeção NR-13 da caldeira 2", "PMOC do bloco B").
    pub titulo: String,
    /// O que é, o escopo.
    pub descricao: Option<String>,
    /// Quem responde pelo projeto.
    pub responsavel: Option<String>,
    /// Onde (endereço da obra, unidade do cliente).
    pub local: Option<String>,
    /// Começo (o cronograma parte daqui; vazio = hoje).
    pub inicio: Option<NaiveDate>,
    /// Entrega combinada com o cliente.
    pub entrega_prevista: Option<NaiveDate>,
    /// Valor previsto (o orçado), para comparar com o resultado.
    #[ts(type = "string | null")]
    pub valor_previsto: Option<Decimal>,
    /// Os dias que contam no cronograma.
    pub calendario: Calendario,
    /// Observações.
    pub observacoes: Option<String>,
}

/// Texto aparado e cortado; vazio vira nada.
fn limpo(t: &Option<String>, max: usize) -> Option<String> {
    t.as_deref()
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(|x| x.chars().take(max).collect())
}

/// Confere a ficha: título, prazo depois do começo, valor não negativo.
pub fn conferir(mut d: DadosProjeto) -> Resultado<DadosProjeto> {
    d.titulo = d.titulo.trim().chars().take(200).collect();
    if d.titulo.is_empty() {
        return Err(Erro::validacao("titulo", "Dê um título ao projeto"));
    }
    d.descricao = limpo(&d.descricao, 5000);
    d.responsavel = limpo(&d.responsavel, 120);
    d.local = limpo(&d.local, 200);
    d.observacoes = limpo(&d.observacoes, 5000);
    if let (Some(i), Some(e)) = (d.inicio, d.entrega_prevista) {
        if e < i {
            return Err(Erro::validacao(
                "entrega_prevista",
                "A entrega não pode ser antes do começo",
            ));
        }
    }
    if d.valor_previsto.is_some_and(|v| v.is_sign_negative()) {
        return Err(Erro::validacao(
            "valor_previsto",
            "O valor não pode ser negativo",
        ));
    }
    Ok(d)
}

/// Confere a mudança de situação; devolve o motivo aparado (vazio quando não pede).
pub fn conferir_mudanca(
    de: StatusProjeto,
    para: StatusProjeto,
    motivo: Option<&str>,
) -> Resultado<Option<String>> {
    if !de.proximas().contains(&para) {
        return Err(Erro::Regra(format!(
            "Projeto {} não pode ir para {}",
            de.as_str().replace('_', " "),
            para.as_str().replace('_', " ")
        )));
    }
    let motivo = motivo.map(str::trim).filter(|m| !m.is_empty());
    if para.pede_motivo() && motivo.is_none() {
        return Err(Erro::validacao("motivo", "Diga o motivo"));
    }
    Ok(motivo.map(String::from))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn d() -> DadosProjeto {
        DadosProjeto {
            parceiro_id: 1,
            titulo: "  Inspeção NR-13  ".into(),
            descricao: Some(" ".into()),
            responsavel: None,
            local: None,
            inicio: NaiveDate::from_ymd_opt(2026, 11, 16),
            entrega_prevista: NaiveDate::from_ymd_opt(2026, 12, 18),
            valor_previsto: Some(Decimal::new(1800, 0)),
            calendario: Calendario::Uteis,
            observacoes: None,
        }
    }

    #[test]
    fn ficha_conferida() {
        let c = conferir(d()).unwrap();
        assert_eq!((c.titulo.as_str(), c.descricao), ("Inspeção NR-13", None));
        assert!(conferir(DadosProjeto {
            titulo: " ".into(),
            ..d()
        })
        .is_err());
        let antes = NaiveDate::from_ymd_opt(2026, 11, 1);
        assert!(conferir(DadosProjeto {
            entrega_prevista: antes,
            ..d()
        })
        .is_err());
        assert!(conferir(DadosProjeto {
            valor_previsto: Some(Decimal::NEGATIVE_ONE),
            ..d()
        })
        .is_err());
    }

    #[test]
    fn mudancas_de_situacao() {
        use StatusProjeto::*;
        assert!(conferir_mudanca(Planejado, EmAndamento, None).is_ok());
        assert!(
            conferir_mudanca(Planejado, Concluido, None).is_err(),
            "não conclui sem começar"
        );
        assert!(
            conferir_mudanca(EmAndamento, Pausado, Some(" ")).is_err(),
            "parar pede motivo"
        );
        assert_eq!(
            conferir_mudanca(EmAndamento, Pausado, Some(" cliente sem acesso "))
                .unwrap()
                .as_deref(),
            Some("cliente sem acesso")
        );
        assert!(
            conferir_mudanca(Concluido, EmAndamento, None).is_ok(),
            "reabrir"
        );
    }
}
