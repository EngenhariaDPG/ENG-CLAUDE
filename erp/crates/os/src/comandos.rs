//! Comandos das Ordens de serviço: genéricos no contexto do servidor
//! ([`eng_sistema::contexto::Contexto`]); o núcleo do ERP os registra (`eng-erp-nucleo`).

use crate::geracao::{self, Geracao};
use crate::modelo::{Cancelamento, Conclusao, DadosOs, Verificacao};
use crate::repositorio::Filtro;
use crate::servico::{self, OsCompleta, PainelOs, ResumoOs};
use crate::{fotos, servico::checklist_do_servico};
use chrono::NaiveDate;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use eng_sistema::db::hoje;
use serde::Deserialize;
use ts_rs::TS;

/// O módulo Ordens de serviço no registro de comandos.
pub struct OrdensServico;

impl<C: Contexto> Modulo<C> for OrdensServico {
    const NOME: &'static str = "os";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<OsListar>(nome);
        r.registrar::<OsPainel>(nome);
        r.registrar::<OsVer>(nome);
        r.registrar::<OsNova>(nome);
        r.registrar::<OsDoContrato>(nome);
        r.registrar::<OsDoOrcamento>(nome);
        r.registrar::<OsChecklistDoServico>(nome);
        r.registrar::<OsSalvar>(nome);
        r.registrar::<OsIniciar>(nome);
        r.registrar::<OsReabrir>(nome);
        r.registrar::<OsConcluir>(nome);
        r.registrar::<OsCancelar>(nome);
        r.registrar::<OsGerar>(nome);
        r.registrar::<OsRelatorio>(nome);
        r.registrar::<OsFotoAnexar>(nome);
        r.registrar::<OsFoto>(nome);
    }
}

/// Um comando que só leva o id da OS.
macro_rules! comando_do_id {
    ($(#[$m:meta])* $nome:ident, $cmd:literal, $saida:ty, $f:path) => {
        $(#[$m])*
        #[derive(Debug, Deserialize, TS)]
        pub struct $nome {
            /// Id da OS.
            pub id: i64,
        }

        impl<C: Contexto> Comando<C> for $nome {
            const NOME: &'static str = $cmd;
            type Saida = $saida;
            async fn executar(self, app: &C) -> Resultado<Self::Saida> {
                $f(&app.db().await?, self.id).await
            }
        }
    };
}

/// A lista de OS.
#[derive(Debug, Deserialize, TS)]
pub struct OsListar {
    /// Parte do código, do título ou do cliente.
    #[ts(optional = nullable)]
    pub busca: Option<String>,
    /// Um status, ou `pendentes` (aberta e em execução).
    #[ts(optional = nullable)]
    pub status: Option<String>,
    /// Só as do contrato.
    #[ts(optional = nullable)]
    pub contrato_id: Option<i64>,
    /// Só as do orçamento.
    #[ts(optional = nullable)]
    pub orcamento_id: Option<i64>,
    /// Só as previstas até este dia.
    #[ts(optional = nullable)]
    pub ate: Option<NaiveDate>,
}

impl<C: Contexto> Comando<C> for OsListar {
    const NOME: &'static str = "os_listar";
    type Saida = Vec<ResumoOs>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let f = Filtro {
            busca: self.busca.as_deref(),
            status: self.status.as_deref().filter(|s| !s.is_empty()),
            contrato_id: self.contrato_id,
            orcamento_id: self.orcamento_id,
            ate: self.ate,
        };
        servico::listar(&app.db().await?, &f).await
    }
}

/// O resumo das OS para o Início (hoje, atrasadas, próximos 7 dias, a faturar).
#[derive(Debug, Deserialize, TS)]
pub struct OsPainel {}

impl<C: Contexto> Comando<C> for OsPainel {
    const NOME: &'static str = "os_painel";
    type Saida = PainelOs;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::painel(&app.db().await?).await
    }
}

comando_do_id!(
    /// A OS completa.
    OsVer, "os_ver", OsCompleta, servico::ver
);
comando_do_id!(
    /// Começa a execução.
    OsIniciar, "os_iniciar", OsCompleta, servico::iniciar
);
comando_do_id!(
    /// Volta a concluída para execução.
    OsReabrir, "os_reabrir", OsCompleta, servico::reabrir
);
comando_do_id!(
    /// O relatório em HTML para imprimir ou salvar em PDF.
    OsRelatorio, "os_relatorio", String, servico::relatorio
);

/// Uma OS avulsa em branco.
#[derive(Debug, Deserialize, TS)]
pub struct OsNova {}

impl<C: Contexto> Comando<C> for OsNova {
    const NOME: &'static str = "os_nova";
    type Saida = DadosOs;
    async fn executar(self, _app: &C) -> Resultado<Self::Saida> {
        Ok(servico::nova())
    }
}

/// O rascunho de uma OS a mais do contrato ativo (não grava).
#[derive(Debug, Deserialize, TS)]
pub struct OsDoContrato {
    /// Id do contrato.
    pub contrato_id: i64,
}

impl<C: Contexto> Comando<C> for OsDoContrato {
    const NOME: &'static str = "os_do_contrato";
    type Saida = DadosOs;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        geracao::do_contrato(&app.db().await?, self.contrato_id).await
    }
}

/// O rascunho da OS do orçamento aceito (não grava).
#[derive(Debug, Deserialize, TS)]
pub struct OsDoOrcamento {
    /// Id do orçamento aceito.
    pub orcamento_id: i64,
}

impl<C: Contexto> Comando<C> for OsDoOrcamento {
    const NOME: &'static str = "os_do_orcamento";
    type Saida = DadosOs;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        geracao::do_orcamento(&app.db().await?, self.orcamento_id).await
    }
}

/// O checklist de um serviço do catálogo (para acrescentar na OS).
#[derive(Debug, Deserialize, TS)]
pub struct OsChecklistDoServico {
    /// Id do serviço.
    pub servico_id: i64,
}

impl<C: Contexto> Comando<C> for OsChecklistDoServico {
    const NOME: &'static str = "os_checklist_do_servico";
    type Saida = Vec<Verificacao>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        checklist_do_servico(&app.db().await?, self.servico_id).await
    }
}

/// Grava a OS (sem `id`, cria com o próximo código).
#[derive(Debug, Deserialize, TS)]
pub struct OsSalvar {
    /// Id; vazio = nova.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// Os dados.
    pub dados: DadosOs,
}

impl<C: Contexto> Comando<C> for OsSalvar {
    const NOME: &'static str = "os_salvar";
    type Saida = OsCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Conclui a OS.
#[derive(Debug, Deserialize, TS)]
pub struct OsConcluir {
    /// Id.
    pub id: i64,
    /// Quando e quem recebeu.
    pub conclusao: Conclusao,
}

impl<C: Contexto> Comando<C> for OsConcluir {
    const NOME: &'static str = "os_concluir";
    type Saida = OsCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::concluir(&app.db().await?, self.id, self.conclusao).await
    }
}

/// Cancela a OS com o motivo.
#[derive(Debug, Deserialize, TS)]
pub struct OsCancelar {
    /// Id.
    pub id: i64,
    /// O motivo.
    pub cancelamento: Cancelamento,
}

impl<C: Contexto> Comando<C> for OsCancelar {
    const NOME: &'static str = "os_cancelar";
    type Saida = OsCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::cancelar(&app.db().await?, self.id, self.cancelamento).await
    }
}

/// Gera agora as OS do cronograma dos contratos (o programa também gera sozinho uma vez por dia).
#[derive(Debug, Deserialize, TS)]
pub struct OsGerar {}

impl<C: Contexto> Comando<C> for OsGerar {
    const NOME: &'static str = "os_gerar";
    type Saida = Geracao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        geracao::gerar(&app.db().await?, hoje()).await
    }
}

/// Anexa uma foto à OS (o conteúdo em base64).
#[derive(Debug, Deserialize, TS)]
pub struct OsFotoAnexar {
    /// Id da OS.
    pub id: i64,
    /// Nome do arquivo (para a extensão).
    pub nome: String,
    /// O conteúdo em base64 (pode vir como `data:`).
    pub conteudo: String,
    /// O que a foto mostra.
    #[ts(optional = nullable)]
    pub legenda: Option<String>,
}

impl<C: Contexto> Comando<C> for OsFotoAnexar {
    const NOME: &'static str = "os_foto_anexar";
    type Saida = OsCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        fotos::anexar(
            &app.db().await?,
            self.id,
            &self.nome,
            &self.conteudo,
            self.legenda,
        )
        .await
    }
}

/// Uma foto do cofre como endereço `data:` (para mostrar).
#[derive(Debug, Deserialize, TS)]
pub struct OsFoto {
    /// O SHA-256 da foto.
    pub sha256: String,
    /// A extensão.
    pub extensao: String,
}

impl<C: Contexto> Comando<C> for OsFoto {
    const NOME: &'static str = "os_foto";
    type Saida = String;
    async fn executar(self, _app: &C) -> Resultado<Self::Saida> {
        fotos::endereco(&self.sha256, &self.extensao).await
    }
}
