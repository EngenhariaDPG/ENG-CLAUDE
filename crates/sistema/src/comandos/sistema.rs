//! Comandos do módulo `plataforma` (os que só dependem deste crate; etapa 5 da ADR 0022).

use crate::contexto::Contexto;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos de `plataforma` que moram neste crate.
pub struct Sistema;

impl<C: Contexto> Modulo<C> for Sistema {
    const NOME: &'static str = "plataforma";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<UsoHistorico>(nome);
    }
}

/// Respostas do questionário de uso ao longo do tempo, para ver se o Eng está devolvendo horas.
#[derive(Debug, Deserialize, TS)]
pub struct UsoHistorico {}

impl<C: Contexto> Comando<C> for UsoHistorico {
    const NOME: &'static str = "uso_historico";
    type Saida = crate::manutencao::HistoricoUso;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::manutencao::uso_historico(&app.db().await?).await
    }
}
