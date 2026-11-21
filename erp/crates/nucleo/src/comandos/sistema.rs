//! Comandos do núcleo do ERP (módulo Plataforma): a situação do programa, a IA local, o backup e o
//! complemento Financeiro (ligar, telas, o que cobrar); a conversa com o Eng CRM (`crm.rs`) e o Prumo
//! (`prumo.rs`) também entram neste módulo.
//! Ficam aqui porque precisam do [`App`] inteiro (banco, configuração e IA juntos).

use crate::app::{App, StatusErp};
use crate::complementos::{self, SituacaoComplemento, TelaComplemento};
use eng_erp_complemento::origem::{Origem, ResultadoSincronizacao, SituacaoOrigem};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::ia;
use eng_sistema::manutencao::{self, ArquivoBackup};
use eng_sistema::painel_ia::StatusIa;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// O módulo Plataforma no registro de comandos.
pub struct Plataforma;

impl Modulo<App> for Plataforma {
    const NOME: &'static str = "plataforma";
    fn comandos(r: &mut Registro<App>) {
        r.registrar::<SistemaStatus>(Self::NOME);
        r.registrar::<SistemaAbrir>(Self::NOME);
        r.registrar::<SistemaAbrirPasta>(Self::NOME);
        r.registrar::<IaStatus>(Self::NOME);
        r.registrar::<IaInstalar>(Self::NOME);
        r.registrar::<IaCancelar>(Self::NOME);
        r.registrar::<IaDesligar>(Self::NOME);
        r.registrar::<IaUsarDeOutro>(Self::NOME);
        r.registrar::<IaConfigurar>(Self::NOME);
        r.registrar::<BackupListar>(Self::NOME);
        r.registrar::<BackupFazer>(Self::NOME);
        r.registrar::<ComplementoStatus>(Self::NOME);
        r.registrar::<ComplementoLigar>(Self::NOME);
        r.registrar::<ComplementoTela>(Self::NOME);
        r.registrar::<FinanceiroSincronizar>(Self::NOME);
        r.registrar::<FinanceiroAFaturar>(Self::NOME);
        r.registrar::<FinanceiroSituacao>(Self::NOME);
        r.registrar::<super::crm::CrmConversar>(Self::NOME);
        r.registrar::<super::crm::CrmImportarLegado>(Self::NOME);
        r.registrar::<super::crm::CrmPreviaLegado>(Self::NOME);
        r.registrar::<super::crm::CrmEmpresa>(Self::NOME);
        r.registrar::<super::prumo::AssistentePasso>(Self::NOME);
        r.registrar::<super::prumo::AssistenteExecutar>(Self::NOME);
        r.registrar::<super::sugestoes::SugestaoItens>(Self::NOME);
        r.registrar::<super::sugestoes::SugestaoApresentacao>(Self::NOME);
        r.registrar::<super::sugestoes::SugestaoRelato>(Self::NOME);
        r.registrar::<super::sugestoes::SugestaoResumoContrato>(Self::NOME);
        r.registrar::<super::sugestoes::SugestaoNota>(Self::NOME);
        r.registrar::<super::resultado::ContratoResultado>(Self::NOME);
        r.registrar::<super::resultado_projeto::ProjetoResultado>(Self::NOME);
        r.registrar::<super::historico::AuditoriaDe>(Self::NOME);
        // a primeira abertura (fase 7, F7-R05): os mesmos comandos do Eng CRM, de `eng-sistema`
        r.registrar::<eng_sistema::comandos::sistema::PrimeiraAberturaVer>(Self::NOME);
        r.registrar::<eng_sistema::comandos::sistema::PrimeiraAberturaMarcar>(Self::NOME);
    }
}

// ---------------------------------------------------------------------------- sistema

/// A situação do programa (abertura, rodapé).
#[derive(Debug, Deserialize, TS)]
pub struct SistemaStatus {}

impl Comando<App> for SistemaStatus {
    const NOME: &'static str = "sistema_status";
    type Saida = StatusErp;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        Ok(app.status().await)
    }
}

/// Abre um link no programa padrão (WhatsApp, e-mail, navegador). Só https, http, mailto e tel.
#[derive(Debug, Deserialize, TS)]
pub struct SistemaAbrir {
    /// O endereço.
    pub url: String,
}

impl Comando<App> for SistemaAbrir {
    const NOME: &'static str = "sistema_abrir";
    type Saida = ();
    async fn executar(self, _app: &App) -> Resultado<Self::Saida> {
        eng_sistema::abrir::link(&self.url)
    }
}

/// Abre uma pasta (ou mostra um arquivo) no Explorador (a pasta dos backups, por exemplo).
#[derive(Debug, Deserialize, TS)]
pub struct SistemaAbrirPasta {
    /// Caminho completo.
    pub caminho: String,
}

impl Comando<App> for SistemaAbrirPasta {
    const NOME: &'static str = "sistema_abrir_pasta";
    type Saida = ();
    async fn executar(self, _app: &App) -> Resultado<Self::Saida> {
        eng_sistema::abrir::pasta(&self.caminho)
    }
}

// ---------------------------------------------------------------------------- IA

/// A situação da IA local (inclui os modelos que o Eng Comercial já baixou).
#[derive(Debug, Deserialize, TS)]
pub struct IaStatus {}

impl Comando<App> for IaStatus {
    const NOME: &'static str = "ia_status";
    type Saida = StatusIa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        Ok(app.painel_ia().status().await)
    }
}

/// Instala a IA em segundo plano (padrão: o recomendado para este computador). O que o Eng
/// Comercial já baixou não é baixado de novo.
#[derive(Debug, Deserialize, TS)]
pub struct IaInstalar {
    /// modelo a instalar; vazio = o recomendado
    #[ts(optional = nullable)]
    pub modelo: Option<String>,
    /// motor (cpu, vulkan, cuda); vazio = o recomendado
    #[ts(optional = nullable)]
    pub backend: Option<String>,
}

impl Comando<App> for IaInstalar {
    const NOME: &'static str = "ia_instalar";
    type Saida = StatusIa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.painel_ia()
            .instalar(self.modelo, self.backend, || {})
            .await
    }
}

/// Pede para a instalação da IA parar.
#[derive(Debug, Deserialize, TS)]
pub struct IaCancelar {}

impl Comando<App> for IaCancelar {
    const NOME: &'static str = "ia_cancelar";
    type Saida = StatusIa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.painel_ia().cancelar();
        Ok(app.painel_ia().status().await)
    }
}

/// Desliga a IA (libera a memória; ela liga de novo no próximo pedido).
#[derive(Debug, Deserialize, TS)]
pub struct IaDesligar {}

impl Comando<App> for IaDesligar {
    const NOME: &'static str = "ia_desligar";
    type Saida = StatusIa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        eng_sistema::contexto::Contexto::ia(app).desligar().await;
        Ok(app.painel_ia().status().await)
    }
}

/// Passa a usar um modelo que o Eng Comercial já baixou: aponta para o mesmo arquivo, sem baixar
/// nem copiar (ADR 0040).
#[derive(Debug, Deserialize, TS)]
pub struct IaUsarDeOutro {
    /// id do modelo (um dos `de_outros` da situação da IA)
    pub modelo: String,
}

impl Comando<App> for IaUsarDeOutro {
    const NOME: &'static str = "ia_usar_de_outro";
    type Saida = StatusIa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.painel_ia().usar_de_outro(&self.modelo).await
    }
}

/// Ajustes da IA: aproveitar o que o Eng Comercial baixou, tamanho do contexto e threads.
#[derive(Debug, Deserialize, TS)]
pub struct IaConfigurar {
    /// usar o modelo e o motor do Eng Comercial em vez de baixar de novo
    pub aproveitar_outros: bool,
    /// tamanho do contexto em tokens (1024 a 131072)
    pub contexto: u32,
    /// threads de CPU (0 = automático)
    pub threads: u32,
}

impl Comando<App> for IaConfigurar {
    const NOME: &'static str = "ia_configurar";
    type Saida = StatusIa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let mut nova = app.config().await.ia;
        nova.aproveitar_outros = self.aproveitar_outros;
        nova.contexto = self.contexto;
        nova.threads = self.threads;
        let nova = ia::conferir_config(nova)?;
        app.mudar_config(|c| c.ia = nova).await?;
        // a IA ligada continua com o contexto antigo até desligar
        eng_sistema::contexto::Contexto::ia(app).desligar().await;
        Ok(app.painel_ia().status().await)
    }
}

// ---------------------------------------------------------------------------- backup

/// Os backups guardados e onde ficam.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Backups {
    /// pasta dos backups
    pub pasta: String,
    /// arquivos, do mais novo para o mais velho
    pub arquivos: Vec<ArquivoBackup>,
    /// o backup automático diário está ligado
    pub automatico: bool,
}

/// Os backups guardados.
#[derive(Debug, Deserialize, TS)]
pub struct BackupListar {}

impl Comando<App> for BackupListar {
    const NOME: &'static str = "backup_listar";
    type Saida = Backups;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let cfg = app.config().await;
        Ok(Backups {
            pasta: manutencao::pasta_backups(&cfg).display().to_string(),
            arquivos: manutencao::listar_backups(&cfg),
            automatico: cfg.backup.automatico,
        })
    }
}

/// Faz um backup agora (banco e arquivos) e devolve a lista.
#[derive(Debug, Deserialize, TS)]
pub struct BackupFazer {}

impl Comando<App> for BackupFazer {
    const NOME: &'static str = "backup_fazer";
    type Saida = Backups;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        manutencao::fazer_backup(&app.config().await, false).await?;
        BackupListar {}.executar(app).await
    }
}

// ---------------------------------------------------------------------------- complemento Financeiro

/// A situação do complemento Financeiro (instalado, ligado, versão, por que não ligou).
#[derive(Debug, Deserialize, TS)]
pub struct ComplementoStatus {}

impl Comando<App> for ComplementoStatus {
    const NOME: &'static str = "complemento_status";
    type Saida = SituacaoComplemento;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        Ok(app.complementos().situacao().await)
    }
}

/// Procura e liga o complemento de novo (depois de instalar ou atualizar, sem fechar o ERP).
#[derive(Debug, Deserialize, TS)]
pub struct ComplementoLigar {}

impl Comando<App> for ComplementoLigar {
    const NOME: &'static str = "complemento_ligar";
    type Saida = SituacaoComplemento;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.complementos().desligar().await;
        app.ligar_complementos().await;
        Ok(app.complementos().situacao().await)
    }
}

/// As telas do complemento (conferidas contra o pacote assinado).
#[derive(Debug, Deserialize, TS)]
pub struct ComplementoTela {}

impl Comando<App> for ComplementoTela {
    const NOME: &'static str = "complemento_tela";
    type Saida = TelaComplemento;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.complementos().tela().await
    }
}

/// Manda agora ao Financeiro o que cobrar (o ERP também manda sozinho a cada 10 minutos).
#[derive(Debug, Deserialize, TS)]
pub struct FinanceiroSincronizar {}

impl Comando<App> for FinanceiroSincronizar {
    const NOME: &'static str = "financeiro_sincronizar";
    type Saida = ResultadoSincronizacao;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.complementos().sincronizar(&app.db().await?).await
    }
}

/// O que está a faturar no ERP (parcelas previstas e OS concluídas), com ou sem o complemento.
#[derive(Debug, Deserialize, TS)]
pub struct FinanceiroAFaturar {}

impl Comando<App> for FinanceiroAFaturar {
    const NOME: &'static str = "financeiro_a_faturar";
    type Saida = Vec<Origem>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let mut l = complementos::origens(&app.db().await?).await?.origens;
        l.sort_by_key(|o| o.vencimento);
        Ok(l)
    }
}

/// O que já foi recebido de cada origem (vazio sem o complemento).
#[derive(Debug, Deserialize, TS)]
pub struct FinanceiroSituacao {
    /// As chaves (`parcela:12`, `os:5`).
    pub chaves: Vec<String>,
}

impl Comando<App> for FinanceiroSituacao {
    const NOME: &'static str = "financeiro_situacao";
    type Saida = Vec<SituacaoOrigem>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        if !app.complementos().situacao().await.ligado {
            return Ok(Vec::new());
        }
        let r = app
            .complementos()
            .chamar(
                "fin_situacao_origens",
                serde_json::json!({ "chaves": self.chaves }),
            )
            .await?;
        serde_json::from_value(r).map_err(|e| eng_plataforma::erro::Erro::Regra(e.to_string()))
    }
}
