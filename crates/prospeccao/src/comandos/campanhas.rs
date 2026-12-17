//! Comandos das campanhas de prospecção, dos leads e da fila (módulo `crm`, os que só dependem deste crate; etapa 5 da ADR 0022).

use crate::campanha;
use crate::validacao;
use eng_plataforma::comando::CampoDeTexto;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos de `crm` que moram neste crate.
pub struct Campanhas;

impl<C: Contexto> Modulo<C> for Campanhas {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<CampanhaContar>(nome);
        // o mapa dos clientes (2.41) mora no módulo das campanhas: mostra os contatos delas
        r.registrar::<super::mapa::MapaClientes>(nome);
        r.registrar::<super::mapa::MapaLocalizar>(nome);
        r.registrar::<CampanhaEditar>(nome);
        r.registrar::<CampanhaArquivar>(nome);
        r.registrar::<CampanhaLeads>(nome);
        r.registrar::<LeadValidacao>(nome);
        r.registrar::<LeadContatoMarcar>(nome);
        r.registrar::<LeadContatoAdicionar>(nome);
        r.registrar::<LeadDescartar>(nome);
        r.registrar::<LeadMensagemSalvar>(nome);
        r.registrar::<LeadAprovar>(nome);
        r.registrar::<LeadRegistrarContato>(nome);
        r.registrar::<LeadRoteiro>(nome);
        r.registrar::<CampanhaCadenciaSalvar>(nome);
        r.registrar::<LeadConverter>(nome);
        r.registrar::<CampanhaListar>(nome);
        r.registrar::<CampanhaDetalhar>(nome);
        r.registrar::<CampanhaCamposModelo>(nome);
        r.registrar::<LeadValidar>(nome);
        r.registrar::<LeadEditarPesquisa>(nome);
        r.registrar::<CampanhaErros>(nome);
        // fase 25: a lista da base da Receita e as faixas de capital social
        r.registrar::<CampanhaBaseListar>(nome);
        r.registrar::<CampanhaBaseExportar>(nome);
        r.registrar::<CampanhaFaixasCapital>(nome);
        r.registrar::<CampanhaFaixasCapitalSalvar>(nome);
    }
}

/// Conta (ao vivo, no assistente) quantas empresas os filtros encontram.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaContar {
    /// público da campanha (UFs, setores, porte…)
    pub filtros: crate::campanha::Filtros,
}

impl<C: Contexto> Comando<C> for CampanhaContar {
    const NOME: &'static str = "campanha_contar";
    type Saida = crate::campanha::Contagem;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::campanha::contar(&app.db().await?, self.filtros).await
    }
}

/// Edita a campanha (nome, público, canal e modelos).
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaEditar {
    /// id do registro
    pub id: i64,
    /// nome, público, canal e modelos de mensagem
    pub dados: crate::campanha::DadosCampanha,
}

impl<C: Contexto> Comando<C> for CampanhaEditar {
    const NOME: &'static str = "campanha_editar";
    type Saida = crate::campanha::CampanhaVer;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::campanha::editar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva a campanha (sai da fila; os leads ficam no histórico).
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaArquivar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for CampanhaArquivar {
    const NOME: &'static str = "campanha_arquivar";
    type Saida = eng_plataforma::comando::Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::campanha::arquivar(&app.db().await?, self.id).await?;
        Ok(eng_plataforma::comando::Feito { ok: true })
    }
}

/// Lista os leads de uma campanha conforme o filtro.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaLeads {
    /// filtros da lista
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<crate::campanha::FiltroLead>")]
    pub filtro: crate::campanha::FiltroLead,
}

impl<C: Contexto> Comando<C> for CampanhaLeads {
    const NOME: &'static str = "campanha_leads";
    type Saida = crate::campanha::PaginaLeads;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::campanha::leads_listar(&app.db().await?, self.filtro).await
    }
}

/// Os erros da fila da campanha agrupados pelo motivo (para repesquisar um grupo de uma vez).
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaErros {
    /// id da campanha
    pub id: i64,
}

impl<C: Contexto> Comando<C> for CampanhaErros {
    const NOME: &'static str = "campanha_erros";
    type Saida = Vec<crate::campanha::GrupoDeErro>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::campanha::grupos_de_erro(&app.db().await?, self.id).await
    }
}

/// A validação guardada do lead (sem refazer nada).
#[derive(Debug, Deserialize, TS)]
pub struct LeadValidacao {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for LeadValidacao {
    const NOME: &'static str = "lead_validacao";
    type Saida = crate::validacao::Validacao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::validacao::ver(&app.db().await?, self.id).await
    }
}

/// O engenheiro diz se o contato está certo (`Some(true)`), errado (`Some(false)`)
/// ou devolve a decisão para a validação automática (`None`).
#[derive(Debug, Deserialize, TS)]
pub struct LeadContatoMarcar {
    /// id do registro
    pub id: i64,
    /// `true` certo, `false` errado, vazio devolve à validação automática
    #[ts(optional = nullable)]
    pub certo: Option<bool>,
}

impl<C: Contexto> Comando<C> for LeadContatoMarcar {
    const NOME: &'static str = "lead_contato_marcar";
    type Saida = crate::validacao::Validacao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::validacao::marcar(
            &app.db().await?,
            &app.config().await.validacao,
            self.id,
            self.certo,
        )
        .await
    }
}

/// O engenheiro acrescenta um contato que descobriu (ligou, visitou…).
#[derive(Debug, Deserialize, TS)]
pub struct LeadContatoAdicionar {
    /// id do registro
    pub id: i64,
    /// `telefone`, `celular`, `email` ou `site`
    pub tipo: String,
    /// o contato
    pub valor: String,
}

impl<C: Contexto> Comando<C> for LeadContatoAdicionar {
    const NOME: &'static str = "lead_contato_adicionar";
    type Saida = crate::validacao::Validacao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::validacao::adicionar(&app.db().await?, self.id, &self.tipo, &self.valor).await
    }
}

/// Descarta o lead (não vai receber mensagem).
#[derive(Debug, Deserialize, TS)]
pub struct LeadDescartar {
    /// id do registro
    pub id: i64,
    /// por que descartou
    #[ts(optional = nullable)]
    pub motivo: Option<String>,
    /// `true` põe a empresa na lista de não contatar
    #[ts(optional = nullable)]
    pub nao_contatar: Option<bool>,
}

impl<C: Contexto> Comando<C> for LeadDescartar {
    const NOME: &'static str = "lead_descartar";
    type Saida = crate::campanha::Lead;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::campanha::lead_descartar(
            &app.db().await?,
            self.id,
            self.motivo,
            self.nao_contatar.unwrap_or(false),
        )
        .await
    }
}

/// Grava a mensagem do lead editada pelo engenheiro.
#[derive(Debug, Deserialize, TS)]
pub struct LeadMensagemSalvar {
    /// id do registro
    pub id: i64,
    /// canal, assunto e texto
    pub dados: crate::campanha::DadosMensagem,
}

impl<C: Contexto> Comando<C> for LeadMensagemSalvar {
    const NOME: &'static str = "lead_mensagem_salvar";
    type Saida = Vec<crate::campanha::Mensagem>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::campanha::mensagem_salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Aprova as mensagens do lead (fica pronto para o contato).
#[derive(Debug, Deserialize, TS)]
pub struct LeadAprovar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for LeadAprovar {
    const NOME: &'static str = "lead_aprovar";
    type Saida = crate::campanha::Lead;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::campanha::lead_aprovar(&app.db().await?, self.id).await
    }
}

/// Registra um contato feito (mensagem enviada, ligação, visita).
#[derive(Debug, Deserialize, TS)]
pub struct LeadRegistrarContato {
    /// id do registro
    pub id: i64,
    /// canal, data e o que aconteceu
    pub dados: crate::campanha::DadosContatoLead,
}

impl<C: Contexto> Comando<C> for LeadRegistrarContato {
    const NOME: &'static str = "lead_registrar_contato";
    type Saida = crate::campanha::Lead;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::campanha::lead_registrar_contato(&app.db().await?, self.id, self.dados).await
    }
}

/// O roteiro da ligação para o lead (ADR 0035).
#[derive(Debug, Deserialize, TS)]
pub struct LeadRoteiro {
    /// id do lead
    pub id: i64,
}

impl<C: Contexto> Comando<C> for LeadRoteiro {
    const NOME: &'static str = "lead_roteiro";
    type Saida = crate::roteiro::RoteiroLigacao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::roteiro::roteiro(&app.db().await?, self.id).await
    }
}

/// Grava a cadência de toques da campanha (ADR 0035).
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaCadenciaSalvar {
    /// id da campanha
    pub id: i64,
    /// os toques (dia e canal), em dias crescentes
    pub passos: Vec<crate::campanha::cadencia::PassoCadencia>,
}

impl<C: Contexto> Comando<C> for CampanhaCadenciaSalvar {
    const NOME: &'static str = "campanha_cadencia_salvar";
    type Saida = crate::campanha::CampanhaVer;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::campanha::cadencia::salvar(&app.db().await?, self.id, self.passos).await
    }
}

/// Transforma o lead em empresa + oportunidade no funil.
#[derive(Debug, Deserialize, TS)]
pub struct LeadConverter {
    /// id do registro
    pub id: i64,
    /// serviço e valor da oportunidade; vazio usa o da campanha
    #[ts(optional = nullable)]
    pub dados: Option<crate::campanha::DadosConversao>,
}

impl<C: Contexto> Comando<C> for LeadConverter {
    const NOME: &'static str = "lead_converter";
    type Saida = crate::campanha::Conversao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::campanha::lead_converter(&app.db().await?, self.id, self.dados.unwrap_or_default())
            .await
    }
}

/// Lista as campanhas com os números (leads, aprovados, respostas).
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaListar {
    /// filtros da lista
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<campanha::FiltroCampanha>")]
    pub filtro: campanha::FiltroCampanha,
}

impl<C: Contexto> Comando<C> for CampanhaListar {
    const NOME: &'static str = "campanha_listar";
    type Saida = Vec<campanha::CampanhaVer>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let nota = app.config().await.campanhas.nota_minima;
        campanha::listar(&app.db().await?, self.filtro, nota).await
    }
}

/// Abre a campanha com os números.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaDetalhar {
    /// id da campanha
    pub id: i64,
}

impl<C: Contexto> Comando<C> for CampanhaDetalhar {
    const NOME: &'static str = "campanha_ver";
    type Saida = campanha::CampanhaVer;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let nota = app.config().await.campanhas.nota_minima;
        campanha::ver_com(&app.db().await?, self.id, nota).await
    }
}

/// Campos que os modelos de mensagem da campanha aceitam.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaCamposModelo {}

impl<C: Contexto> Comando<C> for CampanhaCamposModelo {
    const NOME: &'static str = "campanha_campos_modelo";
    type Saida = Vec<CampoDeTexto>;
    async fn executar(self, _app: &C) -> Resultado<Self::Saida> {
        Ok(campanha::CAMPOS_MODELO
            .iter()
            .map(|(campo, descricao)| CampoDeTexto { campo, descricao })
            .collect())
    }
}

// --------------------------------------------------------------------- validação

/// Valida os contatos do lead (telefones, e-mails, site e, se pedido, o Google Maps).
#[derive(Debug, Deserialize, TS)]
pub struct LeadValidar {
    /// id do lead
    pub id: i64,
    /// consultar o Maps (padrão `true`, se configurado)
    #[ts(optional = nullable)]
    pub maps: Option<bool>,
    /// consultar o Maps mesmo com consulta recente
    #[ts(optional = nullable)]
    pub de_novo: Option<bool>,
}

impl<C: Contexto> Comando<C> for LeadValidar {
    const NOME: &'static str = "lead_validar";
    type Saida = validacao::Validacao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let cfg = app.config().await.validacao;
        let op = validacao::Opcoes {
            maps: self.maps.unwrap_or(true),
            maps_de_novo: self.de_novo.unwrap_or(false),
        };
        validacao::validar(&app.db().await?, &cfg, self.id, op).await
    }
}

/// Corrige à mão o que a pesquisa achou do lead; se ele já estava validado, valida de novo
/// (sem gastar o Maps).
#[derive(Debug, Deserialize, TS)]
pub struct LeadEditarPesquisa {
    /// id do lead
    pub id: i64,
    /// site, contatos e resumo corrigidos
    pub dados: campanha::DadosPesquisaLead,
}

impl<C: Contexto> Comando<C> for LeadEditarPesquisa {
    const NOME: &'static str = "lead_editar_pesquisa";
    type Saida = campanha::Lead;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let l = campanha::lead_editar_pesquisa(&db, self.id, self.dados).await?;
        if l.validado_em.is_none() {
            return Ok(l);
        }
        // os contatos mudaram: a validação antiga não vale mais
        let cfg = app.config().await.validacao;
        validacao::validar(&db, &cfg, l.id, Default::default()).await?;
        campanha::lead_buscar(&db, l.id).await
    }
}

/// [F25-R03] Uma página da lista da base da Receita com os filtros da campanha.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaBaseListar {
    /// Os filtros (os mesmos da campanha nova; o setor não é obrigatório, as UFs são).
    pub filtros: crate::campanha::Filtros,
    /// "prioridade" (padrão), "capital_maior", "capital_menor", "mais_antiga", "mais_nova", "estabelecimentos" ou
    /// "nome".
    #[serde(default)]
    #[ts(optional = nullable)]
    pub ordem: Option<String>,
    /// A página (a primeira é 1).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub pagina: Option<i64>,
}

impl<C: Contexto> Comando<C> for CampanhaBaseListar {
    const NOME: &'static str = "campanha_base_listar";
    type Saida = campanha::lista_base::ListaDaBase;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        campanha::lista_base::listar(
            &app.db().await?,
            self.filtros,
            self.ordem.as_deref(),
            self.pagina.unwrap_or(1),
        )
        .await
    }
}

/// Onde ficou a lista da base exportada.
#[derive(Debug, serde::Serialize, TS)]
pub struct BaseExportada {
    /// O caminho completo do arquivo.
    pub arquivo: String,
    /// As empresas no arquivo.
    pub linhas: usize,
}

/// [F25-R03] Exporta a lista inteira da base (até 50.000 empresas) em CSV, na pasta "Exportações" do Eng.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaBaseExportar {
    /// Os filtros.
    pub filtros: crate::campanha::Filtros,
    /// A ordem (a mesma da lista).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub ordem: Option<String>,
}

impl<C: Contexto> Comando<C> for CampanhaBaseExportar {
    const NOME: &'static str = "campanha_base_exportar";
    type Saida = BaseExportada;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let (bytes, linhas) = campanha::lista_base::exportar_csv(
            &app.db().await?,
            self.filtros,
            self.ordem.as_deref(),
        )
        .await?;
        let pasta = app.config().await.pasta_arquivos().join("Exportações");
        std::fs::create_dir_all(&pasta)?;
        let arquivo = pasta.join(format!(
            "base-da-receita-{}.csv",
            chrono::Local::now().format("%Y%m%d-%H%M%S")
        ));
        std::fs::write(&arquivo, bytes)?;
        Ok(BaseExportada {
            arquivo: arquivo.display().to_string(),
            linhas,
        })
    }
}

/// [F25-R02] As faixas de capital social.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaFaixasCapital {}

impl<C: Contexto> Comando<C> for CampanhaFaixasCapital {
    const NOME: &'static str = "campanha_faixas_capital";
    type Saida = Vec<eng_plataforma::faixas::Faixa>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        faixas_capital(&app.db().await?).await
    }
}

/// [F25-R02] Guarda as faixas de capital social.
#[derive(Debug, Deserialize, TS)]
pub struct CampanhaFaixasCapitalSalvar {
    /// As faixas, da menor para a maior (a última fica sem limite).
    pub faixas: Vec<eng_plataforma::faixas::Faixa>,
}

impl<C: Contexto> Comando<C> for CampanhaFaixasCapitalSalvar {
    const NOME: &'static str = "campanha_faixas_capital_salvar";
    type Saida = Vec<eng_plataforma::faixas::Faixa>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        salvar_faixas_capital(&app.db().await?, self.faixas).await
    }
}

// As faixas de capital moram aqui, na camada de entrada, e não no módulo das campanhas: assim a campanha
// não passa a depender dos parâmetros do banco (a catraca das ligações do núcleo, ADR 0022).

/// Onde ficam as faixas de capital social (parâmetros do banco).
const CHAVE_FAIXAS_CAPITAL: &str = "faixas_capital";

/// [F25-R02] As faixas de capital social guardadas (as padrão na primeira vez).
pub async fn faixas_capital(
    db: &eng_sistema::db::Db,
) -> Resultado<Vec<eng_plataforma::faixas::Faixa>> {
    Ok(eng_sistema::parametros::ler(db, CHAVE_FAIXAS_CAPITAL)
        .await?
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(campanha::lista_base::faixas_capital_padrao))
}

/// [F25-R02] Confere e guarda as faixas de capital social.
pub async fn salvar_faixas_capital(
    db: &eng_sistema::db::Db,
    l: Vec<eng_plataforma::faixas::Faixa>,
) -> Resultado<Vec<eng_plataforma::faixas::Faixa>> {
    let l = eng_plataforma::faixas::conferir("faixas", "R$", l)?;
    let t =
        serde_json::to_string(&l).map_err(|e| eng_plataforma::erro::Erro::Regra(e.to_string()))?;
    eng_sistema::parametros::gravar(db, CHAVE_FAIXAS_CAPITAL, &t).await?;
    Ok(l)
}
