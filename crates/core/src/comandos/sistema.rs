//! Comandos do módulo `plataforma` (etapa 2 da ADR 0022).

use super::Feito;
use crate::api::{
    App, ArquivoGerado, Backups, DadosPreferencias, InstalacaoIniciada, SituacaoSupervisor,
    StatusAtualizacao, StatusIa, StatusSistema,
};
use crate::config::{ConfigConexao, Preferencias};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use serde::Deserialize;
use ts_rs::TS;

// Os comandos que só dependem do módulo moram no crate dele (etapa 5 da ADR 0022).
pub use eng_assistente::comandos::sistema::*;
pub use eng_prospeccao::comandos::sistema::*;
pub use eng_sistema::comandos::sistema::*;

/// Comandos de `plataforma`.
pub struct Sistema;

impl Modulo<App> for Sistema {
    const NOME: &'static str = "plataforma";
    fn comandos(r: &mut Registro<App>) {
        r.registrar::<UsoResponder>(Self::NOME);
        r.registrar::<SistemaStatus>(Self::NOME);
        r.registrar::<SistemaIniciar>(Self::NOME);
        r.registrar::<SistemaConfigurar>(Self::NOME);
        r.registrar::<SistemaAbrir>(Self::NOME);
        r.registrar::<SistemaAbrirPasta>(Self::NOME);
        r.registrar::<SistemaPreferencias>(Self::NOME);
        r.registrar::<SistemaPreferenciasSalvar>(Self::NOME);
        r.registrar::<SistemaSupervisor>(Self::NOME);
        r.registrar::<SistemaLigado>(Self::NOME);
        r.registrar::<IntegracaoVer>(Self::NOME);
        r.registrar::<IntegracaoSalvar>(Self::NOME);
        r.registrar::<IntegracaoNovaChave>(Self::NOME);
        r.registrar::<IntegracaoRefazer>(Self::NOME);
        r.registrar::<IntegracaoOrcar>(Self::NOME);
        r.registrar::<SistemaBackups>(Self::NOME);
        r.registrar::<SistemaBackup>(Self::NOME);
        r.registrar::<SistemaDiagnostico>(Self::NOME);
        r.registrar::<SistemaRelatorio>(Self::NOME);
        r.registrar::<SistemaRelatorioGerar>(Self::NOME);
        r.registrar::<AtualizacaoStatus>(Self::NOME);
        r.registrar::<AtualizacaoVerificar>(Self::NOME);
        r.registrar::<AtualizacaoBaixar>(Self::NOME);
        r.registrar::<AtualizacaoInstalar>(Self::NOME);
        r.registrar::<IaStatus>(Self::NOME);
        r.registrar::<IaInstalar>(Self::NOME);
        r.registrar::<IaCancelar>(Self::NOME);
        r.registrar::<IaUsarDeOutro>(Self::NOME);
        r.registrar::<IaDesligar>(Self::NOME);
        r.registrar::<IaHfBuscar>(Self::NOME);
        r.registrar::<IaHfArquivos>(Self::NOME);
        r.registrar::<IaHfAdicionar>(Self::NOME);
        r.registrar::<AssistenteExecutar>(Self::NOME);
    }
}

/// Grava a resposta do questionário semanal de uso (horas fora da engenharia, horas de engenharia e a maior dor).
#[derive(Debug, Deserialize, TS)]
pub struct UsoResponder {
    /// horas da semana, maior dor e a data da resposta
    pub dados: crate::manutencao::DadosUso,
}

impl Comando<App> for UsoResponder {
    const NOME: &'static str = "uso_responder";
    type Saida = crate::manutencao::RespostaUso;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let r = crate::manutencao::uso_responder(&db, self.dados).await?;
        // a tarefa "questionário da semana" se resolve com a resposta
        crate::varredura::fechar_resolvidas(&db).await?;
        Ok(r)
    }
}

/// Situação do Eng: versão, banco, pasta dos arquivos e disco.
#[derive(Debug, Deserialize, TS)]
pub struct SistemaStatus {}

impl Comando<App> for SistemaStatus {
    const NOME: &'static str = "sistema_status";
    type Saida = StatusSistema;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.status().await
    }
}

/// Liga o banco (de novo) e devolve a situação.
#[derive(Debug, Deserialize, TS)]
pub struct SistemaIniciar {}

impl Comando<App> for SistemaIniciar {
    const NOME: &'static str = "sistema_iniciar";
    type Saida = StatusSistema;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.iniciar().await;
        app.status().await
    }
}

/// Liga o Eng a um PostgreSQL próprio.
#[derive(Debug, Deserialize, TS)]
pub struct SistemaConfigurar {
    /// servidor, porta, usuário, senha e banco (senha vazia mantém a salva)
    pub conexao: ConfigConexao,
    /// pasta dos arquivos do Eng; vazio mantém a atual
    #[ts(optional = nullable)]
    pub pasta_arquivos: Option<String>,
}

impl Comando<App> for SistemaConfigurar {
    const NOME: &'static str = "sistema_configurar";
    type Saida = StatusSistema;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.configurar(self.conexao, self.pasta_arquivos).await
    }
}

/// Abre um link no programa padrão (navegador, WhatsApp, e-mail).
#[derive(Debug, Deserialize, TS)]
pub struct SistemaAbrir {
    /// endereço (https:, mailto:, tel:…)
    pub url: String,
}

impl Comando<App> for SistemaAbrir {
    const NOME: &'static str = "sistema_abrir";
    type Saida = Feito;
    async fn executar(self, _app: &App) -> Resultado<Self::Saida> {
        crate::api::abrir_externo(&self.url)?;
        Ok(Feito { ok: true })
    }
}

/// Abre uma pasta (ou mostra um arquivo) no Explorador.
#[derive(Debug, Deserialize, TS)]
pub struct SistemaAbrirPasta {
    /// caminho completo
    pub caminho: String,
}

impl Comando<App> for SistemaAbrirPasta {
    const NOME: &'static str = "sistema_abrir_pasta";
    type Saida = Feito;
    async fn executar(self, _app: &App) -> Resultado<Self::Saida> {
        crate::api::abrir_pasta(&self.caminho)?;
        Ok(Feito { ok: true })
    }
}

/// As preferências (Configurações), sem a senha do e-mail nem a chave do Google.
#[derive(Debug, Deserialize, TS)]
pub struct SistemaPreferencias {}

impl Comando<App> for SistemaPreferencias {
    const NOME: &'static str = "sistema_preferencias";
    type Saida = Preferencias;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        Ok(app.preferencias().await)
    }
}

/// Confere e grava as preferências mudadas.
#[derive(Debug, Deserialize, TS)]
pub struct SistemaPreferenciasSalvar {
    /// as partes mudadas (as que não vierem ficam como estão)
    #[serde(flatten)]
    #[ts(flatten)]
    pub dados: DadosPreferencias,
}

impl Comando<App> for SistemaPreferenciasSalvar {
    const NOME: &'static str = "sistema_preferencias_salvar";
    type Saida = Preferencias;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.salvar_preferencias(self.dados).await
    }
}

/// Situação de cada peça do Eng (banco, fila, IA, navegador, backup, agenda, Receita).
#[derive(Debug, Deserialize, TS)]
pub struct SistemaSupervisor {}

impl Comando<App> for SistemaSupervisor {
    const NOME: &'static str = "sistema_supervisor";
    type Saida = SituacaoSupervisor;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.supervisor_status().await
    }
}

/// O que está ligado: cada função que depende de algo de fora, a situação, o que se perde sem
/// ela e onde ligar (Configurações → O que está ligado).
#[derive(Debug, Deserialize, TS)]
pub struct SistemaLigado {}

impl Comando<App> for SistemaLigado {
    const NOME: &'static str = "sistema_ligado";
    type Saida = Vec<crate::api::FuncaoLigada>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.funcoes_ligadas().await
    }
}

/// A integração com o Eng ERP: a porta, a chave, os endereços e os avisos (ADR 0039).
#[derive(Debug, Deserialize, TS)]
pub struct IntegracaoVer {}

impl Comando<App> for IntegracaoVer {
    const NOME: &'static str = "integracao_ver";
    type Saida = crate::api::IntegracaoTela;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.integracao_tela().await
    }
}

/// Liga ou desliga a porta de integração (ao ligar sem chave, gera uma).
#[derive(Debug, Deserialize, TS)]
pub struct IntegracaoSalvar {
    /// porta aberta
    pub ativo: bool,
    /// porta TCP (1024 a 65535)
    pub porta: u16,
    /// aceita o ERP de outro computador da rede
    pub na_rede: bool,
}

impl Comando<App> for IntegracaoSalvar {
    const NOME: &'static str = "integracao_salvar";
    type Saida = crate::api::IntegracaoTela;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.integracao_salvar(self.ativo, self.porta, self.na_rede)
            .await
    }
}

/// Gera uma chave nova para o ERP (a antiga deixa de valer).
#[derive(Debug, Deserialize, TS)]
pub struct IntegracaoNovaChave {}

impl Comando<App> for IntegracaoNovaChave {
    const NOME: &'static str = "integracao_nova_chave";
    type Saida = crate::api::IntegracaoTela;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.integracao_nova_chave().await
    }
}

/// Aplica de novo um aviso do ERP que ficou com erro.
#[derive(Debug, Deserialize, TS)]
pub struct IntegracaoRefazer {
    /// id do aviso (na lista da tela)
    pub id: i64,
}

impl Comando<App> for IntegracaoRefazer {
    const NOME: &'static str = "integracao_refazer";
    type Saida = eng_crm::integracao::AvisoRecebido;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        eng_crm::integracao::entrada::refazer(&app.db().await?, self.id).await
    }
}

/// "Orçar no ERP" (2.38): pede ao Eng ERP um orçamento para a oportunidade aberta. Precisa da porta
/// de integração ligada (o ERP busca o pedido na próxima conversa).
#[derive(Debug, Deserialize, TS)]
pub struct IntegracaoOrcar {
    /// a oportunidade
    pub oportunidade_id: i64,
}

impl Comando<App> for IntegracaoOrcar {
    const NOME: &'static str = "integracao_orcar";
    type Saida = ();
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        if !app.integracao_tela().await?.config.ativo {
            return Err(eng_plataforma::erro::Erro::Regra(
                "Ligue a integração com o Eng ERP em Configurações antes de orçar por lá".into(),
            ));
        }
        eng_crm::integracao::pedir_orcamento(&app.db().await?, self.oportunidade_id).await
    }
}

/// Pasta, arquivos e configuração dos backups.
#[derive(Debug, Deserialize, TS)]
pub struct SistemaBackups {}

impl Comando<App> for SistemaBackups {
    const NOME: &'static str = "sistema_backups";
    type Saida = Backups;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        Ok(app.backups().await)
    }
}

/// Faz um backup agora.
#[derive(Debug, Deserialize, TS)]
pub struct SistemaBackup {}

impl Comando<App> for SistemaBackup {
    const NOME: &'static str = "sistema_backup";
    type Saida = ArquivoGerado;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let arq = app.backup().await?;
        Ok(ArquivoGerado {
            arquivo: arq.display().to_string(),
        })
    }
}

/// Gera o arquivo de diagnóstico para mandar ao suporte.
#[derive(Debug, Deserialize, TS)]
pub struct SistemaDiagnostico {}

impl Comando<App> for SistemaDiagnostico {
    const NOME: &'static str = "sistema_diagnostico";
    type Saida = ArquivoGerado;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.diagnostico().await
    }
}

/// [F26-R01] O último relatório de funcionamento e a geração em andamento.
#[derive(Debug, Deserialize, TS)]
pub struct SistemaRelatorio {}

impl Comando<App> for SistemaRelatorio {
    const NOME: &'static str = "sistema_relatorio";
    type Saida = crate::relatorio::SituacaoRelatorio;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        Ok(app.relatorio_ver())
    }
}

/// [F26-R01] Gera o relatório de funcionamento em segundo plano. `ao_vivo` testa as fontes na internet agora
/// (F26-R06); `cnpj` troca a empresa de teste (vazio = a CEMIG).
#[derive(Debug, Deserialize, TS)]
pub struct SistemaRelatorioGerar {
    /// Testar as fontes na internet agora (leva alguns minutos).
    #[serde(default)]
    pub ao_vivo: bool,
    /// CNPJ da empresa de teste (vazio = a CEMIG).
    #[serde(default)]
    pub cnpj: Option<String>,
}

impl Comando<App> for SistemaRelatorioGerar {
    const NOME: &'static str = "sistema_relatorio_gerar";
    type Saida = crate::relatorio::SituacaoRelatorio;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.relatorio_gerar(self.ao_vivo, self.cnpj).await
    }
}

// ------------------------------------------------------------------ atualização

/// Situação da atualização.
#[derive(Debug, Deserialize, TS)]
pub struct AtualizacaoStatus {}

impl Comando<App> for AtualizacaoStatus {
    const NOME: &'static str = "atualizacao_status";
    type Saida = StatusAtualizacao;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        Ok(app.atualizacao_status())
    }
}

/// Procura agora uma versão nova.
#[derive(Debug, Deserialize, TS)]
pub struct AtualizacaoVerificar {}

impl Comando<App> for AtualizacaoVerificar {
    const NOME: &'static str = "atualizacao_verificar";
    type Saida = StatusAtualizacao;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.atualizacao_verificar().await
    }
}

/// Começa a baixar a versão nova.
#[derive(Debug, Deserialize, TS)]
pub struct AtualizacaoBaixar {}

impl Comando<App> for AtualizacaoBaixar {
    const NOME: &'static str = "atualizacao_baixar";
    type Saida = StatusAtualizacao;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.atualizacao_baixar()
    }
}

/// Faz um backup e abre o instalador baixado (a tela fecha o Eng em seguida).
#[derive(Debug, Deserialize, TS)]
pub struct AtualizacaoInstalar {}

impl Comando<App> for AtualizacaoInstalar {
    const NOME: &'static str = "atualizacao_instalar";
    type Saida = InstalacaoIniciada;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.atualizacao_instalar().await
    }
}

// ---------------------------------------------------------------------------- IA

/// Situação da IA local.
#[derive(Debug, Deserialize, TS)]
pub struct IaStatus {}

impl Comando<App> for IaStatus {
    const NOME: &'static str = "ia_status";
    type Saida = StatusIa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.ia_status().await
    }
}

/// Instala a IA local em segundo plano (padrão: o recomendado para este computador).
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
        app.ia_instalar(self.modelo, self.backend).await
    }
}

/// Pede para a instalação da IA parar.
#[derive(Debug, Deserialize, TS)]
pub struct IaCancelar {}

impl Comando<App> for IaCancelar {
    const NOME: &'static str = "ia_cancelar";
    type Saida = StatusIa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.ia_cancelar();
        app.ia_status().await
    }
}

/// Passa a usar um modelo que o outro produto (o Eng ERP) já baixou, sem baixar de novo (ADR 0040).
#[derive(Debug, Deserialize, TS)]
pub struct IaUsarDeOutro {
    /// id do modelo (um dos `de_outros` da situação da IA)
    pub modelo: String,
}

impl Comando<App> for IaUsarDeOutro {
    const NOME: &'static str = "ia_usar_de_outro";
    type Saida = StatusIa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.ia_usar_de_outro(&self.modelo).await
    }
}

/// Desliga o servidor da IA (libera a memória; ele liga de novo quando precisar).
#[derive(Debug, Deserialize, TS)]
pub struct IaDesligar {}

impl Comando<App> for IaDesligar {
    const NOME: &'static str = "ia_desligar";
    type Saida = StatusIa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.ia().desligar().await;
        app.ia_status().await
    }
}

/// Busca modelos GGUF no Hugging Face (os mais baixados primeiro).
#[derive(Debug, Deserialize, TS)]
pub struct IaHfBuscar {
    /// o que procurar (ex.: "qwen3 8b")
    pub texto: String,
}

impl Comando<App> for IaHfBuscar {
    const NOME: &'static str = "ia_hf_buscar";
    type Saida = Vec<eng_sistema::ia::RepoHf>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.ia_hf_buscar(&self.texto).await
    }
}

/// Os arquivos GGUF de um repositório do Hugging Face.
#[derive(Debug, Deserialize, TS)]
pub struct IaHfArquivos {
    /// repositório ("dono/nome")
    pub repo: String,
}

impl Comando<App> for IaHfArquivos {
    const NOME: &'static str = "ia_hf_arquivos";
    type Saida = Vec<eng_sistema::ia::ArquivoHf>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.ia_hf_arquivos(&self.repo).await
    }
}

/// Adiciona um arquivo GGUF do Hugging Face à lista de modelos (depois é só instalar).
#[derive(Debug, Deserialize, TS)]
pub struct IaHfAdicionar {
    /// repositório ("dono/nome")
    pub repo: String,
    /// arquivo GGUF no repositório
    pub arquivo: String,
}

impl Comando<App> for IaHfAdicionar {
    const NOME: &'static str = "ia_hf_adicionar";
    type Saida = StatusIa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.ia_hf_adicionar(&self.repo, &self.arquivo).await
    }
}

/// Executa a ação que o Prumo propôs (a tela já pediu a confirmação quando precisava).
#[derive(Debug, Deserialize, TS)]
pub struct AssistenteExecutar {
    /// a ação proposta
    pub acao: crate::assistente::Acao,
}

impl Comando<App> for AssistenteExecutar {
    const NOME: &'static str = "assistente_executar";
    type Saida = crate::assistente::Execucao;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        app.assistente_executar(self.acao).await
    }
}
