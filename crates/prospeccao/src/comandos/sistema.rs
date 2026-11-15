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
        r.registrar::<IaTestar>(nome);
    }
}

/// Gera uma frase de teste para conferir que a IA responde e com que velocidade.
#[derive(Debug, Deserialize, TS)]
pub struct IaTestar {}

impl<C: Contexto> Comando<C> for IaTestar {
    const NOME: &'static str = "ia_testar";
    type Saida = crate::fila::TesteIa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let cfg = app.config().await;
        crate::fila::testar_ia(&cfg, &app.ia()).await
    }
}
