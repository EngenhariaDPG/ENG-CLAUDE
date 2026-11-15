//! Comandos dos parceiros (módulo `crm`, ADR 0033).

use crate::parceiro::{self, DadosParceiro, Parceiro};
use eng_plataforma::comando::{Comando, Feito, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos dos parceiros.
pub struct ComandosParceiro;

impl<C: Contexto> Modulo<C> for ComandosParceiro {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<ParceiroListar>(nome);
        r.registrar::<ParceiroSalvar>(nome);
        r.registrar::<ParceiroArquivar>(nome);
    }
}

/// Os parceiros com os números das indicações.
#[derive(Debug, Deserialize, TS)]
pub struct ParceiroListar {
    /// `true` inclui os arquivados
    #[ts(optional = nullable)]
    pub incluir_arquivados: Option<bool>,
}

impl<C: Contexto> Comando<C> for ParceiroListar {
    const NOME: &'static str = "parceiro_listar";
    type Saida = Vec<Parceiro>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        parceiro::listar(&app.db().await?, self.incluir_arquivados.unwrap_or(false)).await
    }
}

/// Cria (sem `id`) ou edita um parceiro.
#[derive(Debug, Deserialize, TS)]
pub struct ParceiroSalvar {
    /// parceiro a editar; vazio cria um novo
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// nome, tipo, contato, comissão
    pub dados: DadosParceiro,
}

impl<C: Contexto> Comando<C> for ParceiroSalvar {
    const NOME: &'static str = "parceiro_salvar";
    type Saida = Parceiro;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        parceiro::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva o parceiro (as indicações continuam ligadas a ele).
#[derive(Debug, Deserialize, TS)]
pub struct ParceiroArquivar {
    /// id do parceiro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for ParceiroArquivar {
    const NOME: &'static str = "parceiro_arquivar";
    type Saida = Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        parceiro::arquivar(&app.db().await?, self.id).await?;
        Ok(Feito { ok: true })
    }
}
