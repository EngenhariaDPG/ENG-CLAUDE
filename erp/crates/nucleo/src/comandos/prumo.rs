//! Os comandos do Prumo no Eng ERP (0.8, ADR 0044): os mesmos nomes do Eng CRM
//! (`assistente_passo` e `assistente_executar`), para a tela do Prumo ser uma só; o que muda é o
//! perfil ([`crate::prumo::PERFIL_ERP`]).

use crate::app::App;
use eng_assistente::assistente::{self as prumo, Acao, Execucao, Mensagem, Passo};
use eng_plataforma::comando::Comando;
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// O próximo passo da conversa com o Prumo (resposta, pergunta ou ação a confirmar).
#[derive(Debug, Deserialize, TS)]
pub struct AssistentePasso {
    /// a conversa até aqui
    pub historico: Vec<Mensagem>,
}

impl Comando<App> for AssistentePasso {
    const NOME: &'static str = "assistente_passo";
    type Saida = Passo;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let cfg = Contexto::config(app).await.ia;
        prumo::passo(
            &Contexto::ia(app),
            &cfg,
            &crate::prumo::PERFIL_ERP,
            &self.historico,
        )
        .await
    }
}

/// Executa a ação que o Prumo propôs (a tela já pediu a confirmação quando precisava).
#[derive(Debug, Deserialize, TS)]
pub struct AssistenteExecutar {
    /// a ação proposta
    pub acao: Acao,
}

impl Comando<App> for AssistenteExecutar {
    const NOME: &'static str = "assistente_executar";
    type Saida = Execucao;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        crate::prumo::executar(app, self.acao).await
    }
}
