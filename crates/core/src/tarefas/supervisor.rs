//! O que o supervisor faz sozinho enquanto o Eng Servidor está no ar: revisar a agenda, apagar os
//! dados velhos do Google Maps, fazer o backup do dia, manter a fila de campanhas ligada e procurar
//! atualização. O que cada um fez por último aparece em Configurações → Sistema
//! ([`EstadoSupervisor`]).

use super::{marcar_em, Volta};
use crate::api::{App, EstadoSupervisor};
use crate::db;
use crate::VERSAO;
use eng_plataforma::tarefa::TarefaDeFundo;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// De quanto em quanto tempo as revisões do supervisor rodam.
const MEIA_HORA: Duration = Duration::from_secs(30 * 60);
/// Folga depois de ligar, para o banco e as telas subirem primeiro.
const FOLGA_INICIAL: Duration = Duration::from_secs(15);

fn marcar(app: &App, f: impl FnOnce(&mut EstadoSupervisor)) {
    marcar_em(app.estado_supervisor(), f);
}

/// Revisa a agenda (gera as tarefas que venceram) e apaga os dados do Maps com mais de 30 dias.
pub struct RevisarAgenda;

impl TarefaDeFundo<App> for RevisarAgenda {
    fn nome(&self) -> &'static str {
        "agenda"
    }

    fn intervalo(&self) -> Duration {
        MEIA_HORA
    }

    fn primeira_espera(&self) -> Duration {
        FOLGA_INICIAL
    }

    fn volta<'a>(&'a self, app: &'a App) -> Volta<'a> {
        Box::pin(async move {
            let Some(db) = app.banco_pronto().await else {
                return Ok(());
            };
            let cfg = app.config().await;
            let agora = db::agora();
            marcar(app, |e| e.ultima_volta = Some(agora));
            let r = crate::varredura::varrer(&db, &cfg.agenda).await;
            match &r {
                Ok(r) => {
                    let n = r.total_criadas();
                    if n > 0 {
                        tracing::info!("agenda: {n} tarefa(s) nova(s)");
                    }
                    marcar(app, |e| {
                        e.ultima_varredura = Some(agora);
                        e.ultima_varredura_criadas = n;
                        e.ultima_varredura_erro = None;
                    });
                }
                Err(err) => {
                    let m = err.to_string();
                    marcar(app, |e| e.ultima_varredura_erro = Some(m));
                }
            }
            // dados do Google Maps não ficam mais de 30 dias (condição de uso da API)
            crate::validacao::limpar_maps_antigos(&db).await?;
            r.map(|_| ())
        })
    }
}

/// Faz o backup automático do dia, se ainda não houver um.
pub struct BackupDoDia;

impl TarefaDeFundo<App> for BackupDoDia {
    fn nome(&self) -> &'static str {
        "backup do dia"
    }

    fn intervalo(&self) -> Duration {
        MEIA_HORA
    }

    fn primeira_espera(&self) -> Duration {
        FOLGA_INICIAL
    }

    fn volta<'a>(&'a self, app: &'a App) -> Volta<'a> {
        Box::pin(async move {
            if app.banco_pronto().await.is_none() {
                return Ok(());
            }
            let cfg = app.config().await;
            if !cfg.backup.automatico || crate::manutencao::tem_backup_hoje(&cfg) {
                return Ok(());
            }
            match crate::manutencao::fazer_backup(&cfg, true).await {
                Ok(p) => {
                    tracing::info!("backup automático: {}", p.display());
                    marcar(app, |e| {
                        e.ultimo_backup = Some(db::agora());
                        e.ultimo_backup_arquivo = Some(p.display().to_string());
                        e.ultimo_backup_erro = None;
                    });
                    Ok(())
                }
                Err(err) => {
                    let m = err.to_string();
                    marcar(app, |e| e.ultimo_backup_erro = Some(m));
                    Err(err)
                }
            }
        })
    }
}

/// Liga a fila de campanhas assim que o banco estiver no ar e religa se ela parar.
#[derive(Default)]
pub struct FilaViva {
    /// já ligou uma vez (a partir daí, fila parada é fila que caiu)
    ja_ligou: AtomicBool,
}

impl TarefaDeFundo<App> for FilaViva {
    fn nome(&self) -> &'static str {
        "fila de campanhas"
    }

    fn intervalo(&self) -> Duration {
        Duration::from_secs(10)
    }

    fn volta<'a>(&'a self, app: &'a App) -> Volta<'a> {
        Box::pin(async move {
            if app.fila().rodando() || app.banco_pronto().await.is_none() {
                return Ok(());
            }
            // a primeira vez é a partida; depois disso, a fila tinha parado sozinha
            if self.ja_ligou.swap(true, Ordering::SeqCst) {
                tracing::warn!("fila de campanhas parada: religando");
                marcar(app, |e| e.fila_reiniciada_em = Some(db::agora()));
            }
            app.ligar_fila().await;
            Ok(())
        })
    }
}

/// Procura uma versão nova do Eng uma vez por dia (se ligado em Configurações).
pub struct ProcurarAtualizacao;

impl TarefaDeFundo<App> for ProcurarAtualizacao {
    fn nome(&self) -> &'static str {
        "atualização"
    }

    fn intervalo(&self) -> Duration {
        MEIA_HORA
    }

    fn primeira_espera(&self) -> Duration {
        FOLGA_INICIAL
    }

    fn volta<'a>(&'a self, app: &'a App) -> Volta<'a> {
        Box::pin(async move {
            let cfg = app.config().await;
            let agora = db::agora();
            let ja_hoje = app
                .estado_supervisor()
                .lock()
                .ok()
                .and_then(|g| g.atualizacao_verificada_em)
                .is_some_and(|d| d.date() == agora.date());
            if !cfg.atualizacao.verificar || cfg.atualizacao.url.trim().is_empty() || ja_hoje {
                return Ok(());
            }
            let r = crate::manutencao::buscar_manifesto(&cfg.atualizacao.url).await;
            marcar(app, |e| {
                e.atualizacao_verificada_em = Some(agora);
                match &r {
                    Ok(m) => {
                        e.atualizacao_erro = None;
                        e.atualizacao_disponivel =
                            crate::manutencao::versao_maior(&m.versao, VERSAO).then(|| m.clone());
                    }
                    Err(err) => e.atualizacao_erro = Some(err.to_string()),
                }
            });
            r.map(|_| ())
        })
    }
}
