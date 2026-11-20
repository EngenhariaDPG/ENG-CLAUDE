//! Comandos das propostas e do catálogo de serviços (módulo `crm`, os que só dependem deste crate; etapa 5 da ADR 0022).

use crate::proposta;
use eng_plataforma::comando::Html;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos de `crm` que moram neste crate.
pub struct Propostas;

impl<C: Contexto> Modulo<C> for Propostas {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<ServicoListar>(nome);
        r.registrar::<ServicoSalvar>(nome);
        r.registrar::<ServicoArquivar>(nome);
        r.registrar::<ExigenciaListar>(nome);
        r.registrar::<ExigenciaSalvar>(nome);
        r.registrar::<ExigenciaArquivar>(nome);
        r.registrar::<PropostaCriar>(nome);
        r.registrar::<PropostaVer>(nome);
        r.registrar::<PropostaEditar>(nome);
        r.registrar::<PropostaItemSalvar>(nome);
        r.registrar::<PropostaItemRemover>(nome);
        r.registrar::<PropostaOpcoesDosPacotes>(nome);
        r.registrar::<PropostaInicioSalvar>(nome);
        r.registrar::<PropostaEnviar>(nome);
        r.registrar::<PropostaRevisar>(nome);
        r.registrar::<PropostaDemanda>(nome);
        r.registrar::<PropostaComposicao>(nome);
        r.registrar::<PropostaModelos>(nome);
        r.registrar::<PropostaModeloSalvar>(nome);
        r.registrar::<PropostaModeloArquivar>(nome);
        r.registrar::<PropostaAplicarModelo>(nome);
        r.registrar::<PropostaSalvarModelo>(nome);
        r.registrar::<PropostaRecusar>(nome);
        r.registrar::<PropostaListar>(nome);
        r.registrar::<PropostaAceitar>(nome);
        r.registrar::<PropostaHtml>(nome);
    }
}

/// Lista o catálogo de serviços do escritório.
#[derive(Debug, Deserialize, TS)]
pub struct ServicoListar {
    /// `true` inclui os arquivados
    #[ts(optional = nullable)]
    pub incluir_arquivados: Option<bool>,
}

impl<C: Contexto> Comando<C> for ServicoListar {
    const NOME: &'static str = "servico_listar";
    type Saida = Vec<crate::catalogo::Servico>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::catalogo::listar(&app.db().await?, self.incluir_arquivados.unwrap_or(false)).await
    }
}

/// Cria (sem `id`) ou edita um serviço do catálogo.
#[derive(Debug, Deserialize, TS)]
pub struct ServicoSalvar {
    /// serviço a editar; vazio cria um novo
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// nome, preço de referência, validade da inspeção e modelos
    pub dados: crate::catalogo::DadosServico,
}

impl<C: Contexto> Comando<C> for ServicoSalvar {
    const NOME: &'static str = "servico_salvar";
    type Saida = crate::catalogo::Servico;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        // com o Eng ERP dono do catálogo, a edição é lá (2.44, F5-R02)
        crate::catalogo::erp::conferir_edicao(&db, app.config().await.integracao.ativo).await?;
        crate::catalogo::salvar(&db, self.id, self.dados).await
    }
}

/// Arquiva um serviço do catálogo.
#[derive(Debug, Deserialize, TS)]
pub struct ServicoArquivar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for ServicoArquivar {
    const NOME: &'static str = "servico_arquivar";
    type Saida = ();
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        crate::catalogo::erp::conferir_edicao(&db, app.config().await.integracao.ativo).await?;
        crate::catalogo::arquivar(&db, self.id).await
    }
}

/// Lista a tabela de obrigações (regras CNAE → exigência → necessidade).
#[derive(Debug, Deserialize, TS)]
pub struct ExigenciaListar {
    /// `true` inclui as arquivadas
    #[ts(optional = nullable)]
    pub incluir_arquivadas: Option<bool>,
}

impl<C: Contexto> Comando<C> for ExigenciaListar {
    const NOME: &'static str = "exigencia_listar";
    type Saida = Vec<crate::catalogo::exigencias::Exigencia>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::catalogo::exigencias::listar(
            &app.db().await?,
            self.incluir_arquivadas.unwrap_or(false),
        )
        .await
    }
}

/// Cria (sem `id`) ou edita uma regra da tabela de obrigações.
#[derive(Debug, Deserialize, TS)]
pub struct ExigenciaSalvar {
    /// regra a editar; vazio cria uma nova
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// começo do CNAE, necessidade, exigência e norma
    pub dados: crate::catalogo::exigencias::DadosExigencia,
}

impl<C: Contexto> Comando<C> for ExigenciaSalvar {
    const NOME: &'static str = "exigencia_salvar";
    type Saida = crate::catalogo::exigencias::Exigencia;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::catalogo::exigencias::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva uma regra da tabela de obrigações (continua guardada).
#[derive(Debug, Deserialize, TS)]
pub struct ExigenciaArquivar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for ExigenciaArquivar {
    const NOME: &'static str = "exigencia_arquivar";
    type Saida = ();
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::catalogo::exigencias::arquivar(&app.db().await?, self.id).await
    }
}

/// Cria a Rev.0 de uma proposta a partir da oportunidade.
#[derive(Debug, Deserialize, TS)]
pub struct PropostaCriar {
    /// oportunidade que recebe a proposta
    pub oportunidade_id: i64,
}

impl<C: Contexto> Comando<C> for PropostaCriar {
    const NOME: &'static str = "proposta_criar";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::criar(&app.db().await?, self.oportunidade_id).await
    }
}

/// Abre a proposta com os itens, as revisões e o histórico da negociação.
#[derive(Debug, Deserialize, TS)]
pub struct PropostaVer {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for PropostaVer {
    const NOME: &'static str = "proposta_ver";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::ver(&app.db().await?, self.id).await
    }
}

/// Edita o rascunho da proposta.
#[derive(Debug, Deserialize, TS)]
pub struct PropostaEditar {
    /// id do registro
    pub id: i64,
    /// título, validade, seções e condições
    pub dados: crate::proposta::DadosProposta,
}

impl<C: Contexto> Comando<C> for PropostaEditar {
    const NOME: &'static str = "proposta_editar";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::editar(&app.db().await?, self.id, self.dados).await
    }
}

/// Cria (sem `item_id`) ou edita um item do rascunho da proposta.
#[derive(Debug, Deserialize, TS)]
pub struct PropostaItemSalvar {
    /// id do registro
    pub id: i64,
    /// item a editar; vazio cria um novo
    #[ts(optional = nullable)]
    pub item_id: Option<i64>,
    /// serviço, descrição, quantidade e valor unitário
    pub dados: crate::proposta::DadosItem,
}

impl<C: Contexto> Comando<C> for PropostaItemSalvar {
    const NOME: &'static str = "proposta_item_salvar";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::item_salvar(&app.db().await?, self.id, self.item_id, self.dados).await
    }
}

/// Monta as opções da proposta pelos pacotes do serviço (ADR 0034).
#[derive(Debug, Deserialize, TS)]
pub struct PropostaOpcoesDosPacotes {
    /// id da proposta
    pub id: i64,
    /// serviço do catálogo cujos pacotes viram as opções
    pub servico_id: i64,
}

impl<C: Contexto> Comando<C> for PropostaOpcoesDosPacotes {
    const NOME: &'static str = "proposta_opcoes_dos_pacotes";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        proposta::opcoes::dos_pacotes(&app.db().await?, self.id, self.servico_id).await
    }
}

/// Grava o checklist de início da proposta aceita (ADR 0034).
#[derive(Debug, Deserialize, TS)]
pub struct PropostaInicioSalvar {
    /// id da proposta
    pub id: i64,
    /// os passos (texto, feito, observação)
    pub passos: Vec<crate::proposta::PassoInicio>,
}

impl<C: Contexto> Comando<C> for PropostaInicioSalvar {
    const NOME: &'static str = "proposta_inicio_salvar";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        proposta::inicio::salvar(&app.db().await?, self.id, self.passos).await
    }
}

/// Tira um item do rascunho da proposta.
#[derive(Debug, Deserialize, TS)]
pub struct PropostaItemRemover {
    /// id do registro
    pub id: i64,
    /// item a tirar
    pub item_id: i64,
}

impl<C: Contexto> Comando<C> for PropostaItemRemover {
    const NOME: &'static str = "proposta_item_remover";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::item_remover(&app.db().await?, self.id, self.item_id).await
    }
}

/// Marca a proposta como enviada ao cliente (o rascunho fica fechado).
#[derive(Debug, Deserialize, TS)]
pub struct PropostaEnviar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for PropostaEnviar {
    const NOME: &'static str = "proposta_enviar";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::enviar(&app.db().await?, self.id).await
    }
}

/// Gera nova revisão (rascunho) copiando dados e itens; a atual vira "substituída". `motivo`:
/// desconto, escopo, prazo, pagamento, correcao ou outro (vai para o histórico da negociação).
#[derive(Debug, Deserialize, TS)]
pub struct PropostaRevisar {
    /// id do registro
    pub id: i64,
    /// desconto, escopo, prazo, pagamento, correcao ou outro
    #[ts(optional = nullable)]
    pub motivo: Option<String>,
    /// o que mudou (fica no histórico da negociação)
    #[ts(optional = nullable)]
    pub nota: Option<String>,
}

impl<C: Contexto> Comando<C> for PropostaRevisar {
    const NOME: &'static str = "proposta_revisar";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::revisar(&app.db().await?, self.id, self.motivo, self.nota).await
    }
}

/// De onde veio o pedido (vale em qualquer situação da proposta; não sai no documento).
#[derive(Debug, Deserialize, TS)]
pub struct PropostaDemanda {
    /// id do registro
    pub id: i64,
    /// canal, data e quem pediu
    pub dados: crate::proposta::Demanda,
}

impl<C: Contexto> Comando<C> for PropostaDemanda {
    const NOME: &'static str = "proposta_demanda";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::demanda(&app.db().await?, self.id, self.dados).await
    }
}

/// Composição interna do preço (horas, despesas, impostos, margem). Vale em qualquer situação.
#[derive(Debug, Deserialize, TS)]
pub struct PropostaComposicao {
    /// id do registro
    pub id: i64,
    /// horas, despesas, impostos e margem; vazio limpa
    #[ts(optional = nullable)]
    pub composicao: Option<crate::precificacao::Composicao>,
}

impl<C: Contexto> Comando<C> for PropostaComposicao {
    const NOME: &'static str = "proposta_composicao";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::composicao(&app.db().await?, self.id, self.composicao).await
    }
}

/// Lista os modelos de proposta (seções e condições prontas).
#[derive(Debug, Deserialize, TS)]
pub struct PropostaModelos {}

impl<C: Contexto> Comando<C> for PropostaModelos {
    const NOME: &'static str = "proposta_modelos";
    type Saida = Vec<crate::proposta::ModeloProposta>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::modelos(&app.db().await?).await
    }
}

/// Cria (sem `id`) ou edita um modelo de proposta.
#[derive(Debug, Deserialize, TS)]
pub struct PropostaModeloSalvar {
    /// modelo a editar; vazio cria um novo
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// nome, serviço, seções e condições
    pub dados: crate::proposta::DadosModelo,
}

impl<C: Contexto> Comando<C> for PropostaModeloSalvar {
    const NOME: &'static str = "proposta_modelo_salvar";
    type Saida = Vec<crate::proposta::ModeloProposta>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::modelo_salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva um modelo de proposta.
#[derive(Debug, Deserialize, TS)]
pub struct PropostaModeloArquivar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for PropostaModeloArquivar {
    const NOME: &'static str = "proposta_modelo_arquivar";
    type Saida = Vec<crate::proposta::ModeloProposta>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::modelo_arquivar(&app.db().await?, self.id).await
    }
}

/// Troca as seções e as condições do rascunho pelas do modelo.
#[derive(Debug, Deserialize, TS)]
pub struct PropostaAplicarModelo {
    /// id do registro
    pub id: i64,
    /// modelo cujas seções e condições entram no rascunho
    pub modelo_id: i64,
}

impl<C: Contexto> Comando<C> for PropostaAplicarModelo {
    const NOME: &'static str = "proposta_aplicar_modelo";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::aplicar_modelo(&app.db().await?, self.id, self.modelo_id).await
    }
}

/// Guarda as seções e condições desta proposta como um modelo novo.
#[derive(Debug, Deserialize, TS)]
pub struct PropostaSalvarModelo {
    /// id do registro
    pub id: i64,
    /// nome do modelo novo
    pub nome: String,
    /// serviço a que o modelo se aplica
    #[ts(optional = nullable)]
    pub servico_id: Option<i64>,
}

impl<C: Contexto> Comando<C> for PropostaSalvarModelo {
    const NOME: &'static str = "proposta_salvar_modelo";
    type Saida = Vec<crate::proposta::ModeloProposta>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::salvar_como_modelo(&app.db().await?, self.id, self.nome, self.servico_id)
            .await
    }
}

/// Registra que o cliente recusou a proposta (a oportunidade vai para perdida).
#[derive(Debug, Deserialize, TS)]
pub struct PropostaRecusar {
    /// id do registro
    pub id: i64,
    /// motivo da recusa
    #[ts(optional = nullable)]
    pub motivo: Option<crate::crm::MotivoPerda>,
}

impl<C: Contexto> Comando<C> for PropostaRecusar {
    const NOME: &'static str = "proposta_recusar";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::recusar(&app.db().await?, self.id, self.motivo).await
    }
}

/// Lista as propostas conforme o filtro.
#[derive(Debug, Deserialize, TS)]
pub struct PropostaListar {
    /// filtros da lista
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<crate::proposta::FiltroProposta>")]
    pub filtro: crate::proposta::FiltroProposta,
}

impl<C: Contexto> Comando<C> for PropostaListar {
    const NOME: &'static str = "proposta_listar";
    type Saida = Vec<crate::proposta::Proposta>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::proposta::listar(&app.db().await?, self.filtro).await
    }
}

/// Registra o aceite da proposta: a venda fecha (proposta aceita, oportunidade ganha).
#[derive(Debug, Deserialize, TS)]
pub struct PropostaAceitar {
    /// id da proposta
    pub id: i64,
    /// como e quando o cliente aceitou
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<proposta::Aceite>")]
    pub dados: proposta::Aceite,
}

impl<C: Contexto> Comando<C> for PropostaAceitar {
    const NOME: &'static str = "proposta_aceitar";
    type Saida = crate::proposta::PropostaCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        proposta::aceitar(&db, self.id, self.dados).await?;
        proposta::ver(&db, self.id).await
    }
}

/// A proposta em HTML (o documento que vai para o cliente, para imprimir ou salvar em PDF).
#[derive(Debug, Deserialize, TS)]
pub struct PropostaHtml {
    /// id da proposta
    pub id: i64,
}

impl<C: Contexto> Comando<C> for PropostaHtml {
    const NOME: &'static str = "proposta_html";
    type Saida = Html;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let html = proposta::html(&app.db().await?, self.id).await?;
        Ok(Html { html })
    }
}
