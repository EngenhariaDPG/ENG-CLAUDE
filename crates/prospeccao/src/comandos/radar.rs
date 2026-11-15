//! Comandos do Raio-X de oportunidades (ADR 0021). Regras em [`crate::radar`].

use crate::radar::{self, Configuracao, DadosFonte, Fonte, Noticia, Resumo, Sugestao};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos de `crm` que moram neste crate.
pub struct Radar;

impl<C: Contexto> Modulo<C> for Radar {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<RadarListar>(nome);
        r.registrar::<RadarVer>(nome);
        r.registrar::<RadarAceitar>(nome);
        r.registrar::<RadarDescartar>(nome);
        r.registrar::<RadarAtualizar>(nome);
        r.registrar::<RadarNoticias>(nome);
        r.registrar::<RadarConfiguracao>(nome);
        r.registrar::<RadarFonteSalvar>(nome);
        r.registrar::<RadarFonteArquivar>(nome);
    }
}

/// Sugestões numa situação (`nova`, `aceita`, `descartada`; padrão `nova`).
#[derive(Debug, Deserialize, TS)]
pub struct RadarListar {
    /// `nova` (padrão), `aceita` ou `descartada`
    #[ts(optional = nullable)]
    pub situacao: Option<String>,
    /// máximo de linhas (padrão 100, até 500)
    #[ts(optional = nullable)]
    pub limite: Option<i64>,
}

impl<C: Contexto> Comando<C> for RadarListar {
    const NOME: &'static str = "radar_listar";
    type Saida = Vec<Sugestao>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        radar::listar(&app.db().await?, self.situacao, self.limite).await
    }
}

/// Uma sugestão.
#[derive(Debug, Deserialize, TS)]
pub struct RadarVer {
    /// id da sugestão
    pub id: i64,
}

impl<C: Contexto> Comando<C> for RadarVer {
    const NOME: &'static str = "radar_ver";
    type Saida = Sugestao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        radar::buscar(&app.db().await?, self.id).await
    }
}

/// Aceita a sugestão: vira oportunidade no funil ou tarefa na agenda.
#[derive(Debug, Deserialize, TS)]
pub struct RadarAceitar {
    /// id da sugestão
    pub id: i64,
    /// `oportunidade` ou `tarefa`
    pub acao: String,
}

impl<C: Contexto> Comando<C> for RadarAceitar {
    const NOME: &'static str = "radar_aceitar";
    type Saida = Sugestao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        radar::aceitar(&app.db().await?, self.id, &self.acao).await
    }
}

/// Descarta a sugestão; o motivo ensina o Raio-X o que não interessa.
#[derive(Debug, Deserialize, TS)]
pub struct RadarDescartar {
    /// id da sugestão
    pub id: i64,
    /// por que não interessa
    #[ts(optional = nullable)]
    pub motivo: Option<String>,
}

impl<C: Contexto> Comando<C> for RadarDescartar {
    const NOME: &'static str = "radar_descartar";
    type Saida = Sugestao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        radar::descartar(&app.db().await?, self.id, self.motivo).await
    }
}

/// Roda o Raio-X agora: coleta as notícias (se pedido), analisa e gera as sugestões.
#[derive(Debug, Deserialize, TS)]
pub struct RadarAtualizar {
    /// `false` = só analisa o que já foi coletado (padrão `true`)
    #[ts(optional = nullable)]
    pub noticias: Option<bool>,
}

impl<C: Contexto> Comando<C> for RadarAtualizar {
    const NOME: &'static str = "radar_atualizar";
    type Saida = Resumo;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let cfg = app.config().await;
        let ia = app.ia();
        radar::atualizar(&db, &cfg, Some(ia.as_ref()), self.noticias.unwrap_or(true)).await
    }
}

/// Notícias lidas, das mais novas para as mais antigas.
#[derive(Debug, Deserialize, TS)]
pub struct RadarNoticias {
    /// máximo de linhas (padrão 100)
    #[ts(optional = nullable)]
    pub limite: Option<i64>,
}

impl<C: Contexto> Comando<C> for RadarNoticias {
    const NOME: &'static str = "radar_noticias";
    type Saida = Vec<Noticia>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        radar::noticias(&app.db().await?, self.limite.unwrap_or(100)).await
    }
}

/// As buscas automáticas, as fontes cadastradas e os números da última rodada.
#[derive(Debug, Deserialize, TS)]
pub struct RadarConfiguracao {}

impl<C: Contexto> Comando<C> for RadarConfiguracao {
    const NOME: &'static str = "radar_configuracao";
    type Saida = Configuracao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        radar::configuracao(&app.db().await?).await
    }
}

/// Cadastra (sem `id`) ou edita uma fonte; devolve as fontes.
#[derive(Debug, Deserialize, TS)]
pub struct RadarFonteSalvar {
    /// fonte a editar; ausente = nova
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// nome, tipo, endereço
    pub dados: DadosFonte,
}

impl<C: Contexto> Comando<C> for RadarFonteSalvar {
    const NOME: &'static str = "radar_fonte_salvar";
    type Saida = Vec<Fonte>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        radar::fonte_salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva uma fonte; devolve as fontes.
#[derive(Debug, Deserialize, TS)]
pub struct RadarFonteArquivar {
    /// id da fonte
    pub id: i64,
}

impl<C: Contexto> Comando<C> for RadarFonteArquivar {
    const NOME: &'static str = "radar_fonte_arquivar";
    type Saida = Vec<Fonte>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        radar::fonte_arquivar(&app.db().await?, self.id).await
    }
}
