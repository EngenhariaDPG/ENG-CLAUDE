//! Comandos do Cadastro: genéricos no contexto do servidor
//! ([`eng_sistema::contexto::Contexto`]); o núcleo do ERP os registra (`eng-erp-nucleo`).

use crate::custo_hora::{self, CustoHora, DadosCustoHora};
use crate::empresa::{self, Empresa};
use crate::parceiro::{
    self, ConsultaCnpj, DadosParceiro, FiltroParceiros, Parceiro, ResumoParceiro,
};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// O módulo Cadastro no registro de comandos.
pub struct Cadastro;

impl<C: Contexto> Modulo<C> for Cadastro {
    const NOME: &'static str = "cadastro";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<EmpresaVer>(nome);
        r.registrar::<EmpresaSalvar>(nome);
        r.registrar::<ParceiroListar>(nome);
        r.registrar::<ParceiroVer>(nome);
        r.registrar::<ParceiroSalvar>(nome);
        r.registrar::<ParceiroArquivar>(nome);
        r.registrar::<ParceiroConsultarCnpj>(nome);
        r.registrar::<CustoHoraListar>(nome);
        r.registrar::<CustoHoraSalvar>(nome);
        r.registrar::<CustoHoraArquivar>(nome);
    }
}

// ---------------------------------------------------------------------------- empresa

/// Os dados da própria empresa.
#[derive(Debug, Deserialize, TS)]
pub struct EmpresaVer {}

impl<C: Contexto> Comando<C> for EmpresaVer {
    const NOME: &'static str = "empresa_ver";
    type Saida = Empresa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        empresa::ver(&app.db().await?).await
    }
}

/// Grava os dados da própria empresa (conferidos e auditados).
#[derive(Debug, Deserialize, TS)]
pub struct EmpresaSalvar {
    /// Todos os dados da empresa.
    pub dados: Empresa,
}

impl<C: Contexto> Comando<C> for EmpresaSalvar {
    const NOME: &'static str = "empresa_salvar";
    type Saida = Empresa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        empresa::salvar(&app.db().await?, self.dados).await
    }
}

// ---------------------------------------------------------------------------- clientes e fornecedores

/// A lista de clientes e fornecedores.
#[derive(Debug, Deserialize, TS)]
pub struct ParceiroListar {
    /// Parte do nome, do nome fantasia ou do CNPJ/CPF.
    #[ts(optional = nullable)]
    pub busca: Option<String>,
    /// `cliente`, `fornecedor` ou vazio (os dois).
    #[ts(optional = nullable)]
    pub papel: Option<String>,
    /// Os arquivados no lugar dos ativos.
    #[ts(optional = nullable)]
    pub arquivados: Option<bool>,
}

impl<C: Contexto> Comando<C> for ParceiroListar {
    const NOME: &'static str = "parceiro_listar";
    type Saida = Vec<ResumoParceiro>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let f = FiltroParceiros {
            busca: self.busca.as_deref(),
            papel: self.papel.as_deref().filter(|p| !p.is_empty()),
            arquivados: self.arquivados.unwrap_or(false),
        };
        parceiro::listar(&app.db().await?, &f).await
    }
}

/// Um cliente ou fornecedor com os contatos.
#[derive(Debug, Deserialize, TS)]
pub struct ParceiroVer {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for ParceiroVer {
    const NOME: &'static str = "parceiro_ver";
    type Saida = Parceiro;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        parceiro::ver(&app.db().await?, self.id).await
    }
}

/// Grava um cliente ou fornecedor (sem `id`, cria).
#[derive(Debug, Deserialize, TS)]
pub struct ParceiroSalvar {
    /// Id do cadastro; vazio = novo.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// Os dados, com os contatos.
    pub dados: DadosParceiro,
}

impl<C: Contexto> Comando<C> for ParceiroSalvar {
    const NOME: &'static str = "parceiro_salvar";
    type Saida = Parceiro;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        parceiro::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva um cliente ou fornecedor (ou volta a ativar).
#[derive(Debug, Deserialize, TS)]
pub struct ParceiroArquivar {
    /// Id.
    pub id: i64,
    /// `true` arquiva; `false` volta a ativar.
    pub arquivar: bool,
}

impl<C: Contexto> Comando<C> for ParceiroArquivar {
    const NOME: &'static str = "parceiro_arquivar";
    type Saida = Parceiro;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        parceiro::arquivar(&app.db().await?, self.id, self.arquivar).await
    }
}

/// Consulta o CNPJ na Receita e devolve o cadastro sugerido (não grava).
#[derive(Debug, Deserialize, TS)]
pub struct ParceiroConsultarCnpj {
    /// O CNPJ, com ou sem pontuação.
    pub cnpj: String,
}

impl<C: Contexto> Comando<C> for ParceiroConsultarCnpj {
    const NOME: &'static str = "parceiro_consultar_cnpj";
    type Saida = ConsultaCnpj;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        parceiro::consultar_cnpj(&app.db().await?, &self.cnpj).await
    }
}

// ---------------------------------------------------------------------------- custo da hora

/// Os custos da hora.
#[derive(Debug, Deserialize, TS)]
pub struct CustoHoraListar {
    /// Incluir os arquivados.
    #[ts(optional = nullable)]
    pub arquivados: Option<bool>,
}

impl<C: Contexto> Comando<C> for CustoHoraListar {
    const NOME: &'static str = "custo_hora_listar";
    type Saida = Vec<CustoHora>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        custo_hora::listar(&app.db().await?, self.arquivados.unwrap_or(false)).await
    }
}

/// Grava um custo da hora (sem `id`, cria). A hora própria é calculada.
#[derive(Debug, Deserialize, TS)]
pub struct CustoHoraSalvar {
    /// Id; vazio = novo.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// Os dados.
    pub dados: DadosCustoHora,
}

impl<C: Contexto> Comando<C> for CustoHoraSalvar {
    const NOME: &'static str = "custo_hora_salvar";
    type Saida = CustoHora;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        custo_hora::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva um custo da hora (ou volta a ativar).
#[derive(Debug, Deserialize, TS)]
pub struct CustoHoraArquivar {
    /// Id.
    pub id: i64,
    /// `true` arquiva; `false` volta a ativar.
    pub arquivar: bool,
}

impl<C: Contexto> Comando<C> for CustoHoraArquivar {
    const NOME: &'static str = "custo_hora_arquivar";
    type Saida = CustoHora;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        custo_hora::arquivar(&app.db().await?, self.id, self.arquivar).await
    }
}
