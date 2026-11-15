//! Comandos do módulo `base` (etapa 2 da ADR 0022).

use crate::api::App;
use crate::{agenda, varredura};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use serde::Deserialize;
use ts_rs::TS;

// Os comandos que só dependem do módulo moram no crate dele (etapa 5 da ADR 0022).
pub use eng_base::comandos::base::*;
pub use eng_prospeccao::comandos::base::*;

/// Comandos de `base`.
pub struct Base;

impl Modulo<App> for Base {
    const NOME: &'static str = "base";
    fn comandos(r: &mut Registro<App>) {
        r.registrar::<EmpresaFicha>(Self::NOME);
        r.registrar::<AgendaHojeConsultar>(Self::NOME);
        r.registrar::<AgendaVarrer>(Self::NOME);
        r.registrar::<BuscaGlobal>(Self::NOME);
    }
}

/// Ficha completa da empresa: contatos, oportunidades, propostas e histórico.
#[derive(Debug, Deserialize, TS)]
pub struct EmpresaFicha {
    /// id do registro
    pub id: i64,
}

impl Comando<App> for EmpresaFicha {
    const NOME: &'static str = "empresa_ficha";
    type Saida = crate::visoes::FichaEmpresa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        crate::visoes::empresa_ficha(&app.db().await?, self.id).await
    }
}

/// O que fazer hoje (vencidas, de hoje e próximas). Antes, varre a agenda para gerar o que venceu.
#[derive(Debug, Deserialize, TS)]
pub struct AgendaHojeConsultar {}

impl Comando<App> for AgendaHojeConsultar {
    const NOME: &'static str = "agenda_hoje";
    type Saida = agenda::AgendaHoje;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        // a tela "Hoje" já mostra o que a varredura gerou agora (sem esperar a da madrugada)
        if let Err(e) = varredura::varrer(&db, &app.config().await.agenda).await {
            tracing::warn!("agenda: {e}");
        }
        agenda::agenda_hoje(&db).await
    }
}

/// Varre agora propostas, oportunidades, campanhas e leads e gera as tarefas que faltam.
#[derive(Debug, Deserialize, TS)]
pub struct AgendaVarrer {}

impl Comando<App> for AgendaVarrer {
    const NOME: &'static str = "agenda_varrer";
    type Saida = varredura::ResultadoVarredura;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        varredura::varrer(&app.db().await?, &app.config().await.agenda).await
    }
}

/// Busca em tudo (empresas, contatos, oportunidades e propostas) pelo texto.
#[derive(Debug, Deserialize, TS)]
pub struct BuscaGlobal {
    /// o que procurar (sem acento e sem caixa)
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<String>")]
    pub texto: String,
}

impl Comando<App> for BuscaGlobal {
    const NOME: &'static str = "busca_global";
    type Saida = Vec<crate::busca::ResultadoBusca>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        crate::busca::buscar(&app.db().await?, &self.texto).await
    }
}
