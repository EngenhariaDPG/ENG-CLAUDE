//! Comandos dos Projetos: genéricos no contexto do servidor ([`eng_sistema::contexto::Contexto`]);
//! o núcleo do ERP os registra (`eng-erp-nucleo`).

use crate::cronograma::{Calculo, Etapa};
use crate::modelo::{DadosProjeto, StatusProjeto};
use crate::repositorio::Filtro;
use crate::servico::{self, PainelProjetos, ProjetoCompleto, ResumoProjeto};
use chrono::NaiveDate;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// O módulo Projetos no registro de comandos.
pub struct ModuloProjetos;

impl<C: Contexto> Modulo<C> for ModuloProjetos {
    const NOME: &'static str = "projeto";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<ProjetoListar>(nome);
        r.registrar::<ProjetoVer>(nome);
        r.registrar::<ProjetoSalvar>(nome);
        r.registrar::<ProjetoSituacao>(nome);
        r.registrar::<ProjetoCronograma>(nome);
        r.registrar::<ProjetoCalcular>(nome);
        r.registrar::<ProjetoLinhaBase>(nome);
        r.registrar::<ProjetoArquivar>(nome);
        r.registrar::<ProjetoLigar>(nome);
        r.registrar::<ProjetoDesligar>(nome);
        r.registrar::<ProjetoDe>(nome);
        r.registrar::<ProjetoDoContrato>(nome);
        r.registrar::<ProjetoPainel>(nome);
        r.registrar::<ProjetoMapa>(nome);
    }
}

/// Texto vazio vira nada.
fn cheio(s: &Option<String>) -> Option<&str> {
    s.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

/// A lista de projetos.
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoListar {
    /// Parte do título, do código, do cliente ou do local.
    #[ts(optional = nullable)]
    pub busca: Option<String>,
    /// Uma situação.
    #[ts(optional = nullable)]
    pub status: Option<String>,
    /// Um cliente.
    #[ts(optional = nullable)]
    pub parceiro_id: Option<i64>,
    /// Só os arquivados.
    #[ts(optional = nullable)]
    pub arquivados: Option<bool>,
}

impl<C: Contexto> Comando<C> for ProjetoListar {
    const NOME: &'static str = "projeto_listar";
    type Saida = Vec<ResumoProjeto>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let f = Filtro {
            busca: cheio(&self.busca),
            status: cheio(&self.status),
            parceiro_id: self.parceiro_id,
            arquivados: self.arquivados.unwrap_or(false),
        };
        servico::listar(&app.db().await?, &f).await
    }
}

/// O projeto com o cronograma e o que pertence a ele.
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoVer {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for ProjetoVer {
    const NOME: &'static str = "projeto_ver";
    type Saida = ProjetoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::ver(&app.db().await?, self.id).await
    }
}

/// Grava a ficha (sem `id`, cria).
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoSalvar {
    /// Id; vazio = novo.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// A ficha.
    pub dados: DadosProjeto,
}

impl<C: Contexto> Comando<C> for ProjetoSalvar {
    const NOME: &'static str = "projeto_salvar";
    type Saida = ProjetoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Muda a situação (parar e cancelar pedem o motivo).
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoSituacao {
    /// Id.
    pub id: i64,
    /// Para qual.
    pub status: StatusProjeto,
    /// O motivo.
    #[ts(optional = nullable)]
    pub motivo: Option<String>,
    /// Ao concluir: quando entregou (vazio = hoje).
    #[ts(optional = nullable)]
    pub entregue_em: Option<NaiveDate>,
}

impl<C: Contexto> Comando<C> for ProjetoSituacao {
    const NOME: &'static str = "projeto_situacao";
    type Saida = ProjetoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::mudar_status(
            &app.db().await?,
            self.id,
            self.status,
            self.motivo.as_deref(),
            self.entregue_em,
        )
        .await
    }
}

/// Grava o cronograma.
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoCronograma {
    /// Id.
    pub id: i64,
    /// As etapas.
    pub etapas: Vec<Etapa>,
}

impl<C: Contexto> Comando<C> for ProjetoCronograma {
    const NOME: &'static str = "projeto_cronograma";
    type Saida = ProjetoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::salvar_cronograma(&app.db().await?, self.id, self.etapas).await
    }
}

/// A conta do cronograma sem gravar (as datas enquanto a tela edita).
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoCalcular {
    /// Id.
    pub id: i64,
    /// As etapas como estão na tela.
    pub etapas: Vec<Etapa>,
}

impl<C: Contexto> Comando<C> for ProjetoCalcular {
    const NOME: &'static str = "projeto_calcular";
    type Saida = Calculo;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::previa(&app.db().await?, self.id, self.etapas).await
    }
}

/// Guarda as datas de agora como linha de base.
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoLinhaBase {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for ProjetoLinhaBase {
    const NOME: &'static str = "projeto_linha_base";
    type Saida = ProjetoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::linha_de_base(&app.db().await?, self.id).await
    }
}

/// Arquiva (ou desarquiva, com `arquivar: false`).
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoArquivar {
    /// Id.
    pub id: i64,
    /// `true` arquiva.
    pub arquivar: bool,
}

impl<C: Contexto> Comando<C> for ProjetoArquivar {
    const NOME: &'static str = "projeto_arquivar";
    type Saida = ProjetoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::arquivar(&app.db().await?, self.id, self.arquivar).await
    }
}

/// Liga um orçamento, contrato ou OS ao projeto.
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoLigar {
    /// O projeto.
    pub id: i64,
    /// `orcamento`, `contrato` ou `os`.
    pub tipo: String,
    /// O id do item.
    pub alvo_id: i64,
}

impl<C: Contexto> Comando<C> for ProjetoLigar {
    const NOME: &'static str = "projeto_ligar";
    type Saida = ProjetoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::ligar(&app.db().await?, self.id, &self.tipo, self.alvo_id).await
    }
}

/// Desfaz a ligação feita à mão.
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoDesligar {
    /// O projeto.
    pub id: i64,
    /// `orcamento`, `contrato` ou `os`.
    pub tipo: String,
    /// O id do item.
    pub alvo_id: i64,
}

impl<C: Contexto> Comando<C> for ProjetoDesligar {
    const NOME: &'static str = "projeto_desligar";
    type Saida = ProjetoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::desligar(&app.db().await?, self.id, &self.tipo, self.alvo_id).await
    }
}

/// O projeto a que o orçamento, o contrato ou a OS pertence (vazio = nenhum).
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoDe {
    /// `orcamento`, `contrato` ou `os`.
    pub tipo: String,
    /// O id do item.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for ProjetoDe {
    const NOME: &'static str = "projeto_de";
    type Saida = Option<ResumoProjeto>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::de_item(&app.db().await?, &self.tipo, self.id).await
    }
}

/// Cria o projeto de um contrato e liga o contrato.
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoDoContrato {
    /// O contrato.
    pub contrato_id: i64,
}

impl<C: Contexto> Comando<C> for ProjetoDoContrato {
    const NOME: &'static str = "projeto_do_contrato";
    type Saida = ProjetoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::do_contrato(&app.db().await?, self.contrato_id).await
    }
}

/// Os projetos e as etapas atrasados ou perto do fim (Hoje).
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoPainel {}

impl<C: Contexto> Comando<C> for ProjetoPainel {
    const NOME: &'static str = "projeto_painel";
    type Saida = PainelProjetos;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::painel(&app.db().await?).await
    }
}

/// Os projetos no mapa (1.4), no ponto do cliente de cada um; a cor é a situação.
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoMapa {
    /// Também os concluídos e cancelados (sem isto, só os abertos).
    #[ts(optional = nullable)]
    pub todos: Option<bool>,
}

impl<C: Contexto> Comando<C> for ProjetoMapa {
    const NOME: &'static str = "projeto_mapa";
    type Saida = eng_geo::Mapa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::mapa::mapa(&app.db().await?, self.todos.unwrap_or(false)).await
    }
}
