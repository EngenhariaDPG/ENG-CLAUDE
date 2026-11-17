//! Tarefas de rotina do escritório (revisão comercial e questionário da semana).

use super::{semana, Gerador};
use crate::agenda::NovaTarefa;
use crate::db::Tx;
use crate::erro::Resultado;
use chrono::{Datelike, Duration};

/// Rotina da semana: revisão comercial (segunda-feira) e, se ligado, o questionário de uso (sexta).
pub(super) async fn semanal(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    let h = g.hoje;
    let cfg = g.cfg;
    let segunda = h - Duration::days(h.weekday().num_days_from_monday() as i64);
    g.criar(
        tx,
        NovaTarefa {
            tipo: "revisao_comercial".into(),
            titulo: "Revisão comercial (15 min)".into(),
            descricao: Some(
                "Abra Resultados → Revisão da semana: meta do mês, previsão, ritmo e próximas hipóteses.".into(),
            ),
            data: segunda,
            origem_tipo: "sistema".into(),
            chave_unica: Some(format!("revisao:{}", semana(h))),
            ..Default::default()
        },
    )
    .await?;

    // questionário de uso (sexta-feira)
    if cfg.questionario_semanal {
        let sexta = segunda + Duration::days(4);
        g.criar(
            tx,
            NovaTarefa {
                tipo: "questionario_uso".into(),
                titulo: "Questionário da semana (1 min)".into(),
                descricao: Some(
                    "Horas gastas fora da engenharia: ajuda a medir se o Eng está tirando trabalho das suas costas.".into(),
                ),
                data: sexta,
                prioridade: 3,
                origem_tipo: "sistema".into(),
                chave_unica: Some(format!("questionario:{}", semana(h))),
                ..Default::default()
            },
        )
        .await?;
    }
    Ok(())
}
