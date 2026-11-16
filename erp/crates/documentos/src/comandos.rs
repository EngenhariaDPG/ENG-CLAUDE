//! Comandos dos Documentos (GED): genéricos no contexto do servidor
//! ([`eng_sistema::contexto::Contexto`]); o núcleo do ERP os registra (`eng-erp-nucleo`).

use crate::modelo::{AlvoDocumento, DadosDocumento, DocumentoPedido};
use crate::repositorio::Filtro;
use crate::servico::{
    self, ArquivoNovo, ConteudoArquivo, DocumentoCompleto, PainelDocumentos, ResumoDocumento,
};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// O módulo Documentos no registro de comandos.
pub struct ModuloDocumentos;

impl<C: Contexto> Modulo<C> for ModuloDocumentos {
    const NOME: &'static str = "documento";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<DocumentoListar>(nome);
        r.registrar::<DocumentoVer>(nome);
        r.registrar::<DocumentoPainel>(nome);
        r.registrar::<DocumentoSalvar>(nome);
        r.registrar::<DocumentoAnexar>(nome);
        r.registrar::<DocumentoArquivar>(nome);
        r.registrar::<DocumentoPendentes>(nome);
        r.registrar::<DocumentoConteudo>(nome);
        r.registrar::<DocumentoAbrir>(nome);
        r.registrar::<DocumentoTipos>(nome);
    }
}

/// A lista de documentos.
#[derive(Debug, Default, Deserialize, TS)]
pub struct DocumentoListar {
    /// Parte do título, do número, do código, do arquivo ou de quem é.
    #[ts(optional = nullable)]
    pub busca: Option<String>,
    /// Um tipo (art, laudo…).
    #[ts(optional = nullable)]
    pub tipo: Option<String>,
    /// De quem (empresa, parceiro, contrato, os, orcamento).
    #[ts(optional = nullable)]
    pub alvo: Option<String>,
    /// O id de quem.
    #[ts(optional = nullable)]
    pub alvo_id: Option<i64>,
    /// Tudo do cliente (os dele e os dos seus contratos, OS e orçamentos).
    #[ts(optional = nullable)]
    pub parceiro_id: Option<i64>,
    /// Tudo do projeto (os dele e os dos seus contratos, OS e orçamentos; 1.2).
    #[ts(optional = nullable)]
    pub projeto_id: Option<i64>,
    /// `vencido`, `vencendo`, `valido` ou `sem_validade`.
    #[ts(optional = nullable)]
    pub situacao: Option<String>,
    /// Só os arquivados.
    #[ts(optional = nullable)]
    pub arquivados: Option<bool>,
}

/// Texto vazio vira nada.
fn cheio(s: &Option<String>) -> Option<&str> {
    s.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

impl<C: Contexto> Comando<C> for DocumentoListar {
    const NOME: &'static str = "documento_listar";
    type Saida = Vec<ResumoDocumento>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let f = Filtro {
            busca: cheio(&self.busca),
            tipo: cheio(&self.tipo),
            alvo: cheio(&self.alvo),
            alvo_id: self.alvo_id,
            parceiro_id: self.parceiro_id,
            projeto_id: self.projeto_id,
            vence_ate: None,
            arquivados: self.arquivados.unwrap_or(false),
        };
        servico::listar(&app.db().await?, &f, cheio(&self.situacao)).await
    }
}

/// O documento com as revisões.
#[derive(Debug, Deserialize, TS)]
pub struct DocumentoVer {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for DocumentoVer {
    const NOME: &'static str = "documento_ver";
    type Saida = DocumentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::ver(&app.db().await?, self.id).await
    }
}

/// Os vencidos e os que vencem em 30 dias (Início).
#[derive(Debug, Deserialize, TS)]
pub struct DocumentoPainel {}

impl<C: Contexto> Comando<C> for DocumentoPainel {
    const NOME: &'static str = "documento_painel";
    type Saida = PainelDocumentos;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::painel(&app.db().await?).await
    }
}

/// Grava a ficha (sem `id`, cria sem arquivo; o arquivo vem com `documento_anexar`).
#[derive(Debug, Deserialize, TS)]
pub struct DocumentoSalvar {
    /// Id; vazio = novo.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// A ficha.
    pub dados: DadosDocumento,
}

impl<C: Contexto> Comando<C> for DocumentoSalvar {
    const NOME: &'static str = "documento_salvar";
    type Saida = DocumentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Anexa um arquivo: revisão nova do documento `id`, ou documento novo com a `dados` e a revisão 1.
#[derive(Debug, Deserialize, TS)]
pub struct DocumentoAnexar {
    /// O documento; vazio = novo (com `dados`).
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// A ficha do documento novo.
    #[ts(optional = nullable)]
    pub dados: Option<DadosDocumento>,
    /// O arquivo.
    pub arquivo: ArquivoNovo,
}

impl<C: Contexto> Comando<C> for DocumentoAnexar {
    const NOME: &'static str = "documento_anexar";
    type Saida = DocumentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::anexar(&app.db().await?, self.id, self.dados, &self.arquivo).await
    }
}

/// Arquiva (ou desarquiva, com `arquivar: false`).
#[derive(Debug, Deserialize, TS)]
pub struct DocumentoArquivar {
    /// Id.
    pub id: i64,
    /// `true` arquiva; `false` desarquiva.
    pub arquivar: bool,
}

impl<C: Contexto> Comando<C> for DocumentoArquivar {
    const NOME: &'static str = "documento_arquivar";
    type Saida = DocumentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::arquivar(&app.db().await?, self.id, self.arquivar).await
    }
}

/// Os documentos que os serviços do contrato, da OS ou do orçamento pedem, e se já foram anexados.
#[derive(Debug, Deserialize, TS)]
pub struct DocumentoPendentes {
    /// Contrato, OS, orçamento ou projeto.
    pub alvo: AlvoDocumento,
    /// O id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for DocumentoPendentes {
    const NOME: &'static str = "documento_pendentes";
    type Saida = Vec<DocumentoPedido>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::pendentes::do_alvo(&app.db().await?, self.alvo, self.id).await
    }
}

/// O conteúdo de uma revisão (para ver dentro do ERP ou baixar no navegador).
#[derive(Debug, Deserialize, TS)]
pub struct DocumentoConteudo {
    /// Id da revisão.
    pub revisao_id: i64,
}

impl<C: Contexto> Comando<C> for DocumentoConteudo {
    const NOME: &'static str = "documento_conteudo";
    type Saida = ConteudoArquivo;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::conteudo(&app.db().await?, self.revisao_id).await
    }
}

/// Abre a revisão no programa padrão (ou mostra na pasta, com `pasta: true`).
#[derive(Debug, Deserialize, TS)]
pub struct DocumentoAbrir {
    /// Id da revisão.
    pub revisao_id: i64,
    /// Mostrar na pasta em vez de abrir.
    #[ts(optional = nullable)]
    pub pasta: Option<bool>,
}

impl<C: Contexto> Comando<C> for DocumentoAbrir {
    const NOME: &'static str = "documento_abrir";
    type Saida = ();
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::abrir(
            &app.db().await?,
            self.revisao_id,
            self.pasta.unwrap_or(false),
        )
        .await
    }
}

/// Os tipos para a lista da ficha: os que vêm no ERP e os já escritos (1.3).
#[derive(Debug, Deserialize, TS)]
pub struct DocumentoTipos {}

impl<C: Contexto> Comando<C> for DocumentoTipos {
    const NOME: &'static str = "documento_tipos";
    type Saida = Vec<servico::TipoUsado>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::tipos(&app.db().await?).await
    }
}
