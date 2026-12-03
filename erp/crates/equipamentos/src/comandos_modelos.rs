//! Comandos dos modelos de checklist, da biblioteca de imagens do relatório e do logo do cliente (fase 11,
//! F11-R02 a F11-R04, F11-R06) e dos temas do Denys (F11-R07). Os nomes começam por `equipamento_` (o dono no registro).

use crate::imagens::{self, ImagemRelatorio};
use crate::modelos::{self, ModeloChecklist};
use crate::temas::{self, TemaGuardado};
use eng_erp_inspecao_base::modelo_checklist::DadosModelo;
use eng_erp_inspecao_base::modelos_prontos::ModeloPronto;
use eng_erp_inspecao_base::pdf::layout::TemaRelatorio;
use eng_plataforma::comando::{Comando, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Registra os comandos deste arquivo no módulo `nome`.
pub fn registrar<C: Contexto>(r: &mut Registro<C>, nome: &'static str) {
    r.registrar::<EquipamentoModeloListar>(nome);
    r.registrar::<EquipamentoModeloVer>(nome);
    r.registrar::<EquipamentoModeloSalvar>(nome);
    r.registrar::<EquipamentoModeloCopiar>(nome);
    r.registrar::<EquipamentoModeloArquivar>(nome);
    r.registrar::<EquipamentoModeloPrevia>(nome);
    r.registrar::<EquipamentoModeloProntos>(nome);
    r.registrar::<EquipamentoModeloUsarPronto>(nome);
    r.registrar::<EquipamentoImagemListar>(nome);
    r.registrar::<EquipamentoImagemGuardar>(nome);
    r.registrar::<EquipamentoImagemArquivar>(nome);
    r.registrar::<EquipamentoLogoClienteVer>(nome);
    r.registrar::<EquipamentoLogoClienteSalvar>(nome);
    r.registrar::<EquipamentoTemaListar>(nome);
    r.registrar::<EquipamentoTemaSalvar>(nome);
    r.registrar::<EquipamentoTemaArquivar>(nome);
}

/// Os modelos de checklist em uso (ou os arquivados).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoModeloListar {
    /// Os arquivados em vez dos em uso.
    #[serde(default)]
    #[ts(optional)]
    pub arquivados: Option<bool>,
}

impl<C: Contexto> Comando<C> for EquipamentoModeloListar {
    const NOME: &'static str = "equipamento_modelo_listar";
    type Saida = Vec<ModeloChecklist>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        modelos::listar(&app.db().await?, self.arquivados.unwrap_or(false)).await
    }
}

/// Um modelo de checklist.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoModeloVer {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for EquipamentoModeloVer {
    const NOME: &'static str = "equipamento_modelo_ver";
    type Saida = ModeloChecklist;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        modelos::ver(&app.db().await?, self.id).await
    }
}

/// Grava o modelo de checklist (sem `id`, cria).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoModeloSalvar {
    /// Id; vazio = novo.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// A ficha.
    pub dados: DadosModelo,
}

impl<C: Contexto> Comando<C> for EquipamentoModeloSalvar {
    const NOME: &'static str = "equipamento_modelo_salvar";
    type Saida = ModeloChecklist;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        modelos::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Copia o modelo com um nome livre.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoModeloCopiar {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for EquipamentoModeloCopiar {
    const NOME: &'static str = "equipamento_modelo_copiar";
    type Saida = ModeloChecklist;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        modelos::copiar(&app.db().await?, self.id).await
    }
}

/// Arquiva ou desarquiva o modelo.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoModeloArquivar {
    /// Id.
    pub id: i64,
    /// `true` arquiva, `false` desarquiva.
    pub arquivar: bool,
}

impl<C: Contexto> Comando<C> for EquipamentoModeloArquivar {
    const NOME: &'static str = "equipamento_modelo_arquivar";
    type Saida = ModeloChecklist;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        modelos::arquivar(&app.db().await?, self.id, self.arquivar).await
    }
}

/// A prévia do relatório do modelo (o PDF com os dados de exemplo, como endereço `data:`).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoModeloPrevia {
    /// O modelo como está na tela (ainda sem gravar).
    pub dados: DadosModelo,
    /// A prévia do laudo em vez do relatório da inspeção (fase 12).
    #[serde(default)]
    #[ts(optional)]
    pub laudo: Option<bool>,
}

impl<C: Contexto> Comando<C> for EquipamentoModeloPrevia {
    const NOME: &'static str = "equipamento_modelo_previa";
    type Saida = String;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        modelos::previa(&app.db().await?, self.dados, self.laudo.unwrap_or(false)).await
    }
}

/// Os modelos prontos por norma (F11-R06).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoModeloProntos {}

impl<C: Contexto> Comando<C> for EquipamentoModeloProntos {
    const NOME: &'static str = "equipamento_modelo_prontos";
    type Saida = Vec<ModeloPronto>;
    async fn executar(self, _app: &C) -> Resultado<Self::Saida> {
        Ok(modelos::prontos())
    }
}

/// Copia um modelo pronto para os modelos do Denys.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoModeloUsarPronto {
    /// A chave do modelo pronto ("betoneira").
    pub chave: String,
}

impl<C: Contexto> Comando<C> for EquipamentoModeloUsarPronto {
    const NOME: &'static str = "equipamento_modelo_usar_pronto";
    type Saida = ModeloChecklist;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        modelos::usar_pronto(&app.db().await?, &self.chave).await
    }
}

/// As imagens da biblioteca do relatório.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoImagemListar {
    /// As arquivadas em vez das em uso.
    #[serde(default)]
    #[ts(optional)]
    pub arquivadas: Option<bool>,
}

impl<C: Contexto> Comando<C> for EquipamentoImagemListar {
    const NOME: &'static str = "equipamento_imagem_listar";
    type Saida = Vec<ImagemRelatorio>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        imagens::listar(&app.db().await?, self.arquivadas.unwrap_or(false)).await
    }
}

/// Põe uma imagem (PNG ou JPEG) na biblioteca.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoImagemGuardar {
    /// O nome do arquivo ("selo-crea.png"): o nome da imagem e o formato saem dele.
    pub nome: String,
    /// O conteúdo em base64 (com ou sem `data:`).
    pub conteudo: String,
}

impl<C: Contexto> Comando<C> for EquipamentoImagemGuardar {
    const NOME: &'static str = "equipamento_imagem_guardar";
    type Saida = ImagemRelatorio;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        imagens::guardar(&app.db().await?, &self.nome, &self.conteudo).await
    }
}

/// Arquiva ou desarquiva uma imagem da biblioteca.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoImagemArquivar {
    /// Id.
    pub id: i64,
    /// `true` arquiva, `false` desarquiva.
    pub arquivar: bool,
}

impl<C: Contexto> Comando<C> for EquipamentoImagemArquivar {
    const NOME: &'static str = "equipamento_imagem_arquivar";
    type Saida = ImagemRelatorio;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        imagens::arquivar(&app.db().await?, self.id, self.arquivar).await
    }
}

/// O logo do cliente (endereço `data:`; vazio = sem logo).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoLogoClienteVer {
    /// O cliente.
    pub parceiro_id: i64,
}

impl<C: Contexto> Comando<C> for EquipamentoLogoClienteVer {
    const NOME: &'static str = "equipamento_logo_cliente_ver";
    type Saida = Option<String>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        imagens::logo_do_cliente(&app.db().await?, self.parceiro_id).await
    }
}

/// Troca o logo do cliente (sem conteúdo, tira o logo).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoLogoClienteSalvar {
    /// O cliente.
    pub parceiro_id: i64,
    /// O nome do arquivo ("logo.png").
    #[serde(default)]
    #[ts(optional)]
    pub nome: Option<String>,
    /// O conteúdo em base64; vazio = tira o logo.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub conteudo: Option<String>,
}

impl<C: Contexto> Comando<C> for EquipamentoLogoClienteSalvar {
    const NOME: &'static str = "equipamento_logo_cliente_salvar";
    type Saida = Option<String>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let nome = self.nome.unwrap_or_default();
        imagens::salvar_logo_do_cliente(
            &app.db().await?,
            self.parceiro_id,
            &nome,
            self.conteudo.as_deref(),
        )
        .await
    }
}

/// Os temas do Denys em uso (ou os arquivados).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoTemaListar {
    /// Os arquivados em vez dos em uso.
    #[serde(default)]
    #[ts(optional)]
    pub arquivados: Option<bool>,
}

impl<C: Contexto> Comando<C> for EquipamentoTemaListar {
    const NOME: &'static str = "equipamento_tema_listar";
    type Saida = Vec<TemaGuardado>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        temas::listar(&app.db().await?, self.arquivados.unwrap_or(false)).await
    }
}

/// Grava o tema (sem `id`, cria).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoTemaSalvar {
    /// Id; vazio = novo.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// O nome do tema.
    pub nome: String,
    /// A cor principal e a letra de cada parte.
    pub dados: TemaRelatorio,
}

impl<C: Contexto> Comando<C> for EquipamentoTemaSalvar {
    const NOME: &'static str = "equipamento_tema_salvar";
    type Saida = TemaGuardado;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        temas::salvar(&app.db().await?, self.id, &self.nome, self.dados).await
    }
}

/// Arquiva ou desarquiva o tema.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoTemaArquivar {
    /// Id.
    pub id: i64,
    /// `true` arquiva, `false` desarquiva.
    pub arquivar: bool,
}

impl<C: Contexto> Comando<C> for EquipamentoTemaArquivar {
    const NOME: &'static str = "equipamento_tema_arquivar";
    type Saida = TemaGuardado;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        temas::arquivar(&app.db().await?, self.id, self.arquivar).await
    }
}
