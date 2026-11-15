//! Comandos da prospecção que dependem do [`App`](crate::api::App): base da Receita, validação de
//! contatos, e-mail, Raio-X e o mapa de mercado com a IA (módulo `crm`, os que só dependem deste crate; etapa 5 da ADR 0022).

use crate::raio_x;
use crate::receita;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos de `crm` que moram neste crate.
pub struct Prospeccao;

impl<C: Contexto> Modulo<C> for Prospeccao {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<Mercado>(nome);
        r.registrar::<EmailEnvios>(nome);
        r.registrar::<EmailCancelar>(nome);
        r.registrar::<EmailRespostas>(nome);
        r.registrar::<EmailRespostaConfirmar>(nome);
        r.registrar::<RaioXLead>(nome);
        r.registrar::<ReceitaPrevia>(nome);
        r.registrar::<ReceitaNomes>(nome);
        r.registrar::<ReceitaMunicipios>(nome);
        r.registrar::<RaioXTemas>(nome);
    }
}

/// Mercado: todas as hipóteses, da maior prioridade para a menor.
#[derive(Debug, Deserialize, TS)]
pub struct Mercado {
    /// `true` inclui as hipóteses abandonadas
    #[ts(optional = nullable)]
    pub incluir_abandonadas: Option<bool>,
}

impl<C: Contexto> Comando<C> for Mercado {
    const NOME: &'static str = "mercado";
    type Saida = Vec<crate::vendas::ItemMercado>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::mercado(
            &app.db().await?,
            &app.config().await.vendas,
            self.incluir_abandonadas.unwrap_or(false),
        )
        .await
    }
}

/// Lista os envios de e-mail conforme o filtro.
#[derive(Debug, Deserialize, TS)]
pub struct EmailEnvios {
    /// filtros da lista
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<crate::email::FiltroEnvio>")]
    pub filtro: crate::email::FiltroEnvio,
}

impl<C: Contexto> Comando<C> for EmailEnvios {
    const NOME: &'static str = "email_envios";
    type Saida = Vec<crate::email::Envio>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::email::listar(&app.db().await?, self.filtro).await
    }
}

/// Cancela um envio que ainda está na fila.
#[derive(Debug, Deserialize, TS)]
pub struct EmailCancelar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for EmailCancelar {
    const NOME: &'static str = "email_cancelar";
    type Saida = crate::email::Envio;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::email::cancelar(&app.db().await?, self.id).await
    }
}

/// Respostas recebidas dos leads, para o engenheiro conferir a classificação.
#[derive(Debug, Deserialize, TS)]
pub struct EmailRespostas {
    /// só as deste estado (`pendente`, `confirmada`…)
    #[ts(optional = nullable)]
    pub estado: Option<String>,
}

impl<C: Contexto> Comando<C> for EmailRespostas {
    const NOME: &'static str = "email_respostas";
    type Saida = Vec<crate::email::Resposta>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::email::respostas(&app.db().await?, self.estado).await
    }
}

/// O engenheiro confirma (ou corrige) a classificação de uma resposta.
#[derive(Debug, Deserialize, TS)]
pub struct EmailRespostaConfirmar {
    /// id do registro
    pub id: i64,
    /// classificação certa da resposta (interessado, sem interesse, fora…)
    pub classificacao: crate::email::Classificacao,
}

impl<C: Contexto> Comando<C> for EmailRespostaConfirmar {
    const NOME: &'static str = "email_resposta_confirmar";
    type Saida = eng_plataforma::comando::Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::email::confirmar(&app.db().await?, self.id, self.classificacao).await?;
        Ok(eng_plataforma::comando::Feito { ok: true })
    }
}

/// O último Raio-X do lead, se houver.
#[derive(Debug, Deserialize, TS)]
pub struct RaioXLead {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for RaioXLead {
    const NOME: &'static str = "raio_x_lead";
    type Saida = Option<crate::raio_x::RaioXGravado>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::raio_x::ver_lead(&app.db().await?, self.id).await
    }
}

/// Quanto a importação das UFs vai baixar e ocupar, e se cabe no disco.
#[derive(Debug, Deserialize, TS)]
pub struct ReceitaPrevia {
    /// UFs a importar
    pub ufs: Vec<String>,
}

impl<C: Contexto> Comando<C> for ReceitaPrevia {
    const NOME: &'static str = "receita_previa";
    type Saida = receita::Previa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let cfg = app.config().await.receita;
        receita::previa(&app.db().await?, &cfg, &self.ufs).await
    }
}

/// Nomes de CNAEs e municípios (para mostrar os filtros de uma campanha).
#[derive(Debug, Deserialize, TS)]
pub struct ReceitaNomes {
    /// códigos de CNAE
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<Vec<i32>>")]
    pub cnaes: Vec<i32>,
    /// códigos de município (da Receita)
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<Vec<i32>>")]
    pub municipios: Vec<i32>,
}

impl<C: Contexto> Comando<C> for ReceitaNomes {
    const NOME: &'static str = "receita_nomes";
    type Saida = receita::NomesReceita;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        receita::nomes(&app.db().await?, &self.cnaes, &self.municipios).await
    }
}

/// Municípios das UFs importadas, pelo nome.
#[derive(Debug, Deserialize, TS)]
pub struct ReceitaMunicipios {
    /// UFs onde procurar
    pub ufs: Vec<String>,
    /// parte do nome
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<String>")]
    pub texto: String,
}

impl<C: Contexto> Comando<C> for ReceitaMunicipios {
    const NOME: &'static str = "receita_municipios";
    type Saida = Vec<receita::MunicipioReceita>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        receita::municipios(&app.db().await?, &self.ufs, &self.texto).await
    }
}

/// Os temas que o Raio-X reconhece.
#[derive(Debug, Deserialize, TS)]
pub struct RaioXTemas {}

impl<C: Contexto> Comando<C> for RaioXTemas {
    const NOME: &'static str = "raio_x_temas";
    type Saida = Vec<raio_x::TemaDisponivel>;
    async fn executar(self, _app: &C) -> Resultado<Self::Saida> {
        Ok(raio_x::temas())
    }
}
