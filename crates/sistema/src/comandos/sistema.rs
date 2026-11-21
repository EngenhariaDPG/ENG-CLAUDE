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
        r.registrar::<PrimeiraAberturaVer>(nome);
        r.registrar::<PrimeiraAberturaMarcar>(nome);
    }
}

/// A primeira abertura (fase 7, F7-R05 e F7-R06): se o assistente já foi feito ou pulado. Os dois
/// programas registram este comando (o Eng CRM pelo `eng-core`, o Eng ERP pelo núcleo dele).
#[derive(Debug, Deserialize, TS)]
pub struct PrimeiraAberturaVer {}

impl<C: Contexto> Comando<C> for PrimeiraAberturaVer {
    const NOME: &'static str = "primeira_abertura_ver";
    type Saida = crate::config::ConfigPrimeiraAbertura;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        Ok(app.config().await.primeira_abertura)
    }
}

/// Marca o assistente da primeira abertura como feito (terminou ou pulou) ou como não feito (a
/// engrenagem pede para refazer). Grava na configuração do programa, não no banco.
#[derive(Debug, Deserialize, TS)]
pub struct PrimeiraAberturaMarcar {
    /// `true` = feito ou pulado; `false` = abrir de novo.
    pub feita: bool,
}

impl<C: Contexto> Comando<C> for PrimeiraAberturaMarcar {
    const NOME: &'static str = "primeira_abertura_marcar";
    type Saida = crate::config::ConfigPrimeiraAbertura;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let c = app.mudar_config(|c| c.primeira_abertura.feita = self.feita).await?;
        Ok(c.primeira_abertura)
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
