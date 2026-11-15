//! Comandos da persona, do manual de vendas e do que a IA aprendeu com as correções (módulo `crm`,
//! ADR 0038).

use crate::persona::{self, DadosPersona, Persona};
use crate::treino::{self, Correcao, ManualVendas};
use eng_plataforma::comando::{Comando, Feito, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos da persona e do treino da IA de vendas.
pub struct ComandosTreino;

impl<C: Contexto> Modulo<C> for ComandosTreino {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<PersonaListar>(nome);
        r.registrar::<PersonaSalvar>(nome);
        r.registrar::<PersonaArquivar>(nome);
        r.registrar::<CampanhaPersona>(nome);
        r.registrar::<ManualVendasVer>(nome);
        r.registrar::<ManualVendasSalvar>(nome);
        r.registrar::<CorrecaoListar>(nome);
        r.registrar::<CorrecaoEsquecer>(nome);
    }
}

/// As personas.
#[derive(Debug, Deserialize, TS)]
pub struct PersonaListar {
    /// `true` inclui as arquivadas
    #[ts(optional = nullable)]
    pub incluir_arquivadas: Option<bool>,
}

impl<C: Contexto> Comando<C> for PersonaListar {
    const NOME: &'static str = "persona_listar";
    type Saida = Vec<Persona>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        persona::listar(&app.db().await?, self.incluir_arquivadas.unwrap_or(false)).await
    }
}

/// Cria (sem `id`) ou edita uma persona.
#[derive(Debug, Deserialize, TS)]
pub struct PersonaSalvar {
    /// persona a editar; vazio cria uma nova
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// nome, cargo, empresa, dores, ganhos, objeções, como falar
    pub dados: DadosPersona,
}

impl<C: Contexto> Comando<C> for PersonaSalvar {
    const NOME: &'static str = "persona_salvar";
    type Saida = Persona;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        persona::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva a persona (as campanhas que a usam continuam com ela).
#[derive(Debug, Deserialize, TS)]
pub struct PersonaArquivar {
    /// id da persona
    pub id: i64,
}

impl<C: Contexto> Comando<C> for PersonaArquivar {
    const NOME: &'static str = "persona_arquivar";
    type Saida = Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        persona::arquivar(&app.db().await?, self.id).await?;
        Ok(Feito { ok: true })
    }
}

/// Liga a campanha a uma persona (vazio desliga).
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaPersona {
    /// id da campanha
    pub id: i64,
    /// persona; vazio = sem persona
    #[ts(optional = nullable)]
    pub persona_id: Option<i64>,
}

impl<C: Contexto> Comando<C> for CampanhaPersona {
    const NOME: &'static str = "campanha_persona";
    type Saida = crate::campanha::CampanhaVer;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::campanha::cadencia::definir_persona(&app.db().await?, self.id, self.persona_id).await
    }
}

/// O manual de vendas (o editado, ou o padrão do Eng).
#[derive(Debug, Deserialize, TS)]
pub struct ManualVendasVer {}

impl<C: Contexto> Comando<C> for ManualVendasVer {
    const NOME: &'static str = "manual_vendas_ver";
    type Saida = ManualVendas;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        treino::manual(&app.db().await?).await
    }
}

/// Grava o manual de vendas; vazio volta ao padrão do Eng.
#[derive(Debug, Deserialize, TS)]
pub struct ManualVendasSalvar {
    /// o texto (seções com "## "); vazio = padrão
    #[ts(optional = nullable)]
    pub texto: Option<String>,
}

impl<C: Contexto> Comando<C> for ManualVendasSalvar {
    const NOME: &'static str = "manual_vendas_salvar";
    type Saida = ManualVendas;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        treino::salvar_manual(&app.db().await?, self.texto).await
    }
}

/// O que a IA aprendeu: as correções que você fez nas mensagens dela.
#[derive(Debug, Deserialize, TS)]
pub struct CorrecaoListar {}

impl<C: Contexto> Comando<C> for CorrecaoListar {
    const NOME: &'static str = "correcao_listar";
    type Saida = Vec<Correcao>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        treino::listar(&app.db().await?).await
    }
}

/// Esquece uma correção (deixa de ir como exemplo para a IA).
#[derive(Debug, Deserialize, TS)]
pub struct CorrecaoEsquecer {
    /// id da correção
    pub id: i64,
}

impl<C: Contexto> Comando<C> for CorrecaoEsquecer {
    const NOME: &'static str = "correcao_esquecer";
    type Saida = Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        treino::esquecer(&app.db().await?, self.id).await?;
        Ok(Feito { ok: true })
    }
}
