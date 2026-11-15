//! Comandos do módulo `base` (os que só dependem deste crate; etapa 5 da ADR 0022).

use crate::cadastros;
use chrono::NaiveDate;
use eng_plataforma::comando::Feito;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use serde::Serialize;
use ts_rs::TS;

/// Comandos de `base` que moram neste crate.
pub struct Base;

impl<C: Contexto> Modulo<C> for Base {
    const NOME: &'static str = "base";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<EscritorioVer>(nome);
        r.registrar::<EscritorioSalvar>(nome);
        r.registrar::<TarefaListar>(nome);
        r.registrar::<TarefaVer>(nome);
        r.registrar::<TarefaCriar>(nome);
        r.registrar::<TarefaEditar>(nome);
        r.registrar::<TarefaConcluir>(nome);
        r.registrar::<TarefaAdiar>(nome);
        r.registrar::<TarefaDescartar>(nome);
        r.registrar::<FeriadoListar>(nome);
        r.registrar::<ImportarEmpresas>(nome);
        r.registrar::<SetorListar>(nome);
        r.registrar::<SetorVer>(nome);
        r.registrar::<SetorSalvar>(nome);
        r.registrar::<SetorArquivar>(nome);
        r.registrar::<EmpresaListar>(nome);
        r.registrar::<EmpresaCriar>(nome);
        r.registrar::<EmpresaEditar>(nome);
        r.registrar::<EmpresaArquivar>(nome);
        r.registrar::<EmpresaVer>(nome);
        r.registrar::<ContatoSalvar>(nome);
        r.registrar::<ContatoArquivar>(nome);
        r.registrar::<FeriadoSalvar>(nome);
        r.registrar::<FeriadoRemover>(nome);
        r.registrar::<CnaeBuscar>(nome);
        r.registrar::<MunicipioBuscar>(nome);
        r.registrar::<CnpjConsultar>(nome);
    }
}

/// Dados do escritório (razão social, CNPJ, CREA, responsável técnico, textos padrão).
#[derive(Debug, Deserialize, TS)]
pub struct EscritorioVer {}

impl<C: Contexto> Comando<C> for EscritorioVer {
    const NOME: &'static str = "escritorio_ver";
    type Saida = crate::escritorio::Escritorio;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::escritorio::ver(&app.db().await?).await
    }
}

/// Grava os dados do escritório (saem nas propostas, relatórios e GRDs).
#[derive(Debug, Deserialize, TS)]
pub struct EscritorioSalvar {
    /// todos os dados do escritório
    pub dados: crate::escritorio::Escritorio,
}

impl<C: Contexto> Comando<C> for EscritorioSalvar {
    const NOME: &'static str = "escritorio_salvar";
    type Saida = crate::escritorio::Escritorio;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::escritorio::salvar(&app.db().await?, self.dados).await
    }
}

/// Lista as tarefas da agenda conforme o filtro.
#[derive(Debug, Deserialize, TS)]
pub struct TarefaListar {
    /// filtros da lista
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<crate::agenda::FiltroTarefa>")]
    pub filtro: crate::agenda::FiltroTarefa,
}

impl<C: Contexto> Comando<C> for TarefaListar {
    const NOME: &'static str = "tarefa_listar";
    type Saida = Vec<crate::agenda::Tarefa>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::agenda::listar(&app.db().await?, self.filtro).await
    }
}

/// Abre uma tarefa.
#[derive(Debug, Deserialize, TS)]
pub struct TarefaVer {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for TarefaVer {
    const NOME: &'static str = "tarefa_ver";
    type Saida = crate::agenda::Tarefa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::agenda::buscar(&app.db().await?, self.id).await
    }
}

/// Tarefa criada pelo engenheiro.
#[derive(Debug, Deserialize, TS)]
pub struct TarefaCriar {
    /// título, tipo, data, prioridade e o registro ligado
    pub dados: crate::agenda::DadosTarefa,
}

impl<C: Contexto> Comando<C> for TarefaCriar {
    const NOME: &'static str = "tarefa_criar";
    type Saida = crate::agenda::Tarefa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::agenda::criar(&app.db().await?, self.dados).await
    }
}

/// Edita uma tarefa aberta.
#[derive(Debug, Deserialize, TS)]
pub struct TarefaEditar {
    /// id do registro
    pub id: i64,
    /// título, tipo, data, prioridade e o registro ligado
    pub dados: crate::agenda::DadosTarefa,
}

impl<C: Contexto> Comando<C> for TarefaEditar {
    const NOME: &'static str = "tarefa_editar";
    type Saida = crate::agenda::Tarefa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::agenda::editar(&app.db().await?, self.id, self.dados).await
    }
}

/// Conclui a tarefa; se estiver ligada a uma oportunidade/empresa, registra no histórico.
#[derive(Debug, Deserialize, TS)]
pub struct TarefaConcluir {
    /// id do registro
    pub id: i64,
    /// o que aconteceu (fica no histórico)
    #[ts(optional = nullable)]
    pub resultado: Option<String>,
}

impl<C: Contexto> Comando<C> for TarefaConcluir {
    const NOME: &'static str = "tarefa_concluir";
    type Saida = crate::agenda::Tarefa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::agenda::concluir(&app.db().await?, self.id, self.resultado).await
    }
}

/// Adia para a data pedida (ou o próximo dia útil).
#[derive(Debug, Deserialize, TS)]
pub struct TarefaAdiar {
    /// id do registro
    pub id: i64,
    /// nova data; vazio adia para o próximo dia útil
    #[ts(optional = nullable)]
    pub data: Option<chrono::NaiveDate>,
}

impl<C: Contexto> Comando<C> for TarefaAdiar {
    const NOME: &'static str = "tarefa_adiar";
    type Saida = crate::agenda::Tarefa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::agenda::adiar(&app.db().await?, self.id, self.data).await
    }
}

/// Descarta a tarefa (não precisa mais fazer); fica no histórico com o motivo.
#[derive(Debug, Deserialize, TS)]
pub struct TarefaDescartar {
    /// id do registro
    pub id: i64,
    /// por que não precisa mais
    #[ts(optional = nullable)]
    pub motivo: Option<String>,
}

impl<C: Contexto> Comando<C> for TarefaDescartar {
    const NOME: &'static str = "tarefa_descartar";
    type Saida = crate::agenda::Tarefa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::agenda::descartar(&app.db().await?, self.id, self.motivo).await
    }
}

/// Feriados do ano (nacionais calculados e os locais cadastrados).
#[derive(Debug, Deserialize, TS)]
pub struct FeriadoListar {
    /// ano; vazio é o ano corrente
    #[ts(optional = nullable)]
    pub ano: Option<i32>,
}

impl<C: Contexto> Comando<C> for FeriadoListar {
    const NOME: &'static str = "feriado_listar";
    type Saida = crate::calendario::Feriados;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::calendario::feriados(&app.db().await?, self.ano).await
    }
}

/// Importa empresas de um CSV (planilha exportada); as que já existem pelo CNPJ são puladas.
#[derive(Debug, Deserialize, TS)]
pub struct ImportarEmpresas {
    /// conteúdo do arquivo CSV
    pub csv: String,
}

impl<C: Contexto> Comando<C> for ImportarEmpresas {
    const NOME: &'static str = "importar_empresas";
    type Saida = crate::importar::ResultadoImportacao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::importar::empresas_csv(&app.db().await?, &self.csv).await
    }
}

/// Lista os setores de atuação (com os CNAEs de cada um).
#[derive(Debug, Deserialize, TS)]
pub struct SetorListar {
    /// `true` inclui os arquivados
    #[ts(optional = nullable)]
    pub arquivados: Option<bool>,
}

impl<C: Contexto> Comando<C> for SetorListar {
    const NOME: &'static str = "setor_listar";
    type Saida = Vec<crate::cadastros::Setor>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::cadastros::setores(&app.db().await?, self.arquivados.unwrap_or(false)).await
    }
}

/// Abre um setor com os CNAEs.
#[derive(Debug, Deserialize, TS)]
pub struct SetorVer {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for SetorVer {
    const NOME: &'static str = "setor_ver";
    type Saida = crate::cadastros::Setor;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::cadastros::setor(&app.db().await?, self.id).await
    }
}

/// Cria (sem `id`) ou edita um setor de atuação.
#[derive(Debug, Deserialize, TS)]
pub struct SetorSalvar {
    /// setor a editar; vazio cria um novo
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// nome e CNAEs do setor
    pub dados: crate::cadastros::DadosSetor,
}

impl<C: Contexto> Comando<C> for SetorSalvar {
    const NOME: &'static str = "setor_salvar";
    type Saida = crate::cadastros::Setor;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::cadastros::setor_salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva (ou devolve) um setor.
#[derive(Debug, Deserialize, TS)]
pub struct SetorArquivar {
    /// id do registro
    pub id: i64,
    /// `false` desarquiva (padrão `true`)
    #[ts(optional = nullable)]
    pub arquivar: Option<bool>,
}

impl<C: Contexto> Comando<C> for SetorArquivar {
    const NOME: &'static str = "setor_arquivar";
    type Saida = crate::cadastros::Setor;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::cadastros::setor_arquivar(&app.db().await?, self.id, self.arquivar.unwrap_or(true))
            .await
    }
}

/// Lista as empresas (clientes, prospects e fornecedores) conforme o filtro.
#[derive(Debug, Deserialize, TS)]
pub struct EmpresaListar {
    /// filtros da lista
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<crate::empresa::FiltroEmpresa>")]
    pub filtro: crate::empresa::FiltroEmpresa,
}

impl<C: Contexto> Comando<C> for EmpresaListar {
    const NOME: &'static str = "empresa_listar";
    type Saida = Vec<crate::empresa::EmpresaLista>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::empresa::empresa_listar(&app.db().await?, self.filtro).await
    }
}

/// Cadastra uma empresa (o CNPJ não pode repetir).
#[derive(Debug, Deserialize, TS)]
pub struct EmpresaCriar {
    /// razão social, CNPJ, endereço, contatos e classificação
    pub dados: crate::empresa::DadosEmpresa,
}

impl<C: Contexto> Comando<C> for EmpresaCriar {
    const NOME: &'static str = "empresa_criar";
    type Saida = crate::empresa::Empresa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::empresa::empresa_criar(&app.db().await?, self.dados).await
    }
}

/// Edita os dados de uma empresa.
#[derive(Debug, Deserialize, TS)]
pub struct EmpresaEditar {
    /// id do registro
    pub id: i64,
    /// razão social, CNPJ, endereço, contatos e classificação
    pub dados: crate::empresa::DadosEmpresa,
}

impl<C: Contexto> Comando<C> for EmpresaEditar {
    const NOME: &'static str = "empresa_editar";
    type Saida = crate::empresa::Empresa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::empresa::empresa_editar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva (exclusão lógica) ou reativa uma empresa.
#[derive(Debug, Deserialize, TS)]
pub struct EmpresaArquivar {
    /// id do registro
    pub id: i64,
    /// `false` desarquiva (padrão `true`)
    #[ts(optional = nullable)]
    pub arquivar: Option<bool>,
}

impl<C: Contexto> Comando<C> for EmpresaArquivar {
    const NOME: &'static str = "empresa_arquivar";
    type Saida = crate::empresa::Empresa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::empresa::empresa_arquivar(&app.db().await?, self.id, self.arquivar.unwrap_or(true))
            .await
    }
}

/// Abre o cadastro da empresa.
#[derive(Debug, Deserialize, TS)]
pub struct EmpresaVer {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for EmpresaVer {
    const NOME: &'static str = "empresa_ver";
    type Saida = crate::empresa::Empresa;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::empresa::empresa_buscar(&app.db().await?, self.id).await
    }
}

/// Cria (sem `id`) ou edita um contato de uma empresa.
#[derive(Debug, Deserialize, TS)]
pub struct ContatoSalvar {
    /// contato a editar; vazio cria um novo
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// empresa, nome, cargo, e-mail e telefones
    pub dados: crate::empresa::DadosContato,
}

impl<C: Contexto> Comando<C> for ContatoSalvar {
    const NOME: &'static str = "contato_salvar";
    type Saida = crate::empresa::Contato;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::empresa::contato_salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva um contato (sai das listas e das campanhas).
#[derive(Debug, Deserialize, TS)]
pub struct ContatoArquivar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for ContatoArquivar {
    const NOME: &'static str = "contato_arquivar";
    type Saida = ();
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::empresa::contato_arquivar(&app.db().await?, self.id).await
    }
}

/// Cadastra (ou renomeia) um feriado local; os prazos em dias úteis passam a pulá-lo.
#[derive(Debug, Deserialize, TS)]
pub struct FeriadoSalvar {
    /// data do feriado
    pub data: NaiveDate,
    /// nome do feriado
    pub nome: String,
}

impl<C: Contexto> Comando<C> for FeriadoSalvar {
    const NOME: &'static str = "feriado_salvar";
    type Saida = Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::calendario::feriado_salvar(&app.db().await?, self.data, self.nome).await?;
        Ok(Feito { ok: true })
    }
}

/// Tira um feriado local do calendário.
#[derive(Debug, Deserialize, TS)]
pub struct FeriadoRemover {
    /// data do feriado
    pub data: NaiveDate,
}

impl<C: Contexto> Comando<C> for FeriadoRemover {
    const NOME: &'static str = "feriado_remover";
    type Saida = Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::calendario::feriado_remover(&app.db().await?, self.data).await?;
        Ok(Feito { ok: true })
    }
}

/// Busca na tabela oficial de CNAE do IBGE (não depende da base da Receita importada).
#[derive(Debug, Deserialize, TS)]
pub struct CnaeBuscar {
    /// código ou parte da descrição
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<String>")]
    pub texto: String,
}

impl<C: Contexto> Comando<C> for CnaeBuscar {
    const NOME: &'static str = "cnae_buscar";
    type Saida = Vec<cadastros::Cnae>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        cadastros::buscar_cnaes(&app.db().await?, &self.texto).await
    }
}

/// Busca municípios pelo nome (de uma UF ou de todas).
#[derive(Debug, Deserialize, TS)]
pub struct MunicipioBuscar {
    /// parte do nome
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<String>")]
    pub texto: String,
    /// só desta UF
    #[ts(optional = nullable)]
    pub uf: Option<String>,
}

impl<C: Contexto> Comando<C> for MunicipioBuscar {
    const NOME: &'static str = "municipio_buscar";
    type Saida = Vec<cadastros::Municipio>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        cadastros::buscar_municipios(&app.db().await?, self.uf.as_deref(), &self.texto).await
    }
}

/// Dados de um CNPJ na Receita e, se já houver, a empresa cadastrada com ele.
#[derive(Debug, Serialize, TS)]
pub struct ConsultaCnpj {
    /// o que a Receita devolveu
    pub dados: crate::cnpj::DadosReceita,
    /// empresa já cadastrada com o mesmo CNPJ
    pub empresa_existente: Option<crate::empresa::EmpresaExistente>,
}

/// Consulta um CNPJ na Receita (pela internet) e avisa se a empresa já está cadastrada.
#[derive(Debug, Deserialize, TS)]
pub struct CnpjConsultar {
    /// CNPJ, com ou sem pontuação
    pub cnpj: String,
}

impl<C: Contexto> Comando<C> for CnpjConsultar {
    const NOME: &'static str = "cnpj_consultar";
    type Saida = ConsultaCnpj;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let dados = crate::cnpj::consultar(&self.cnpj).await?;
        let empresa_existente = crate::empresa::empresa_por_cnpj(&db, &dados.cnpj).await?;
        Ok(ConsultaCnpj {
            dados,
            empresa_existente,
        })
    }
}
