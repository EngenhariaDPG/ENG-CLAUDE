//! Comandos da qualificação da oportunidade (módulo `crm`, ADR 0032).

use crate::qualificacao::{self, DadosQualificacao, FichaQualificacao, TipoObjecao};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos da qualificação.
pub struct ComandosQualificacao;

impl<C: Contexto> Modulo<C> for ComandosQualificacao {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<QualificacaoVer>(nome);
        r.registrar::<QualificacaoSalvar>(nome);
        r.registrar::<QualificacaoObjecao>(nome);
    }
}

/// A ficha de qualificação da oportunidade, a nota e o que falta saber.
#[derive(Debug, Deserialize, TS)]
pub struct QualificacaoVer {
    /// a oportunidade
    pub oportunidade_id: i64,
}

impl<C: Contexto> Comando<C> for QualificacaoVer {
    const NOME: &'static str = "qualificacao_ver";
    type Saida = FichaQualificacao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        qualificacao::ver(&app.db().await?, self.oportunidade_id).await
    }
}

/// Grava a ficha de qualificação (e o roteiro da visita).
#[derive(Debug, Deserialize, TS)]
pub struct QualificacaoSalvar {
    /// a oportunidade
    pub oportunidade_id: i64,
    /// a ficha
    pub dados: DadosQualificacao,
}

impl<C: Contexto> Comando<C> for QualificacaoSalvar {
    const NOME: &'static str = "qualificacao_salvar";
    type Saida = FichaQualificacao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        qualificacao::salvar(&app.db().await?, self.oportunidade_id, self.dados).await
    }
}

/// Registra uma objeção do cliente.
#[derive(Debug, Deserialize, TS)]
pub struct QualificacaoObjecao {
    /// a oportunidade
    pub oportunidade_id: i64,
    /// o tipo da objeção
    pub tipo: TipoObjecao,
    /// o que o cliente disse
    #[ts(optional = nullable)]
    pub texto: Option<String>,
}

impl<C: Contexto> Comando<C> for QualificacaoObjecao {
    const NOME: &'static str = "qualificacao_objecao";
    type Saida = FichaQualificacao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        qualificacao::objecao(
            &app.db().await?,
            self.oportunidade_id,
            self.tipo,
            self.texto,
        )
        .await
    }
}
