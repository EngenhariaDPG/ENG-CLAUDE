//! Correio: manda o próximo e-mail da fila quando o ritmo deixa (limite do dia, horário, intervalo)
//! e lê as respostas a cada 5 minutos. Um envio novo na fila acorda o correio na hora.

use super::{marcar_em, Volta};
use crate::api::{App, EstadoCorreio};
use crate::config::Config;
use crate::db::{self, Db};
use crate::erro::Resultado;
use crate::{email, ia};
use chrono::{NaiveDateTime, Timelike};
use eng_plataforma::tarefa::TarefaDeFundo;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Notify;

/// O correio do Eng (envio no ritmo e leitura das respostas).
pub struct Correio {
    acordar: Arc<Notify>,
}

impl Correio {
    /// Correio acordado pelo aviso do `App` (um comando põe e-mail na fila e avisa).
    pub fn novo(acordar: Arc<Notify>) -> Self {
        Correio { acordar }
    }
}

impl TarefaDeFundo<App> for Correio {
    fn nome(&self) -> &'static str {
        "correio"
    }

    fn intervalo(&self) -> Duration {
        Duration::from_secs(20)
    }

    fn primeira_espera(&self) -> Duration {
        Duration::from_secs(10)
    }

    fn acordador(&self) -> Option<Arc<Notify>> {
        Some(self.acordar.clone())
    }

    fn volta<'a>(&'a self, app: &'a App) -> Volta<'a> {
        Box::pin(async move {
            let Some(db) = app.banco_pronto().await else {
                return Ok(());
            };
            volta(app, &db).await
        })
    }
}

/// Uma volta: manda o próximo e-mail (se o ritmo deixar) e lê as respostas a cada 5 min.
async fn volta(app: &App, db: &Db) -> Resultado<()> {
    let cfg = app.config().await;
    if !cfg.email.ativo || !cfg.email.configurado() {
        marcar(app, |e| e.situacao = "desligado".into());
        return Ok(());
    }
    let agora = db::agora();
    let pausado = app
        .estado_correio()
        .lock()
        .ok()
        .and_then(|g| g.pausado_ate)
        .is_some_and(|p| p > agora);
    if pausado {
        marcar(app, |e| e.situacao = "pausado".into());
        return Ok(());
    }
    enviar_proximo(app, db, &cfg, agora).await;
    if cfg.email.ler_respostas {
        ler_respostas(app, db, &cfg, agora).await;
    }
    Ok(())
}

fn marcar(app: &App, f: impl FnOnce(&mut EstadoCorreio)) {
    marcar_em(app.estado_correio(), f);
}

/// Manda o próximo e-mail da fila, se houver um no ritmo. Falha de login pausa o correio por 30 min
/// (senha trocada não pode virar dezenas de tentativas).
async fn enviar_proximo(app: &App, db: &Db, cfg: &Config, agora: NaiveDateTime) {
    match email::proximo(db, &cfg.email, agora).await {
        Ok(Some(e)) => {
            marcar(app, |x| x.situacao = "enviando".into());
            match email::enviar(db, &cfg.email, &e).await {
                Ok(()) => marcar(app, |x| {
                    x.ultimo_envio = Some(db::agora());
                    x.ultimo_erro = None;
                    x.situacao = "aguardando".into();
                }),
                Err(err) => {
                    tracing::warn!("e-mail {}: {err}", e.id);
                    let login = email::falha_de_login(&err);
                    let m = err.to_string();
                    marcar(app, |x| {
                        x.ultimo_erro = Some(m.clone());
                        if login {
                            x.pausado_ate = Some(agora + chrono::Duration::minutes(30));
                            x.situacao = "pausado".into();
                        }
                    });
                }
            }
        }
        Ok(None) => {
            let dentro = agora.time().hour() >= cfg.email.hora_inicio
                && agora.time().hour() < cfg.email.hora_fim;
            marcar(app, |x| {
                x.situacao = if dentro {
                    "aguardando".into()
                } else {
                    "fora_do_horario".into()
                }
            });
        }
        Err(err) => marcar(app, |x| x.ultimo_erro = Some(err.to_string())),
    }
}

/// Lê a caixa de entrada, no máximo a cada 5 min (com a IA classificando, se instalada).
async fn ler_respostas(app: &App, db: &Db, cfg: &Config, agora: NaiveDateTime) {
    let ultima = app
        .estado_correio()
        .lock()
        .ok()
        .and_then(|g| g.ultima_leitura);
    if ultima.is_some_and(|u| agora - u < chrono::Duration::minutes(5)) {
        return;
    }
    marcar(app, |x| x.ultima_leitura = Some(agora));
    let ia_ok = ia::disponivel(&cfg.ia);
    let r = email::ler_respostas(
        db,
        &cfg.email,
        ia_ok.then_some((app.ia().as_ref(), &cfg.ia)),
    )
    .await;
    match r {
        Ok(r) => marcar(app, |x| x.respostas_na_ultima_leitura = r.respostas),
        Err(err) => {
            tracing::warn!("leitura de e-mail: {err}");
            let m = err.to_string();
            marcar(app, |x| x.ultimo_erro = Some(m.clone()));
        }
    }
}
