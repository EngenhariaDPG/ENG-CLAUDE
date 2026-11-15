//! Tarefas de fundo do Eng (etapa 3 da ADR 0022): o que roda sozinho enquanto o Eng Servidor (ou o
//! `eng serve`) está no ar.
//!
//! Cada tarefa é um tipo com [`TarefaDeFundo`]: diz o nome, o intervalo e o que faz numa volta. Quem
//! liga, espera, acorda e para é o [`Agendador`](eng_plataforma::tarefa::Agendador) que o `App`
//! guarda (`App::ligar_tarefas`). Programas de um comando só (a CLI) não ligam tarefas.
//!
//! | Tarefa | Intervalo | O que faz |
//! | --- | --- | --- |
//! | [`banco::VigiaDoBanco`] | 5 s | religa o PostgreSQL embutido se ele cair |
//! | [`supervisor::FilaViva`] | 10 s | liga a fila de campanhas e religa se ela parar |
//! | [`correio::Correio`] | 20 s (ou na hora, com e-mail novo) | manda os e-mails e lê as respostas |
//! | [`radar::AtualizarRadar`] | 10 min (coleta a cada 6 h) | notícias do Raio-X de oportunidades |
//! | [`supervisor::RevisarAgenda`] | 30 min | gera as tarefas vencidas; apaga dados velhos do Maps |
//! | [`supervisor::BackupDoDia`] | 30 min | backup automático, uma vez por dia |
//! | [`supervisor::ProcurarAtualizacao`] | 30 min | versão nova, uma vez por dia |

pub mod banco;
pub mod correio;
pub mod radar;
pub mod supervisor;

use crate::api::App;
use eng_plataforma::tarefa::Agendador;
pub use eng_plataforma::tarefa::{TarefaDeFundo, Volta};
use std::sync::Mutex;

/// Registra todas as tarefas de fundo do Eng no agendador.
pub fn registrar(agendador: &Agendador<App>, app: &App) {
    agendador.adicionar(banco::VigiaDoBanco::novo());
    agendador.adicionar(supervisor::FilaViva::default());
    agendador.adicionar(correio::Correio::novo(app.acordador_correio()));
    agendador.adicionar(radar::AtualizarRadar);
    agendador.adicionar(supervisor::RevisarAgenda);
    agendador.adicionar(supervisor::BackupDoDia);
    agendador.adicionar(supervisor::ProcurarAtualizacao);
}

/// Muda um estado compartilhado (se o cadeado estiver envenenado, segue sem mudar).
pub(crate) fn marcar_em<T>(m: &Mutex<T>, f: impl FnOnce(&mut T)) {
    if let Ok(mut g) = m.lock() {
        f(&mut g);
    }
}
