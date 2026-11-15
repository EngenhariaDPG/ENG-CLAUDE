//! O Raio-X de oportunidades (2.12) em segundo plano.

use super::Volta;
use crate::api::App;
use eng_plataforma::tarefa::TarefaDeFundo;
use std::time::Duration;

/// Notícias e dados do Raio-X de oportunidades. Confere a cada 10 min; coleta quando a última
/// coleta tem mais de 6 h. Fica numa tarefa à parte porque a coleta leva minutos.
pub struct AtualizarRadar;

impl TarefaDeFundo<App> for AtualizarRadar {
    fn nome(&self) -> &'static str {
        "radar"
    }

    fn intervalo(&self) -> Duration {
        Duration::from_secs(600)
    }

    fn primeira_espera(&self) -> Duration {
        Duration::from_secs(90)
    }

    fn volta<'a>(&'a self, app: &'a App) -> Volta<'a> {
        Box::pin(async move {
            let Some(db) = app.banco_pronto().await else {
                return Ok(());
            };
            if !crate::radar::vencido(&db, 6).await? {
                return Ok(());
            }
            let cfg = app.config().await;
            let r = crate::radar::atualizar(&db, &cfg, Some(&app.ia()), true).await?;
            tracing::info!(
                "radar: {} notícias novas, {} sugestões novas",
                r.noticias_novas,
                r.sugestoes_novas
            );
            Ok(())
        })
    }
}
