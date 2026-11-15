//! Comandos dos editais abertos (módulo `crm`, ADR 0033) que só dependem deste crate; a busca em
//! segundo plano mora no núcleo (precisa da tarefa do `App`).

use crate::editais::{self, ConfigEditais, DadosInteresse, FiltroEditais, PainelEditais};
use eng_plataforma::comando::{Comando, Feito, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos dos editais.
pub struct ComandosEditais;

impl<C: Contexto> Modulo<C> for ComandosEditais {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<EditalPainel>(nome);
        r.registrar::<EditalConfigSalvar>(nome);
        r.registrar::<EditalInteresse>(nome);
        r.registrar::<EditalDescartar>(nome);
        r.registrar::<EditalReabrir>(nome);
    }
}

/// A configuração, a última busca e os editais.
#[derive(Debug, Deserialize, TS)]
pub struct EditalPainel {
    /// situação, texto, encerrados
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<FiltroEditais>")]
    pub filtro: FiltroEditais,
}

impl<C: Contexto> Comando<C> for EditalPainel {
    const NOME: &'static str = "edital_painel";
    type Saida = PainelEditais;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        editais::painel(&app.db().await?, &self.filtro).await
    }
}

/// Grava o que buscar (UFs, modalidades, palavras, dias).
#[derive(Debug, Deserialize, TS)]
pub struct EditalConfigSalvar {
    /// a configuração
    pub config: ConfigEditais,
}

impl<C: Contexto> Comando<C> for EditalConfigSalvar {
    const NOME: &'static str = "edital_config_salvar";
    type Saida = ConfigEditais;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        editais::salvar_config(&app.db().await?, self.config).await
    }
}

/// Interesse no edital: o órgão é cadastrado e o edital vira oportunidade.
#[derive(Debug, Deserialize, TS)]
pub struct EditalInteresse {
    /// número de controle do PNCP
    pub numero: String,
    /// serviço e valor
    pub dados: DadosInteresse,
}

impl<C: Contexto> Comando<C> for EditalInteresse {
    const NOME: &'static str = "edital_interesse";
    type Saida = eng_crm::crm::Oportunidade;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        editais::interesse(&app.db().await?, &self.numero, self.dados).await
    }
}

/// Descarta editais (com o motivo).
#[derive(Debug, Deserialize, TS)]
pub struct EditalDescartar {
    /// números de controle
    pub numeros: Vec<String>,
    /// por quê
    #[ts(optional = nullable)]
    pub motivo: Option<String>,
}

impl<C: Contexto> Comando<C> for EditalDescartar {
    const NOME: &'static str = "edital_descartar";
    type Saida = Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        editais::descartar(&app.db().await?, &self.numeros, self.motivo).await?;
        Ok(Feito { ok: true })
    }
}

/// Volta um edital descartado para "novo".
#[derive(Debug, Deserialize, TS)]
pub struct EditalReabrir {
    /// número de controle
    pub numero: String,
}

impl<C: Contexto> Comando<C> for EditalReabrir {
    const NOME: &'static str = "edital_reabrir";
    type Saida = Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        editais::reabrir(&app.db().await?, &self.numero).await?;
        Ok(Feito { ok: true })
    }
}
