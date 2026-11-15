//! Vigia do banco: a cada 5 s confere se o PostgreSQL está no ar; se o embutido caiu, religa e
//! acompanha até voltar. A situação aparece na barra do Eng ([`EstadoBanco`]).

use super::{marcar_em, Volta};
use crate::api::{App, EstadoBanco};
use crate::db;
use crate::erro::Resultado;
use crate::servidor_postgres as servidor_pg;
use eng_plataforma::tarefa::TarefaDeFundo;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Espera entre tentativas de religar depois de uma falha: cresce 15 s a cada falha, até 2 min.
#[derive(Debug)]
struct EsperaCrescente {
    falhas: u32,
    proxima: Instant,
}

impl EsperaCrescente {
    fn zerar(&mut self) {
        self.falhas = 0;
    }

    fn falhou(&mut self) {
        self.falhas += 1;
        self.proxima = Instant::now() + Duration::from_secs((15 * self.falhas as u64).min(120));
    }

    fn pode_tentar(&self) -> bool {
        Instant::now() >= self.proxima
    }
}

/// O vigia do banco (só no Eng Servidor e no `eng serve`).
pub struct VigiaDoBanco {
    espera: Mutex<EsperaCrescente>,
}

impl VigiaDoBanco {
    /// Vigia sem falhas anotadas.
    pub fn novo() -> Self {
        VigiaDoBanco {
            espera: Mutex::new(EsperaCrescente {
                falhas: 0,
                proxima: Instant::now(),
            }),
        }
    }

    fn espera(&self, f: impl FnOnce(&mut EsperaCrescente)) {
        marcar_em(&self.espera, f);
    }

    fn pode_tentar(&self) -> bool {
        self.espera.lock().map(|e| e.pode_tentar()).unwrap_or(true)
    }
}

impl Default for VigiaDoBanco {
    fn default() -> Self {
        Self::novo()
    }
}

fn marcar(app: &App, f: impl FnOnce(&mut EstadoBanco)) {
    marcar_em(app.estado_banco(), f);
}

impl TarefaDeFundo<App> for VigiaDoBanco {
    fn nome(&self) -> &'static str {
        "vigia do banco"
    }

    fn intervalo(&self) -> Duration {
        Duration::from_secs(5)
    }

    fn primeira_espera(&self) -> Duration {
        Duration::from_secs(5)
    }

    fn volta<'a>(&'a self, app: &'a App) -> Volta<'a> {
        Box::pin(async move {
            // durante a partida quem liga o banco é o `App::iniciar`: o vigia não se mete
            if app.em_partida().await {
                return Ok(());
            }
            self.conferir(app).await
        })
    }
}

impl VigiaDoBanco {
    /// Uma conferência: banco no ar, processo ainda subindo, ou religar.
    async fn conferir(&self, app: &App) -> Resultado<()> {
        let cfg = app.config().await;
        let Some(c) = cfg.conexao.clone() else {
            return Ok(());
        };
        if servidor_pg::porta_aberta(c.porta).await {
            self.no_ar(app);
        } else if !cfg.embutido {
            // PostgreSQL do próprio usuário: o Eng não liga nem desliga, só avisa
            let m = format!(
                "O servidor PostgreSQL em {}:{} não responde. Ligue o PostgreSQL e tente de novo.",
                c.host, c.porta
            );
            falhou(app, m);
        } else if self.processo_subindo(app) {
            marcar(app, |e| {
                e.situacao = "religando".into();
                e.mensagem = Some("Religando o banco de dados…".into());
            });
        } else if self.pode_tentar() {
            self.religar(app, c.porta);
        }
        Ok(())
    }

    /// O banco respondeu: se estava fora, avisa que voltou.
    fn no_ar(&self, app: &App) {
        let estava_fora = situacao_em(app, &["religando", "falhou"]);
        if estava_fora {
            tracing::info!("banco de dados de volta");
            marcar(app, |e| {
                e.situacao = "ok".into();
                e.religado_em = Some(db::agora());
                e.mensagem = Some(format!(
                    "O banco de dados parou e foi religado às {}",
                    db::agora().format("%H:%M")
                ));
            });
        } else {
            marcar(app, |e| {
                if e.situacao.is_empty() {
                    e.situacao = "ok".into();
                }
            });
        }
        self.espera(EsperaCrescente::zerar);
    }

    /// O processo que ligamos ainda está subindo (recuperação depois de uma queda)? Se ele saiu,
    /// anota a queda e o motivo.
    fn processo_subindo(&self, app: &App) -> bool {
        let mut g = app.processo_pg().lock().unwrap_or_else(|p| p.into_inner());
        let st = match g.as_mut().map(|ch| ch.try_wait()) {
            Some(Ok(None)) => return true,
            Some(Ok(Some(st))) => st,
            Some(Err(_)) | None => return false,
        };
        g.take();
        let m = servidor_pg::motivo_da_parada(st.code());
        tracing::warn!("PostgreSQL embutido saiu: {m}");
        let estava_ok = situacao_em(app, &["ok", ""]);
        marcar(app, |e| {
            if estava_ok {
                e.quedas += 1;
                e.ultima_queda = Some(db::agora());
            }
            e.situacao = "falhou".into();
            e.mensagem = Some(format!("O banco de dados parou: {m}"));
        });
        // caiu de repente: religa já; falhou ao religar: espera cada vez mais
        if !estava_ok {
            self.espera(EsperaCrescente::falhou);
        }
        false
    }

    /// Liga o PostgreSQL embutido de novo (se a pasta dele existe e há disco).
    fn religar(&self, app: &App, porta: u16) {
        let ja_contou = situacao_em(app, &["falhou", "religando"]);
        tracing::warn!("banco de dados fora do ar: religando");
        marcar(app, |e| {
            if !ja_contou {
                e.quedas += 1;
                e.ultima_queda = Some(db::agora());
            }
            e.situacao = "religando".into();
            e.mensagem = Some("O banco de dados parou. Religando…".into());
        });
        let Some(base) = servidor_pg::pasta_pg() else {
            return falhou(
                app,
                "O banco de dados do Eng (PostgreSQL) não foi encontrado na pasta do programa. Reinstale o Eng.",
            );
        };
        if servidor_pg::situacao_disco().is_some_and(|d| d.nivel == "critico") {
            return falhou(
                app,
                "O banco de dados parou porque o disco está cheio. Libere espaço; o Eng religa sozinho em seguida.",
            );
        }
        match servidor_pg::religar(&base, porta) {
            Ok(filho) => marcar_em(app.processo_pg(), |g| *g = Some(filho)),
            Err(err) => {
                falhou(app, format!("Não consegui religar o banco de dados: {err}"));
                self.espera(EsperaCrescente::falhou);
            }
        }
    }
}

/// A situação do banco é uma destas?
fn situacao_em(app: &App, situacoes: &[&str]) -> bool {
    app.estado_banco()
        .lock()
        .map(|e| situacoes.contains(&e.situacao.as_str()))
        .unwrap_or(false)
}

/// Marca o banco como fora do ar, com a mensagem para a barra do Eng.
fn falhou(app: &App, mensagem: impl Into<String>) {
    let m = mensagem.into();
    marcar(app, |e| {
        e.situacao = "falhou".into();
        e.mensagem = Some(m);
    });
}
