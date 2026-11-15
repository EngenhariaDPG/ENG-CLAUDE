//! Varredura da agenda: gera as tarefas automáticas de todos os módulos e fecha as que já se
//! resolveram (etapa 4 da ADR 0022).
//!
//! A varredura olha propostas, oportunidades, campanhas e leads: por isso mora aqui, na camada de
//! cima, e não na `agenda` (que só guarda e planeja as tarefas). Cada regra é uma função num arquivo
//! da área (`comercial`, `carteira`, `prospeccao`, `rotina`) que recebe o [`Gerador`] e a transação. A varredura é idempotente (`chave_unica`):
//! pode rodar várias vezes por dia.
//!
//! Para uma regra nova: a função no arquivo da área, a chamada em [`varrer`] e, se a tarefa se
//! resolve sozinha, a condição em [`fechar_resolvidas`].

#![allow(clippy::type_complexity)]

mod carteira;
mod comercial;
mod prospeccao;
pub mod repositorio;
mod rotina;

use crate::agenda::{self, NovaTarefa};
use crate::calendario::Calendario;
use crate::config::ConfigAgenda;
use crate::db::{Db, Tx};
use crate::erro::Resultado;
use chrono::{Datelike, NaiveDate};
use repositorio::{LeiturasDaVarredura, REGRAS_RESOLVIDAS};
use serde::Serialize;
use std::collections::BTreeMap;
use ts_rs::TS;

/// O que uma varredura fez.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct ResultadoVarredura {
    /// tarefas criadas, por tipo
    pub criadas: BTreeMap<String, u32>,
    /// tarefas automáticas fechadas porque a causa se resolveu
    pub fechadas: u64,
    /// propostas que passaram da validade
    pub propostas_expiradas: u64,
}

impl ResultadoVarredura {
    /// Quantas tarefas foram criadas ao todo.
    pub fn total_criadas(&self) -> u32 {
        self.criadas.values().sum()
    }
}

/// Quem cria as tarefas de uma varredura: conhece o calendário, o limite diário e a configuração,
/// e conta o que criou.
pub(crate) struct Gerador<'a> {
    cal: &'a Calendario,
    cfg: &'a ConfigAgenda,
    /// a data de hoje (a mesma em todas as regras da varredura)
    hoje: NaiveDate,
    r: ResultadoVarredura,
}

impl Gerador<'_> {
    /// Cria a tarefa, se ainda não existe uma com a mesma `chave_unica`, no primeiro dia útil com
    /// vaga (limite diário da agenda).
    async fn criar(&mut self, tx: &mut Tx<'_>, t: NovaTarefa) -> Resultado<()> {
        if let Some(c) = &t.chave_unica {
            if agenda::existe_chave(tx, c).await? {
                return Ok(());
            }
        }
        let data =
            agenda::planejar(tx, self.cal, t.data, t.prioridade, self.cfg.limite_diario).await?;
        if agenda::inserir(tx, &t, data).await?.is_some() {
            *self.r.criadas.entry(t.tipo.clone()).or_default() += 1;
        }
        Ok(())
    }
}

/// A semana ISO da data ("2026-W44"), para tarefas que se repetem uma vez por semana.
fn semana(d: NaiveDate) -> String {
    let w = d.iso_week();
    format!("{}-W{:02}", w.year(), w.week())
}

/// Gera as tarefas automáticas e fecha as que já se resolveram. Idempotente:
/// pode rodar várias vezes por dia (abre o app, a cada hora, ao abrir a agenda).
pub async fn varrer(db: &Db, cfg: &ConfigAgenda) -> Resultado<ResultadoVarredura> {
    let cal = Calendario::carregar(db).await?;
    let h = agenda::hoje();
    let mut g = Gerador {
        cal: &cal,
        cfg,
        hoje: h,
        r: ResultadoVarredura::default(),
    };
    g.r.propostas_expiradas = crate::proposta::expirar_vencidas(db).await?;
    g.r.fechadas = fechar_resolvidas(db).await?;
    let mut tx = db.begin().await?;
    comercial::followup_propostas(&mut g, &mut tx).await?;
    comercial::propostas_vencidas(&mut g, &mut tx).await?;
    prospeccao::primeiro_contato(&mut g, &mut tx).await?;
    prospeccao::followup_leads(&mut g, &mut tx).await?;
    comercial::proxima_atividade(&mut g, &mut tx).await?;
    comercial::cliente_procurou(&mut g, &mut tx).await?;
    comercial::inicio_das_vendas(&mut g, &mut tx).await?;
    carteira::renovacoes(&mut g, &mut tx).await?;
    carteira::pos_entrega(&mut g, &mut tx).await?;
    carteira::relacionados(&mut g, &mut tx).await?;
    carteira::agradecer_parceiros(&mut g, &mut tx).await?;
    prospeccao::decidir_pilotos(&mut g, &mut tx).await?;
    rotina::semanal(&mut g, &mut tx).await?;
    tx.commit().await?;
    Ok(g.r)
}

/// Texto cortado em `max` letras (entre palavras, com "…"), para títulos de tarefa.
pub(super) fn curto(s: &str, max: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= max {
        return s.to_string();
    }
    let corte: String = s.chars().take(max).collect();
    let corte = corte.rsplit_once(' ').map(|(c, _)| c).unwrap_or(&corte);
    format!("{}…", corte.trim_end_matches([',', '-', ':', ' ']))
}

/// Fecha tarefas automáticas cuja causa já foi resolvida (proposta respondida, lead que
/// respondeu…). Devolve quantas fechou.
pub async fn fechar_resolvidas(db: &Db) -> Resultado<u64> {
    let mut n = 0;
    for (tipo, cond) in REGRAS_RESOLVIDAS {
        let ids = LeiturasDaVarredura::tarefas_resolvidas(db, tipo, cond).await?;
        n += agenda::concluir_varias(db, &ids, "Resolvido (o Eng percebeu sozinho)").await?;
    }
    let ids = LeiturasDaVarredura::questionarios_respondidos(db).await?;
    n += agenda::concluir_varias(db, &ids, "Questionário respondido").await?;
    Ok(n)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn titulo_curto() {
        assert_eq!(curto("Laudo NR-13", 30), "Laudo NR-13");
        assert_eq!(
            curto("Laudo de inspeção de vasos de pressão NR-13", 30),
            "Laudo de inspeção de vasos de…"
        );
    }

    #[test]
    fn semana_iso() {
        assert_eq!(
            semana(NaiveDate::from_ymd_opt(2026, 10, 13).unwrap()),
            "2026-W42"
        );
    }
}
