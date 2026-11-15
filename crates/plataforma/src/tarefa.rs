//! Trabalho em segundo plano.
//!
//! Dois tipos de trabalho rodam fora do pedido da tela:
//!
//! - **Tarefas de fundo** ([`TarefaDeFundo`]): repetem sozinhas de tempos em tempos enquanto o Eng
//!   Servidor está no ar (revisar a agenda, fazer o backup do dia, mandar os e-mails da fila, rodar os
//!   fluxos). Quem as liga é o [`Agendador`], dono dos laços: cada tarefa só diz o nome, de quanto em
//!   quanto tempo roda e o que faz numa volta.
//! - **Trabalhos sob pedido** ([`Trabalho`]): começam por um comando (importar a base da Receita,
//!   instalar a IA, gerar um Raio-X), rodam uma vez e publicam o andamento ([`Progresso`]) para a tela
//!   acompanhar. Só um de cada tipo roda por vez.
//!
//! ```
//! use eng_plataforma::tarefa::{Agendador, TarefaDeFundo, Volta};
//! use std::sync::Arc;
//! use std::sync::atomic::{AtomicU32, Ordering};
//! use std::time::Duration;
//!
//! struct Contador(AtomicU32);
//!
//! struct Contar;
//! impl TarefaDeFundo<Contador> for Contar {
//!     fn nome(&self) -> &'static str { "contar" }
//!     fn intervalo(&self) -> Duration { Duration::from_millis(10) }
//!     fn volta<'a>(&'a self, ctx: &'a Contador) -> Volta<'a> {
//!         Box::pin(async move {
//!             ctx.0.fetch_add(1, Ordering::SeqCst);
//!             Ok(())
//!         })
//!     }
//! }
//!
//! # tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap().block_on(async {
//! let ctx = Arc::new(Contador(AtomicU32::new(0)));
//! let agendador = Agendador::novo();
//! agendador.adicionar(Contar);
//! agendador.ligar(ctx.clone());
//! tokio::time::sleep(Duration::from_millis(60)).await;
//! agendador.parar();
//! assert!(ctx.0.load(Ordering::SeqCst) >= 2);
//! assert_eq!(agendador.situacao()[0].nome, "contar");
//! # });
//! ```

use crate::erro::Resultado;
use crate::tempo::agora;
use chrono::NaiveDateTime;
use serde::Serialize;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::Notify;
use ts_rs::TS;

// ===================================================================== trabalho sob pedido

/// Andamento de um trabalho sob pedido, como a tela mostra.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct Progresso {
    /// `true` enquanto o trabalho está rodando
    pub ativo: bool,
    /// o que está sendo feito ("Importando a base da Receita: MG")
    pub titulo: String,
    /// etapa atual ("Baixando Estabelecimentos3.zip")
    pub etapa: String,
    /// quanto da etapa já foi feito
    pub feito: u64,
    /// tamanho da etapa (0 = sem medida)
    pub total: u64,
    /// unidade de `feito` e `total` ("bytes", "linhas", "itens")
    pub unidade: String,
    /// erro que interrompeu o último trabalho
    pub erro: Option<String>,
    /// quando começou
    pub iniciado_em: Option<NaiveDateTime>,
    /// quando terminou
    pub concluido_em: Option<NaiveDateTime>,
    /// resumo final ("1.234.567 estabelecimentos importados")
    pub resultado: Option<String>,
}

/// Um trabalho sob pedido: o andamento compartilhado entre quem roda e quem acompanha, e o pedido de
/// cancelamento. Clonar dá outra ponta do mesmo trabalho.
#[derive(Clone, Default)]
pub struct Trabalho {
    estado: Arc<Mutex<Progresso>>,
    cancelar: Arc<AtomicBool>,
}

impl Trabalho {
    /// O andamento agora.
    pub fn ver(&self) -> Progresso {
        self.estado.lock().map(|g| g.clone()).unwrap_or_default()
    }

    /// O trabalho está rodando?
    pub fn ativa(&self) -> bool {
        self.ver().ativo
    }

    /// Marca o trabalho como iniciado. Devolve `false` (e não muda nada) se já houver um rodando.
    pub fn comecar(&self, titulo: &str) -> bool {
        let Ok(mut g) = self.estado.lock() else {
            return false;
        };
        if g.ativo {
            return false;
        }
        self.cancelar.store(false, Ordering::SeqCst);
        *g = Progresso {
            ativo: true,
            titulo: titulo.into(),
            iniciado_em: Some(agora()),
            ..Default::default()
        };
        true
    }

    /// Começa uma etapa nova, com o tamanho dela.
    pub fn etapa(&self, etapa: impl Into<String>, total: u64, unidade: &str) {
        self.mudar(|g| {
            g.etapa = etapa.into();
            g.feito = 0;
            g.total = total;
            g.unidade = unidade.into();
        });
    }

    /// Troca só o texto da etapa (mantém o progresso).
    pub fn texto(&self, etapa: impl Into<String>) {
        self.mudar(|g| g.etapa = etapa.into());
    }

    /// Quanto da etapa já foi feito.
    pub fn avancar(&self, feito: u64) {
        self.mudar(|g| g.feito = feito);
    }

    /// Soma ao que já foi feito na etapa.
    pub fn somar(&self, n: u64) {
        self.mudar(|g| g.feito += n);
    }

    /// Marca o fim: o resumo, se deu certo, ou o erro.
    pub fn terminar(&self, resultado: Result<String, String>) {
        self.mudar(|g| {
            g.ativo = false;
            g.concluido_em = Some(agora());
            match resultado {
                Ok(r) => {
                    g.resultado = Some(r);
                    g.erro = None;
                }
                Err(e) => g.erro = Some(e),
            }
        });
    }

    /// Pede para o trabalho parar (ele confere [`Trabalho::cancelado`] entre um passo e outro).
    pub fn pedir_cancelamento(&self) {
        self.cancelar.store(true, Ordering::SeqCst);
    }

    /// Foi pedido para parar?
    pub fn cancelado(&self) -> bool {
        self.cancelar.load(Ordering::SeqCst)
    }

    /// Começa o trabalho em segundo plano: marca o início, roda `trabalho` e grava o resumo (ou o
    /// erro) no fim. Se já houver um rodando, devolve o erro `ocupado` sem começar outro.
    ///
    /// O `trabalho` recebe a ponta do trabalho para publicar o andamento e conferir o cancelamento.
    pub fn rodar<F, Fut>(&self, titulo: &str, ocupado: &str, trabalho: F) -> Resultado<()>
    where
        F: FnOnce(Trabalho) -> Fut,
        Fut: Future<Output = Result<String, String>> + Send + 'static,
    {
        if !self.comecar(titulo) {
            return Err(crate::Erro::Regra(ocupado.into()));
        }
        let fut = trabalho(self.clone());
        let t = self.clone();
        tokio::spawn(async move { t.terminar(fut.await) });
        Ok(())
    }

    fn mudar(&self, f: impl FnOnce(&mut Progresso)) {
        if let Ok(mut g) = self.estado.lock() {
            f(&mut g);
        }
    }
}

// ===================================================================== tarefas de fundo

/// O que uma volta de tarefa devolve (já em caixa, para o agendador guardar tarefas diferentes juntas).
pub type Volta<'a> = Pin<Box<dyn Future<Output = Resultado<()>> + Send + 'a>>;

/// Tarefa que repete de tempos em tempos enquanto o Eng Servidor está no ar.
///
/// `C` é o contexto que a tarefa recebe a cada volta (no Eng, o `App`). A tarefa não cria laço nem
/// espera: só diz o que fazer numa volta; o [`Agendador`] cuida do resto (primeira espera, intervalo,
/// acordar antes da hora, parar, registrar o último erro).
pub trait TarefaDeFundo<C>: Send + Sync + 'static {
    /// Nome curto, para o log e para a situação das tarefas.
    fn nome(&self) -> &'static str;

    /// Quanto esperar entre o fim de uma volta e o começo da próxima.
    fn intervalo(&self) -> Duration;

    /// Quanto esperar antes da primeira volta (o padrão é não esperar).
    fn primeira_espera(&self) -> Duration {
        Duration::ZERO
    }

    /// Aviso que faz a próxima volta começar antes do intervalo (ex.: e-mail novo na fila).
    fn acordador(&self) -> Option<Arc<Notify>> {
        None
    }

    /// Uma volta. Um erro só fica registrado: a tarefa roda de novo no intervalo seguinte.
    fn volta<'a>(&'a self, ctx: &'a C) -> Volta<'a>;
}

/// Situação de uma tarefa de fundo, para o diagnóstico.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct SituacaoTarefa {
    /// nome da tarefa
    pub nome: &'static str,
    /// voltas feitas desde que o agendador ligou
    pub voltas: u64,
    /// quando a última volta terminou
    pub ultima_volta: Option<NaiveDateTime>,
    /// erro da última volta (vazio se deu certo)
    pub ultimo_erro: Option<String>,
    /// está no meio de uma volta agora
    pub rodando: bool,
}

/// Liga e para as tarefas de fundo. Cada tarefa roda no seu próprio laço; uma tarefa lenta não atrasa
/// as outras. Pode ser guardado pelo próprio contexto (o agendador não guarda o contexto, só os laços).
pub struct Agendador<C> {
    tarefas: Mutex<Vec<Arc<dyn TarefaDeFundo<C>>>>,
    situacao: Arc<Mutex<Vec<SituacaoTarefa>>>,
    ligado: AtomicBool,
    parar: Arc<AtomicBool>,
    aviso_parar: Arc<Notify>,
}

impl<C: Send + Sync + 'static> Default for Agendador<C> {
    fn default() -> Self {
        Self::novo()
    }
}

impl<C: Send + Sync + 'static> Agendador<C> {
    /// Agendador vazio e desligado.
    pub fn novo() -> Self {
        Agendador {
            tarefas: Mutex::new(Vec::new()),
            situacao: Arc::new(Mutex::new(Vec::new())),
            ligado: AtomicBool::new(false),
            parar: Arc::new(AtomicBool::new(false)),
            aviso_parar: Arc::new(Notify::new()),
        }
    }

    /// Acrescenta uma tarefa (antes de [`Agendador::ligar`]).
    pub fn adicionar(&self, tarefa: impl TarefaDeFundo<C>) {
        if let Ok(mut t) = self.tarefas.lock() {
            t.push(Arc::new(tarefa));
        }
    }

    /// Liga um laço por tarefa, com o contexto. Ligar de novo não faz nada.
    pub fn ligar(&self, ctx: Arc<C>) {
        if self.ligado.swap(true, Ordering::SeqCst) {
            return;
        }
        let tarefas = self.tarefas.lock().map(|t| t.clone()).unwrap_or_default();
        if let Ok(mut s) = self.situacao.lock() {
            *s = tarefas
                .iter()
                .map(|t| SituacaoTarefa {
                    nome: t.nome(),
                    ..Default::default()
                })
                .collect();
        }
        for (i, tarefa) in tarefas.into_iter().enumerate() {
            let laco = Laco {
                indice: i,
                tarefa,
                ctx: ctx.clone(),
                situacao: self.situacao.clone(),
                parar: self.parar.clone(),
                aviso_parar: self.aviso_parar.clone(),
            };
            tokio::spawn(laco.rodar());
        }
    }

    /// As tarefas estão ligadas?
    pub fn ligado(&self) -> bool {
        self.ligado.load(Ordering::SeqCst) && !self.parar.load(Ordering::SeqCst)
    }

    /// Para todas as tarefas (a volta em andamento termina; nenhuma outra começa).
    pub fn parar(&self) {
        self.parar.store(true, Ordering::SeqCst);
        self.aviso_parar.notify_waiters();
    }

    /// Situação de cada tarefa.
    pub fn situacao(&self) -> Vec<SituacaoTarefa> {
        self.situacao.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

/// O laço de uma tarefa: espera, roda, registra, espera de novo.
struct Laco<C> {
    indice: usize,
    tarefa: Arc<dyn TarefaDeFundo<C>>,
    ctx: Arc<C>,
    situacao: Arc<Mutex<Vec<SituacaoTarefa>>>,
    parar: Arc<AtomicBool>,
    aviso_parar: Arc<Notify>,
}

impl<C: Send + Sync + 'static> Laco<C> {
    async fn rodar(self) {
        if !self.esperar(self.tarefa.primeira_espera(), None).await {
            return;
        }
        let acordador = self.tarefa.acordador();
        loop {
            self.marcar(|s| s.rodando = true);
            let r = self.tarefa.volta(&self.ctx).await;
            if let Err(e) = &r {
                tracing::warn!("{}: {e}", self.tarefa.nome());
            }
            self.marcar(|s| {
                s.rodando = false;
                s.voltas += 1;
                s.ultima_volta = Some(agora());
                s.ultimo_erro = r.as_ref().err().map(|e| e.to_string());
            });
            if !self
                .esperar(self.tarefa.intervalo(), acordador.as_deref())
                .await
            {
                return;
            }
        }
    }

    /// Espera o tempo (ou o acordador). Devolve `false` se foi pedido para parar.
    async fn esperar(&self, tempo: Duration, acordador: Option<&Notify>) -> bool {
        // o aviso é criado antes de conferir: um `parar` entre os dois não se perde
        let parar = self.aviso_parar.notified();
        if self.parar.load(Ordering::SeqCst) {
            return false;
        }
        let acordar = async {
            match acordador {
                Some(a) => a.notified().await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            _ = tokio::time::sleep(tempo) => {}
            _ = acordar => {}
            _ = parar => {}
        }
        !self.parar.load(Ordering::SeqCst)
    }

    fn marcar(&self, f: impl FnOnce(&mut SituacaoTarefa)) {
        if let Ok(mut s) = self.situacao.lock() {
            if let Some(x) = s.get_mut(self.indice) {
                f(x);
            }
        }
    }
}
