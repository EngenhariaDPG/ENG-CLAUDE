//! Comandos do Catálogo: genéricos no contexto do servidor
//! ([`eng_sistema::contexto::Contexto`]); o núcleo do ERP os registra (`eng-erp-nucleo`).

use crate::servico::{self, CustoServico, DadosServico, ResumoServico, Servico};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// O módulo Catálogo no registro de comandos.
pub struct Catalogo;

impl<C: Contexto> Modulo<C> for Catalogo {
    const NOME: &'static str = "catalogo";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<ServicoListar>(nome);
        r.registrar::<ServicoVer>(nome);
        r.registrar::<ServicoSalvar>(nome);
        r.registrar::<ServicoArquivar>(nome);
        r.registrar::<ServicoCusto>(nome);
        r.registrar::<ServicoModelos>(nome);
        r.registrar::<SinapiImportar>(nome);
        r.registrar::<SinapiEstado>(nome);
        r.registrar::<SinapiBuscar>(nome);
    }
}

/// A lista do catálogo, com custo e margem.
#[derive(Debug, Deserialize, TS)]
pub struct ServicoListar {
    /// Parte do nome, do código ou da categoria.
    #[ts(optional = nullable)]
    pub busca: Option<String>,
    /// Os arquivados no lugar dos ativos.
    #[ts(optional = nullable)]
    pub arquivados: Option<bool>,
}

impl<C: Contexto> Comando<C> for ServicoListar {
    const NOME: &'static str = "servico_listar";
    type Saida = Vec<ResumoServico>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::listar(
            &app.db().await?,
            self.busca.as_deref(),
            self.arquivados.unwrap_or(false),
        )
        .await
    }
}

/// Um serviço do catálogo com o custo.
#[derive(Debug, Deserialize, TS)]
pub struct ServicoVer {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for ServicoVer {
    const NOME: &'static str = "servico_ver";
    type Saida = Servico;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::ver(&app.db().await?, self.id).await
    }
}

/// Grava um serviço (sem `id`, cria).
#[derive(Debug, Deserialize, TS)]
pub struct ServicoSalvar {
    /// Id; vazio = novo.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// Os dados, com checklist, documentos e composição.
    pub dados: DadosServico,
}

impl<C: Contexto> Comando<C> for ServicoSalvar {
    const NOME: &'static str = "servico_salvar";
    type Saida = Servico;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva um serviço (ou volta a ativar).
#[derive(Debug, Deserialize, TS)]
pub struct ServicoArquivar {
    /// Id.
    pub id: i64,
    /// `true` arquiva; `false` volta a ativar.
    pub arquivar: bool,
}

impl<C: Contexto> Comando<C> for ServicoArquivar {
    const NOME: &'static str = "servico_arquivar";
    type Saida = Servico;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::arquivar(&app.db().await?, self.id, self.arquivar).await
    }
}

/// O custo de um serviço enquanto você edita (não grava nada).
#[derive(Debug, Deserialize, TS)]
pub struct ServicoCusto {
    /// Os dados como estão na tela.
    pub dados: DadosServico,
}

impl<C: Contexto> Comando<C> for ServicoCusto {
    const NOME: &'static str = "servico_custo";
    type Saida = CustoServico;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::custo(&app.db().await?, &self.dados).await
    }
}

/// Os modelos prontos (PMOC, NR-13, linha de vida, rigging, laudo, visita) para começar um serviço.
#[derive(Debug, Deserialize, TS)]
pub struct ServicoModelos {}

impl<C: Contexto> Comando<C> for ServicoModelos {
    const NOME: &'static str = "servico_modelos";
    type Saida = Vec<DadosServico>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::modelos_prontos(&app.db().await?).await
    }
}

// ------------------------------------------------------------------------------------------------ SINAPI (F10-R07)

/// Importa o arquivo do SINAPI que o Denys baixou no site da Caixa (o zip do mês ou a planilha).
#[derive(Debug, Deserialize, TS)]
pub struct SinapiImportar {
    /// O arquivo escolhido.
    pub arquivo: crate::sinapi::ArquivoSinapi,
}

impl<C: Contexto> Comando<C> for SinapiImportar {
    const NOME: &'static str = "sinapi_importar";
    type Saida = crate::sinapi::EstadoSinapi;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::sinapi::importar(&app.db().await?, self.arquivo).await
    }
}

/// O mês do SINAPI importado.
#[derive(Debug, Deserialize, TS)]
pub struct SinapiEstado {}

impl<C: Contexto> Comando<C> for SinapiEstado {
    const NOME: &'static str = "sinapi_estado";
    type Saida = crate::sinapi::EstadoSinapi;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::sinapi::estado(&app.db().await?).await
    }
}

/// Busca no SINAPI pelo código ou pela descrição, com o preço da UF.
#[derive(Debug, Deserialize, TS)]
pub struct SinapiBuscar {
    /// O código ou as palavras da descrição.
    pub texto: String,
    /// A UF do preço.
    pub uf: String,
    /// Com desoneração da folha.
    #[serde(default)]
    pub desonerado: bool,
    /// "insumo", "composicao" ou vazio (os dois).
    #[ts(optional = nullable)]
    pub tipo: Option<String>,
}

impl<C: Contexto> Comando<C> for SinapiBuscar {
    const NOME: &'static str = "sinapi_buscar";
    type Saida = crate::sinapi::BuscaSinapi;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::sinapi::buscar(&app.db().await?, &self.texto, &self.uf, self.desonerado, self.tipo.as_deref()).await
    }
}
