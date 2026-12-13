//! Comandos da prospecção que dependem do [`App`](crate::api::App): base da Receita, validação de
//! contatos, e-mail, Raio-X e o mapa de mercado com a IA (módulo `crm`, etapa 2 da ADR 0022).

use crate::api::{
    App, RaioXDaEmpresa, StatusBasesPublicas, StatusEmail, StatusReceita, StatusValidacao,
};
use crate::progresso::Progresso;
use crate::{email, raio_x, validacao};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

// Os comandos que só dependem do módulo moram no crate dele (etapa 5 da ADR 0022).
pub use eng_prospeccao::comandos::prospeccao::*;

/// Comandos de `crm`.
pub struct Prospeccao;

impl Modulo<App> for Prospeccao {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<App>) {
        r.registrar::<MercadoSugerir>(Self::NOME);
        r.registrar::<MercadoSugerirStatus>(Self::NOME);
        r.registrar::<MercadoSugerirCancelar>(Self::NOME);
        r.registrar::<EmailStatus>(Self::NOME);
        r.registrar::<EmailEnfileirarLead>(Self::NOME);
        r.registrar::<EmailEnfileirarCampanha>(Self::NOME);
        r.registrar::<EmailEnviar>(Self::NOME);
        r.registrar::<EmailReenviar>(Self::NOME);
        r.registrar::<EmailLerAgora>(Self::NOME);
        r.registrar::<EmailTestar>(Self::NOME);
        r.registrar::<ReceitaStatus>(Self::NOME);
        r.registrar::<ReceitaImportar>(Self::NOME);
        r.registrar::<ReceitaCancelar>(Self::NOME);
        r.registrar::<ReceitaRemover>(Self::NOME);
        r.registrar::<BasesStatus>(Self::NOME);
        r.registrar::<EditalBuscar>(Self::NOME);
        r.registrar::<EditalBusca>(Self::NOME);
        r.registrar::<BasesImportar>(Self::NOME);
        r.registrar::<BasesCancelar>(Self::NOME);
        r.registrar::<BasesSancoes>(Self::NOME);
        r.registrar::<RedesEntrar>(Self::NOME);
        r.registrar::<ValidacaoStatus>(Self::NOME);
        r.registrar::<ValidacaoTestarMaps>(Self::NOME);
        r.registrar::<ValidacaoTestarTransparencia>(Self::NOME);
        r.registrar::<RaioXLeadGerar>(Self::NOME);
        r.registrar::<RaioXEmpresa>(Self::NOME);
        r.registrar::<RaioXEmpresaGerar>(Self::NOME);
    }
}

/// Quantas empresas saíram da base local.
#[derive(Debug, Serialize, TS)]
pub struct Removidos {
    /// estabelecimentos removidos
    pub removidos: u64,
}

// ------------------------------------------------------------------- mercado (IA)

/// Começa o mapa de mercado com a IA (hipóteses, segmentos e motivos) em segundo plano.
#[derive(Debug, Deserialize, TS)]
pub struct MercadoSugerir {
    /// serviços do catálogo a considerar; vazio = todos
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<Vec<i64>>")]
    pub servicos: Vec<i64>,
}

impl Comando<App> for MercadoSugerir {
    const NOME: &'static str = "mercado_sugerir";
    type Saida = Progresso;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.mercado_sugerir(self.servicos).await
    }
}

/// O mapa de mercado com a IA em andamento (ou o último).
#[derive(Debug, Deserialize, TS)]
pub struct MercadoSugerirStatus {}

impl Comando<App> for MercadoSugerirStatus {
    const NOME: &'static str = "mercado_sugerir_status";
    type Saida = Progresso;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        Ok(app.mercado_tarefa().ver())
    }
}

/// Pede para o mapa de mercado parar.
#[derive(Debug, Deserialize, TS)]
pub struct MercadoSugerirCancelar {}

impl Comando<App> for MercadoSugerirCancelar {
    const NOME: &'static str = "mercado_sugerir_cancelar";
    type Saida = Progresso;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.mercado_tarefa().pedir_cancelamento();
        Ok(app.mercado_tarefa().ver())
    }
}

// ------------------------------------------------------------------------ e-mail

/// Situação do e-mail: configuração (sem a senha), fila de envios e o correio.
#[derive(Debug, Deserialize, TS)]
pub struct EmailStatus {}

impl Comando<App> for EmailStatus {
    const NOME: &'static str = "email_status";
    type Saida = StatusEmail;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.email_status().await
    }
}

/// Põe na fila o e-mail de primeiro contato do lead (com a mensagem aprovada).
#[derive(Debug, Deserialize, TS)]
pub struct EmailEnfileirarLead {
    /// id do lead
    pub id: i64,
}

impl Comando<App> for EmailEnfileirarLead {
    const NOME: &'static str = "email_enfileirar_lead";
    type Saida = email::Envio;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let cfg = app.config().await.email;
        let e = email::enfileirar_lead(&app.db().await?, &cfg, self.id).await?;
        app.acordar_correio();
        Ok(e)
    }
}

/// Põe na fila os e-mails de todos os leads aprovados da campanha (validando antes).
#[derive(Debug, Deserialize, TS)]
pub struct EmailEnfileirarCampanha {
    /// id da campanha
    pub id: i64,
}

impl Comando<App> for EmailEnfileirarCampanha {
    const NOME: &'static str = "email_enfileirar_campanha";
    type Saida = email::ResultadoLote;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.email_enfileirar_campanha(self.id).await
    }
}

/// Põe um e-mail avulso na fila de envios.
#[derive(Debug, Deserialize, TS)]
pub struct EmailEnviar {
    /// destinatário, assunto, texto e o registro ligado
    pub dados: email::NovoEnvio,
}

impl Comando<App> for EmailEnviar {
    const NOME: &'static str = "email_enviar";
    type Saida = email::Envio;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let cfg = app.config().await.email;
        let e = email::enfileirar(&app.db().await?, &cfg, self.dados).await?;
        app.acordar_correio();
        Ok(e)
    }
}

/// Volta para a fila um envio que deu erro (e tira a pausa do correio).
#[derive(Debug, Deserialize, TS)]
pub struct EmailReenviar {
    /// id do envio
    pub id: i64,
}

impl Comando<App> for EmailReenviar {
    const NOME: &'static str = "email_reenviar";
    type Saida = email::Envio;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let e = email::reenviar(&app.db().await?, self.id).await?;
        app.retomar_correio();
        Ok(e)
    }
}

/// Lê a caixa de entrada agora e registra as respostas dos leads.
#[derive(Debug, Deserialize, TS)]
pub struct EmailLerAgora {}

impl Comando<App> for EmailLerAgora {
    const NOME: &'static str = "email_ler_agora";
    type Saida = email::ResultadoLeitura;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.email_ler_agora().await
    }
}

/// Testa o envio e a leitura da conta de e-mail (a do formulário ou a salva).
#[derive(Debug, Deserialize, TS)]
pub struct EmailTestar {
    /// configuração ainda não salva (senha vazia = a salva)
    #[ts(optional = nullable)]
    pub email: Option<crate::config::ConfigEmail>,
}

impl Comando<App> for EmailTestar {
    const NOME: &'static str = "email_testar";
    type Saida = email::TesteEmail;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.email_testar(self.email).await
    }
}

// ----------------------------------------------------------------------- Receita

/// Base da Receita importada, espaço em disco e a importação em andamento.
#[derive(Debug, Deserialize, TS)]
pub struct ReceitaStatus {}

impl Comando<App> for ReceitaStatus {
    const NOME: &'static str = "receita_status";
    type Saida = StatusReceita;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.receita_status().await
    }
}

/// Começa a importar as UFs da base da Receita em segundo plano.
#[derive(Debug, Deserialize, TS)]
pub struct ReceitaImportar {
    /// UFs a importar
    pub ufs: Vec<String>,
}

impl Comando<App> for ReceitaImportar {
    const NOME: &'static str = "receita_importar";
    type Saida = StatusReceita;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.receita_importar(self.ufs).await?;
        app.receita_status().await
    }
}

/// Pede para a importação da Receita parar.
#[derive(Debug, Deserialize, TS)]
pub struct ReceitaCancelar {}

impl Comando<App> for ReceitaCancelar {
    const NOME: &'static str = "receita_cancelar";
    type Saida = StatusReceita;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.receita_cancelar();
        app.receita_status().await
    }
}

/// Tira uma UF da base local da Receita.
#[derive(Debug, Deserialize, TS)]
pub struct ReceitaRemover {
    /// UF a tirar
    pub uf: String,
}

impl Comando<App> for ReceitaRemover {
    const NOME: &'static str = "receita_remover";
    type Saida = Removidos;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let removidos = app.receita_remover(&self.uf).await?;
        Ok(Removidos { removidos })
    }
}

// ---------------------------------------------------------------- bases públicas

/// As bases públicas em lote do dossiê (PGFN, SIF, Semad) e a importação em andamento.
#[derive(Debug, Deserialize, TS)]
pub struct BasesStatus {}

impl Comando<App> for BasesStatus {
    const NOME: &'static str = "bases_status";
    type Saida = StatusBasesPublicas;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.bases_status().await
    }
}

/// [F10-R01] As sanções em vigor da empresa no CEIS e no CNEP (o aviso em vermelho da ficha). Vazio quando a base
/// não foi importada ou a empresa não tem sanção.
#[derive(Debug, Deserialize, TS)]
pub struct BasesSancoes {
    /// O CNPJ da empresa (com ou sem a máscara).
    pub cnpj: String,
}

impl Comando<App> for BasesSancoes {
    const NOME: &'static str = "bases_sancoes";
    type Saida = Vec<String>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let cnpj = eng_plataforma::texto::so_digitos(&self.cnpj);
        if cnpj.len() != 14 {
            return Ok(vec![]);
        }
        crate::dossie::bases::sancoes::em_vigor_do_cnpj(&app.db().await?, &cnpj).await
    }
}

/// Começa a importar as bases públicas pedidas em segundo plano.
#[derive(Debug, Deserialize, TS)]
pub struct BasesImportar {
    /// bases a importar ("pgfn", "sif", "semad")
    pub fontes: Vec<String>,
    /// incluir a dívida não previdenciária da PGFN (1,4 GB de download)
    #[serde(default)]
    pub nao_previdenciaria: bool,
}

impl Comando<App> for BasesImportar {
    const NOME: &'static str = "bases_importar";
    type Saida = StatusBasesPublicas;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.bases_importar(self.fontes, self.nao_previdenciaria)
            .await?;
        app.bases_status().await
    }
}

/// Pede para a importação das bases parar.
#[derive(Debug, Deserialize, TS)]
pub struct BasesCancelar {}

impl Comando<App> for BasesCancelar {
    const NOME: &'static str = "bases_cancelar";
    type Saida = StatusBasesPublicas;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.bases_cancelar();
        app.bases_status().await
    }
}

/// Abre o Edge/Chrome com janela no perfil das redes (Instagram e Facebook) para você entrar com
/// a conta do escritório; o Raio-X lê as redes com esse login.
#[derive(Debug, Deserialize, TS)]
pub struct RedesEntrar {}

impl Comando<App> for RedesEntrar {
    const NOME: &'static str = "redes_entrar";
    type Saida = super::Feito;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.redes_entrar().await?;
        Ok(super::Feito { ok: true })
    }
}

/// Uso do Maps no mês e a validação de campanha em andamento.
#[derive(Debug, Deserialize, TS)]
pub struct ValidacaoStatus {}

impl Comando<App> for ValidacaoStatus {
    const NOME: &'static str = "validacao_status";
    type Saida = StatusValidacao;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.validacao_status().await
    }
}

/// Testa a chave do Google Maps com uma consulta (conta no limite do mês).
#[derive(Debug, Deserialize, TS)]
pub struct ValidacaoTestarMaps {
    /// chave ainda não salva; vazio usa a salva
    #[ts(optional = nullable)]
    pub chave: Option<String>,
    /// o que procurar; vazio procura o próprio escritório
    #[ts(optional = nullable)]
    pub consulta: Option<String>,
}

impl Comando<App> for ValidacaoTestarMaps {
    const NOME: &'static str = "validacao_testar_maps";
    type Saida = validacao::TesteMaps;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.validacao_testar_maps(self.chave, self.consulta).await
    }
}

/// Testa a chave do Portal da Transparência (fase 24, F24-R01): a informada ou a salva.
#[derive(Debug, Deserialize, TS)]
pub struct ValidacaoTestarTransparencia {
    /// chave ainda não salva; vazio usa a salva
    #[ts(optional = nullable)]
    pub chave: Option<String>,
}

impl Comando<App> for ValidacaoTestarTransparencia {
    const NOME: &'static str = "validacao_testar_transparencia";
    type Saida = String;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let salva = app.config().await.validacao.transparencia_chave;
        let chave = self.chave.filter(|k| !k.trim().is_empty()).unwrap_or(salva);
        if chave.trim().is_empty() {
            return Err(eng_plataforma::erro::Erro::Regra(
                "Cole a chave do Portal da Transparência".into(),
            ));
        }
        eng_prospeccao::dossie::publicas::testar_transparencia(&chave).await
    }
}

// ------------------------------------------------------------------------ Raio-X

/// Gera agora o Raio-X do lead (com a IA, se pedido) e o devolve.
#[derive(Debug, Deserialize, TS)]
pub struct RaioXLeadGerar {
    /// id do lead
    pub id: i64,
    /// usar a IA local (padrão `true`)
    #[ts(optional = nullable)]
    pub ia: Option<bool>,
}

impl Comando<App> for RaioXLeadGerar {
    const NOME: &'static str = "raio_x_lead_gerar";
    type Saida = Option<raio_x::RaioXGravado>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.raio_x_lead_gerar(self.id, self.ia.unwrap_or(true))
            .await
    }
}

/// O último Raio-X da empresa e a geração em andamento.
#[derive(Debug, Deserialize, TS)]
pub struct RaioXEmpresa {
    /// id da empresa
    pub id: i64,
}

impl Comando<App> for RaioXEmpresa {
    const NOME: &'static str = "raio_x_empresa";
    type Saida = RaioXDaEmpresa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.raio_x_empresa(self.id).await
    }
}

/// Começa a gerar o Raio-X da empresa em segundo plano.
#[derive(Debug, Deserialize, TS)]
pub struct RaioXEmpresaGerar {
    /// id da empresa
    pub id: i64,
    /// usar a IA local (padrão `true`)
    #[ts(optional = nullable)]
    pub ia: Option<bool>,
    /// pesquisar na web (padrão `true`, se ligado nas Configurações)
    #[ts(optional = nullable)]
    pub pesquisar: Option<bool>,
}

impl Comando<App> for RaioXEmpresaGerar {
    const NOME: &'static str = "raio_x_empresa_gerar";
    type Saida = RaioXDaEmpresa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.raio_x_empresa_gerar(
            self.id,
            self.ia.unwrap_or(true),
            self.pesquisar.unwrap_or(true),
        )
        .await
    }
}

/// Começa a buscar os editais abertos no PNCP em segundo plano.
#[derive(Debug, Deserialize, TS)]
pub struct EditalBuscar {}

impl Comando<App> for EditalBuscar {
    const NOME: &'static str = "edital_buscar";
    type Saida = crate::progresso::Progresso;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.editais_buscar().await
    }
}

/// A busca de editais em andamento (ou a última); `cancelar` pede para parar.
#[derive(Debug, Deserialize, TS)]
pub struct EditalBusca {
    /// pede para parar
    #[serde(default)]
    pub cancelar: bool,
}

impl Comando<App> for EditalBusca {
    const NOME: &'static str = "edital_busca";
    type Saida = crate::progresso::Progresso;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        Ok(app.editais_tarefa(self.cancelar))
    }
}
