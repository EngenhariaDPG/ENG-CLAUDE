//! Comandos do funil de vendas: oportunidades, atividades, metas, previsão e revisão comercial
//! (módulo `crm`, os que só dependem deste crate; etapa 5 da ADR 0022).

use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos de `crm` que moram neste crate.
pub struct Vendas;

impl<C: Contexto> Modulo<C> for Vendas {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<AtividadeRegistrar>(nome);
        r.registrar::<AtividadeConcluir>(nome);
        r.registrar::<AtividadeArquivar>(nome);
        r.registrar::<AtividadeListar>(nome);
        r.registrar::<OportunidadeCriar>(nome);
        r.registrar::<OportunidadeEditar>(nome);
        r.registrar::<OportunidadeMover>(nome);
        r.registrar::<OportunidadePerder>(nome);
        r.registrar::<OportunidadeReabrir>(nome);
        r.registrar::<OportunidadeArquivar>(nome);
        r.registrar::<OportunidadeVer>(nome);
        r.registrar::<OportunidadeListar>(nome);
        r.registrar::<Funil>(nome);
    }
}

/// Registra uma atividade (ligação, visita, e-mail, nota) no histórico do cliente.
#[derive(Debug, Deserialize, TS)]
pub struct AtividadeRegistrar {
    /// empresa, oportunidade, tipo, texto e data
    pub dados: crate::crm::NovaAtividade,
}

impl<C: Contexto> Comando<C> for AtividadeRegistrar {
    const NOME: &'static str = "atividade_registrar";
    type Saida = crate::crm::Atividade;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::atividade_registrar(&app.db().await?, self.dados).await
    }
}

/// Marca uma atividade agendada como feita.
#[derive(Debug, Deserialize, TS)]
pub struct AtividadeConcluir {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for AtividadeConcluir {
    const NOME: &'static str = "atividade_concluir";
    type Saida = crate::crm::Atividade;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::atividade_concluir(&app.db().await?, self.id).await
    }
}

/// Arquiva uma atividade do histórico.
#[derive(Debug, Deserialize, TS)]
pub struct AtividadeArquivar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for AtividadeArquivar {
    const NOME: &'static str = "atividade_arquivar";
    type Saida = ();
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::atividade_arquivar(&app.db().await?, self.id).await
    }
}

/// Lista as atividades conforme o filtro.
#[derive(Debug, Deserialize, TS)]
pub struct AtividadeListar {
    /// filtros da lista
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<crate::crm::FiltroAtividade>")]
    pub filtro: crate::crm::FiltroAtividade,
}

impl<C: Contexto> Comando<C> for AtividadeListar {
    const NOME: &'static str = "atividade_listar";
    type Saida = Vec<crate::crm::Atividade>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::atividade_listar(&app.db().await?, self.filtro).await
    }
}

/// Cria uma oportunidade no funil.
#[derive(Debug, Deserialize, TS)]
pub struct OportunidadeCriar {
    /// empresa, serviço, título, valor estimado e origem
    pub dados: crate::crm::DadosOportunidade,
}

impl<C: Contexto> Comando<C> for OportunidadeCriar {
    const NOME: &'static str = "oportunidade_criar";
    type Saida = crate::crm::Oportunidade;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::op_criar(&app.db().await?, self.dados).await
    }
}

/// Edita uma oportunidade.
#[derive(Debug, Deserialize, TS)]
pub struct OportunidadeEditar {
    /// id do registro
    pub id: i64,
    /// empresa, serviço, título, valor estimado e origem
    pub dados: crate::crm::DadosOportunidade,
}

impl<C: Contexto> Comando<C> for OportunidadeEditar {
    const NOME: &'static str = "oportunidade_editar";
    type Saida = crate::crm::Oportunidade;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::op_editar(&app.db().await?, self.id, self.dados).await
    }
}

/// Move a oportunidade de estágio no funil (conferindo a transição).
#[derive(Debug, Deserialize, TS)]
pub struct OportunidadeMover {
    /// id do registro
    pub id: i64,
    /// estágio de destino
    pub estagio: crate::crm::Estagio,
}

impl<C: Contexto> Comando<C> for OportunidadeMover {
    const NOME: &'static str = "oportunidade_mover";
    type Saida = crate::crm::Oportunidade;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::op_mover(&app.db().await?, self.id, self.estagio).await
    }
}

/// Marca a oportunidade como perdida, com o motivo.
#[derive(Debug, Deserialize, TS)]
pub struct OportunidadePerder {
    /// id do registro
    pub id: i64,
    /// motivo da perda
    pub motivo: crate::crm::MotivoPerda,
}

impl<C: Contexto> Comando<C> for OportunidadePerder {
    const NOME: &'static str = "oportunidade_perder";
    type Saida = crate::crm::Oportunidade;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::op_perder(&app.db().await?, self.id, self.motivo).await
    }
}

/// Reabre uma oportunidade ganha ou perdida (volta para qualificação).
#[derive(Debug, Deserialize, TS)]
pub struct OportunidadeReabrir {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for OportunidadeReabrir {
    const NOME: &'static str = "oportunidade_reabrir";
    type Saida = crate::crm::Oportunidade;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::op_reabrir(&app.db().await?, self.id).await
    }
}

/// Arquiva uma oportunidade (sai do funil; nada é apagado).
#[derive(Debug, Deserialize, TS)]
pub struct OportunidadeArquivar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for OportunidadeArquivar {
    const NOME: &'static str = "oportunidade_arquivar";
    type Saida = ();
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::op_arquivar(&app.db().await?, self.id).await
    }
}

/// Abre a oportunidade com as propostas, as atividades e as tarefas.
#[derive(Debug, Deserialize, TS)]
pub struct OportunidadeVer {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for OportunidadeVer {
    const NOME: &'static str = "oportunidade_ver";
    type Saida = crate::crm::Oportunidade;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::op_buscar(&app.db().await?, self.id).await
    }
}

/// Lista as oportunidades conforme o filtro.
#[derive(Debug, Deserialize, TS)]
pub struct OportunidadeListar {
    /// filtros da lista
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<crate::crm::FiltroOportunidade>")]
    pub filtro: crate::crm::FiltroOportunidade,
}

impl<C: Contexto> Comando<C> for OportunidadeListar {
    const NOME: &'static str = "oportunidade_listar";
    type Saida = Vec<crate::crm::Oportunidade>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::op_listar(&app.db().await?, self.filtro).await
    }
}

/// Funil: colunas abertas com todos os itens, e ganhas/perdidas dos últimos 90 dias.
#[derive(Debug, Deserialize, TS)]
pub struct Funil {}

impl<C: Contexto> Comando<C> for Funil {
    const NOME: &'static str = "funil";
    type Saida = Vec<crate::crm::ColunaFunil>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::crm::funil(&app.db().await?).await
    }
}
