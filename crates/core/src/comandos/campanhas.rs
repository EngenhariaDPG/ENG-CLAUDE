//! Comandos das campanhas de prospecção, dos leads e da fila (módulo `crm`, etapa 2 da ADR 0022).

use crate::api::{App, SituacaoFila};
use crate::progresso::Progresso;
use crate::{campanha, validacao};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

// Os comandos que só dependem do módulo moram no crate dele (etapa 5 da ADR 0022).
pub use eng_prospeccao::comandos::campanhas::*;

/// Comandos de `crm`: campanhas, leads e a fila.
pub struct Campanhas;

impl Modulo<App> for Campanhas {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<App>) {
        r.registrar::<LeadDetalhar>(Self::NOME);
        r.registrar::<CampanhaCriar>(Self::NOME);
        r.registrar::<CampanhaStatus>(Self::NOME);
        r.registrar::<CampanhaAtualizarLeads>(Self::NOME);
        r.registrar::<FilaStatus>(Self::NOME);
        r.registrar::<FilaLigar>(Self::NOME);
        r.registrar::<FilaPausar>(Self::NOME);
        r.registrar::<CampanhaValidar>(Self::NOME);
        r.registrar::<CampanhaValidarStatus>(Self::NOME);
        r.registrar::<CampanhaValidarCancelar>(Self::NOME);
        r.registrar::<LeadReprocessar>(Self::NOME);
        r.registrar::<LeadGerarMensagens>(Self::NOME);
        r.registrar::<CampanhaLote>(Self::NOME);
        r.registrar::<CampanhaExportar>(Self::NOME);
    }
}

/// Quantos leads novos entraram.
#[derive(Debug, Serialize, TS)]
pub struct LeadsNovos {
    /// leads acrescentados
    pub novos: u64,
}

/// Abre o lead com a pesquisa, os contatos, as mensagens e o histórico.
#[derive(Debug, Deserialize, TS)]
pub struct LeadDetalhar {
    /// id do registro
    pub id: i64,
}

/// A tela do lead: a ficha da campanha com a validação dos contatos junto (os campos da ficha vêm
/// no mesmo nível, como se fossem um objeto só).
#[derive(Debug, Clone, Serialize, TS)]
pub struct LeadVer {
    /// tudo o que a campanha sabe do lead
    #[serde(flatten)]
    #[ts(flatten)]
    pub ficha: campanha::FichaDoLead,
    /// validação dos contatos (Receita × site × busca × Maps)
    pub validacao: validacao::Validacao,
}

impl LeadVer {
    /// Junta a ficha e a validação do lead `id`.
    pub async fn montar(db: &crate::db::Db, id: i64) -> Resultado<Self> {
        Ok(LeadVer {
            ficha: campanha::lead_ficha(db, id).await?,
            validacao: validacao::ver(db, id).await?,
        })
    }
}

impl Comando<App> for LeadDetalhar {
    const NOME: &'static str = "lead_ver";
    type Saida = LeadVer;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        LeadVer::montar(&app.db().await?, self.id).await
    }
}

// --------------------------------------------------------------------- campanhas

/// Cria a campanha; a de piloto recebe a amostra, as metas e o prazo padrão das Configurações.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaCriar {
    /// nome, público (filtros), canal, modelos e, no piloto, a hipótese testada
    pub dados: campanha::DadosCampanha,
}

impl Comando<App> for CampanhaCriar {
    const NOME: &'static str = "campanha_criar";
    type Saida = campanha::CampanhaVer;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let mut d = self.dados;
        if d.piloto {
            let cv = app.config().await.vendas;
            d.amostra = d.amostra.or(Some(cv.amostra_piloto));
            d.meta_resposta_pct = d.meta_resposta_pct.or(Some(cv.meta_resposta_pct));
            d.meta_propostas = d.meta_propostas.or(Some(cv.meta_propostas));
            d.prazo = d.prazo.or(Some(
                crate::db::hoje() + chrono::Duration::days(cv.prazo_piloto_dias),
            ));
        }
        let c = campanha::criar(&app.db().await?, d).await?;
        app.fila().cutucar();
        Ok(c)
    }
}

/// Muda o status da campanha (ativa, pausada, encerrada) e acorda a fila.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaStatus {
    /// id da campanha
    pub id: i64,
    /// novo status
    pub status: campanha::StatusCampanha,
}

impl Comando<App> for CampanhaStatus {
    const NOME: &'static str = "campanha_status";
    type Saida = campanha::CampanhaVer;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let r = campanha::mudar_status(&app.db().await?, self.id, self.status).await?;
        app.fila().cutucar();
        Ok(r)
    }
}

/// Acrescenta à campanha as empresas novas que caem no público (base da Receita atualizada).
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaAtualizarLeads {
    /// id da campanha
    pub id: i64,
}

impl Comando<App> for CampanhaAtualizarLeads {
    const NOME: &'static str = "campanha_atualizar_leads";
    type Saida = LeadsNovos;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let novos = campanha::atualizar_leads(&app.db().await?, self.id).await?;
        app.fila().cutucar();
        Ok(LeadsNovos { novos })
    }
}

// -------------------------------------------------------------------------- fila

/// O que a fila de campanhas está fazendo e quantos leads esperam.
#[derive(Debug, Deserialize, TS)]
pub struct FilaStatus {}

impl Comando<App> for FilaStatus {
    const NOME: &'static str = "fila_status";
    type Saida = SituacaoFila;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.fila_status().await
    }
}

/// Liga a fila de campanhas neste processo (se o banco estiver conectado).
#[derive(Debug, Deserialize, TS)]
pub struct FilaLigar {}

impl Comando<App> for FilaLigar {
    const NOME: &'static str = "fila_ligar";
    type Saida = crate::fila::EstadoFila;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.ligar_fila().await;
        app.fila().cutucar();
        Ok(app.fila().ver())
    }
}

/// Pausa ou retoma a fila das campanhas (na tela da campanha e no quadro "O que está ligado").
#[derive(Debug, Deserialize, TS)]
pub struct FilaPausar {
    /// `true` pausa; `false` retoma.
    pub pausada: bool,
}

impl Comando<App> for FilaPausar {
    const NOME: &'static str = "fila_pausar";
    type Saida = crate::fila::EstadoFila;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.pausar_fila(self.pausada).await?;
        Ok(app.fila().ver())
    }
}

/// Começa a validar os contatos dos leads da campanha em segundo plano.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaValidar {
    /// id da campanha
    pub id: i64,
    /// `true` valida de novo os já validados
    #[ts(optional = nullable)]
    pub todos: Option<bool>,
    /// consultar o Maps (padrão: o das Configurações)
    #[ts(optional = nullable)]
    pub maps: Option<bool>,
    /// só os leads deste filtro (o lote escolhido na tela); vazio = a campanha toda
    #[ts(optional = nullable)]
    pub filtro: Option<campanha::FiltroLead>,
}

impl Comando<App> for CampanhaValidar {
    const NOME: &'static str = "campanha_validar";
    type Saida = Progresso;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let ids = match self.filtro {
            Some(mut f) => {
                f.campanha_id = Some(self.id);
                Some(campanha::ids_do_lote(&app.db().await?, &f).await?)
            }
            None => None,
        };
        app.campanha_validar(self.id, self.todos.unwrap_or(false), self.maps, ids)
            .await
    }
}

/// A validação de campanha em andamento (ou a última).
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaValidarStatus {}

impl Comando<App> for CampanhaValidarStatus {
    const NOME: &'static str = "campanha_validar_status";
    type Saida = Progresso;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        Ok(app.validacao_tarefa().ver())
    }
}

/// Pede para a validação de campanha parar.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaValidarCancelar {}

impl Comando<App> for CampanhaValidarCancelar {
    const NOME: &'static str = "campanha_validar_cancelar";
    type Saida = Progresso;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.validacao_tarefa().pedir_cancelamento();
        Ok(app.validacao_tarefa().ver())
    }
}

// ------------------------------------------------------------------------- leads

/// Manda o lead pesquisar de novo (volta para a fila).
#[derive(Debug, Deserialize, TS)]
pub struct LeadReprocessar {
    /// id do lead
    pub id: i64,
}

impl Comando<App> for LeadReprocessar {
    const NOME: &'static str = "lead_reprocessar";
    type Saida = campanha::Lead;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let l = campanha::lead_reprocessar(&app.db().await?, self.id).await?;
        app.fila().cutucar();
        Ok(l)
    }
}

/// Pede à fila as mensagens do lead (com a pesquisa que já tem).
#[derive(Debug, Deserialize, TS)]
pub struct LeadGerarMensagens {
    /// id do lead
    pub id: i64,
}

impl Comando<App> for LeadGerarMensagens {
    const NOME: &'static str = "lead_gerar_mensagens";
    type Saida = campanha::Lead;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let l = campanha::lead_pedir_mensagens(&app.db().await?, self.id).await?;
        app.fila().cutucar();
        Ok(l)
    }
}

/// Faz a mesma ação em um grupo de leads da campanha (a seleção ou todos os do filtro).
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaLote {
    /// id da campanha
    pub id: i64,
    /// quais leads (a seleção vai em `ids`; sem `ids`, todos os que casam com o filtro)
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<campanha::FiltroLead>")]
    pub filtro: campanha::FiltroLead,
    /// a ação e o que ela precisa
    pub dados: campanha::DadosLote,
}

impl Comando<App> for CampanhaLote {
    const NOME: &'static str = "campanha_lote";
    type Saida = campanha::ResultadoDoLote;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let mut f = self.filtro;
        f.campanha_id = Some(self.id);
        let r = campanha::executar_lote(&app.db().await?, f, self.dados).await?;
        if r.usa_a_fila && r.feitos > 0 {
            app.ligar_fila().await;
            app.fila().cutucar();
        }
        Ok(r)
    }
}

/// Onde ficou a lista exportada.
#[derive(Debug, Serialize, TS)]
pub struct ListaExportada {
    /// caminho completo do arquivo
    pub arquivo: String,
    /// leads na lista
    pub linhas: usize,
}

/// Exporta os leads do filtro em CSV (abre no Excel) na pasta "Exportações" dos arquivos do Eng.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaExportar {
    /// id da campanha
    pub id: i64,
    /// quais leads (a seleção vai em `ids`)
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<campanha::FiltroLead>")]
    pub filtro: campanha::FiltroLead,
}

impl Comando<App> for CampanhaExportar {
    const NOME: &'static str = "campanha_exportar";
    type Saida = ListaExportada;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let c = campanha::buscar(&db, self.id).await?;
        let mut f = self.filtro;
        f.campanha_id = Some(self.id);
        let (bytes, linhas) = campanha::exportar_csv(&db, &f).await?;
        let pasta = app.config().await.pasta_arquivos().join("Exportações");
        std::fs::create_dir_all(&pasta)?;
        let arquivo = pasta.join(format!(
            "leads-{}-{}.csv",
            c.codigo,
            chrono::Local::now().format("%Y%m%d-%H%M%S")
        ));
        std::fs::write(&arquivo, bytes)?;
        Ok(ListaExportada {
            arquivo: arquivo.display().to_string(),
            linhas,
        })
    }
}
