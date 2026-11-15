//! Comandos do Orçamento: genéricos no contexto do servidor
//! ([`eng_sistema::contexto::Contexto`]); o núcleo do ERP os registra (`eng-erp-nucleo`).

use crate::aceite::{Aceite, Recusa};
use crate::calculo::TotaisOpcao;
use crate::modelo::{DadosOrcamento, ItemOrcamento};
use crate::servico::{self, Envio, OrcamentoCompleto, ResumoOrcamento};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// O módulo Orçamento no registro de comandos.
pub struct Orcamento;

impl<C: Contexto> Modulo<C> for Orcamento {
    const NOME: &'static str = "orcamento";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<OrcamentoListar>(nome);
        r.registrar::<OrcamentoVer>(nome);
        r.registrar::<OrcamentoNovo>(nome);
        r.registrar::<OrcamentoSalvar>(nome);
        r.registrar::<OrcamentoCalcular>(nome);
        r.registrar::<OrcamentoItemDoCatalogo>(nome);
        r.registrar::<OrcamentoEnviar>(nome);
        r.registrar::<OrcamentoAceitar>(nome);
        r.registrar::<OrcamentoRecusar>(nome);
        r.registrar::<OrcamentoRevisar>(nome);
        r.registrar::<OrcamentoArquivar>(nome);
        r.registrar::<OrcamentoDocumento>(nome);
    }
}

/// A lista de orçamentos (sem os substituídos, a não ser que peça esse status).
#[derive(Debug, Deserialize, TS)]
pub struct OrcamentoListar {
    /// Parte do código, do título ou do cliente.
    #[ts(optional = nullable)]
    pub busca: Option<String>,
    /// Só este status (rascunho, enviado, aceito, recusado, substituido).
    #[ts(optional = nullable)]
    pub status: Option<String>,
}

impl<C: Contexto> Comando<C> for OrcamentoListar {
    const NOME: &'static str = "orcamento_listar";
    type Saida = Vec<ResumoOrcamento>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let status = self.status.as_deref().filter(|s| !s.is_empty());
        servico::listar(&app.db().await?, self.busca.as_deref(), status).await
    }
}

/// Um orçamento completo, com a conta e as revisões.
#[derive(Debug, Deserialize, TS)]
pub struct OrcamentoVer {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for OrcamentoVer {
    const NOME: &'static str = "orcamento_ver";
    type Saida = OrcamentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::ver(&app.db().await?, self.id).await
    }
}

/// Os dados de um orçamento novo em branco (impostos da empresa, margem de 30 %, 15 dias).
#[derive(Debug, Deserialize, TS)]
pub struct OrcamentoNovo {}

impl<C: Contexto> Comando<C> for OrcamentoNovo {
    const NOME: &'static str = "orcamento_novo";
    type Saida = DadosOrcamento;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::novo(&app.db().await?).await
    }
}

/// Grava o orçamento (sem `id`, cria o rascunho com o próximo código).
#[derive(Debug, Deserialize, TS)]
pub struct OrcamentoSalvar {
    /// Id; vazio = novo.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// Os dados.
    pub dados: DadosOrcamento,
}

impl<C: Contexto> Comando<C> for OrcamentoSalvar {
    const NOME: &'static str = "orcamento_salvar";
    type Saida = OrcamentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// A conta das opções enquanto você edita (não grava).
#[derive(Debug, Deserialize, TS)]
pub struct OrcamentoCalcular {
    /// Os dados como estão na tela.
    pub dados: DadosOrcamento,
}

impl<C: Contexto> Comando<C> for OrcamentoCalcular {
    const NOME: &'static str = "orcamento_calcular";
    type Saida = Vec<TotaisOpcao>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::calcular(&app.db().await?, self.dados).await
    }
}

/// Um item novo a partir de um serviço do catálogo (com o valor da hora de hoje congelado).
#[derive(Debug, Deserialize, TS)]
pub struct OrcamentoItemDoCatalogo {
    /// Id do serviço no catálogo.
    pub servico_id: i64,
}

impl<C: Contexto> Comando<C> for OrcamentoItemDoCatalogo {
    const NOME: &'static str = "orcamento_item_do_catalogo";
    type Saida = ItemOrcamento;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::item_do_catalogo(&app.db().await?, self.servico_id).await
    }
}

/// Marca como enviado e devolve a mensagem para o WhatsApp ou o e-mail.
#[derive(Debug, Deserialize, TS)]
pub struct OrcamentoEnviar {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for OrcamentoEnviar {
    const NOME: &'static str = "orcamento_enviar";
    type Saida = Envio;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::enviar(&app.db().await?, self.id).await
    }
}

/// Registra o aceite do cliente.
#[derive(Debug, Deserialize, TS)]
pub struct OrcamentoAceitar {
    /// Id.
    pub id: i64,
    /// Opção, quem, quando e por onde.
    pub aceite: Aceite,
}

impl<C: Contexto> Comando<C> for OrcamentoAceitar {
    const NOME: &'static str = "orcamento_aceitar";
    type Saida = OrcamentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::aceitar(&app.db().await?, self.id, self.aceite).await
    }
}

/// Registra a recusa do cliente.
#[derive(Debug, Deserialize, TS)]
pub struct OrcamentoRecusar {
    /// Id.
    pub id: i64,
    /// Motivo e observação.
    pub recusa: Recusa,
}

impl<C: Contexto> Comando<C> for OrcamentoRecusar {
    const NOME: &'static str = "orcamento_recusar";
    type Saida = OrcamentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::recusar(&app.db().await?, self.id, self.recusa).await
    }
}

/// Abre a revisão seguinte (a atual fica como substituída).
#[derive(Debug, Deserialize, TS)]
pub struct OrcamentoRevisar {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for OrcamentoRevisar {
    const NOME: &'static str = "orcamento_revisar";
    type Saida = OrcamentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::revisar(&app.db().await?, self.id).await
    }
}

/// Descarta o rascunho (arquivado).
#[derive(Debug, Deserialize, TS)]
pub struct OrcamentoArquivar {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for OrcamentoArquivar {
    const NOME: &'static str = "orcamento_arquivar";
    type Saida = ();
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::arquivar(&app.db().await?, self.id).await
    }
}

/// A proposta em HTML para imprimir ou salvar em PDF.
#[derive(Debug, Deserialize, TS)]
pub struct OrcamentoDocumento {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for OrcamentoDocumento {
    const NOME: &'static str = "orcamento_documento";
    type Saida = String;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::documento(&app.db().await?, self.id).await
    }
}
