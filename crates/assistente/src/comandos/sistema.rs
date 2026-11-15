//! Comandos do módulo `plataforma` (os que só dependem deste crate; etapa 5 da ADR 0022).

use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos de `plataforma` que moram neste crate.
pub struct Sistema;

impl<C: Contexto> Modulo<C> for Sistema {
    const NOME: &'static str = "plataforma";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<AssistentePasso>(nome);
    }
}

// ------------------------------------------------------------------------- Prumo

/// O próximo passo da conversa com o Prumo (resposta, pergunta ou ação a confirmar).
#[derive(Debug, Deserialize, TS)]
pub struct AssistentePasso {
    /// a conversa até aqui
    pub historico: Vec<crate::assistente::Mensagem>,
}

impl<C: Contexto> Comando<C> for AssistentePasso {
    const NOME: &'static str = "assistente_passo";
    type Saida = crate::assistente::Passo;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let cfg = app.config().await.ia;
        crate::assistente::passo(
            &app.ia(),
            &cfg,
            &crate::assistente::PERFIL_CRM,
            &self.historico,
        )
        .await
    }
}
