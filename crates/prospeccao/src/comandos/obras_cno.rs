//! Comandos das obras do Cadastro Nacional de Obras (fase 9, F9-R03 e F9-R04): o painel, a configuração, a
//! atualização em segundo plano, "Tenho interesse", "Descartar" e "Reabrir". Genéricos no contexto do servidor.
//! Fase 30 (F30-R03): o Raio-X da empresa da obra e o cadastro dela para o Raio-X completo.

use crate::obras_cno::{self, ConfigObrasCno, DadosInteresseObra, FiltroObrasCno, PainelObrasCno};
use eng_crm::crm::Oportunidade;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::tarefa::Progresso;
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos das obras do CNO.
pub struct ComandosObrasCno;

impl<C: Contexto> Modulo<C> for ComandosObrasCno {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<ObraCnoPainel>(nome);
        r.registrar::<ObraCnoConfigSalvar>(nome);
        r.registrar::<ObraCnoAtualizar>(nome);
        r.registrar::<ObraCnoEstado>(nome);
        r.registrar::<ObraCnoParar>(nome);
        r.registrar::<ObraCnoInteresse>(nome);
        r.registrar::<ObraCnoDescartar>(nome);
        r.registrar::<ObraCnoReabrir>(nome);
        r.registrar::<ObraCnoRaioX>(nome);
        r.registrar::<ObraCnoEmpresa>(nome);
    }
}

/// A configuração, a atualização e a lista (anota que a lista foi vista).
#[derive(Debug, Deserialize, TS)]
pub struct ObraCnoPainel {
    /// A aba (nova, interesse, descartada) e o texto.
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<FiltroObrasCno>")]
    pub filtro: FiltroObrasCno,
}

impl<C: Contexto> Comando<C> for ObraCnoPainel {
    const NOME: &'static str = "obra_cno_painel";
    type Saida = PainelObrasCno;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        obras_cno::painel(&app.db().await?, &self.filtro).await
    }
}

/// Grava as cidades, as situações e os meses.
#[derive(Debug, Deserialize, TS)]
pub struct ObraCnoConfigSalvar {
    /// A configuração.
    pub config: ConfigObrasCno,
}

impl<C: Contexto> Comando<C> for ObraCnoConfigSalvar {
    const NOME: &'static str = "obra_cno_config_salvar";
    type Saida = ConfigObrasCno;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        obras_cno::salvar_config(&app.db().await?, self.config).await
    }
}

/// Começa a atualização (baixa o arquivo da Receita e guarda as cidades escolhidas), em segundo plano.
#[derive(Debug, Deserialize, TS)]
pub struct ObraCnoAtualizar {}

impl<C: Contexto> Comando<C> for ObraCnoAtualizar {
    const NOME: &'static str = "obra_cno_atualizar";
    type Saida = Progresso;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        obras_cno::comecar(app.db().await?, app.config().await.receita.token)
    }
}

/// O andamento da atualização (a tela pergunta enquanto roda).
#[derive(Debug, Deserialize, TS)]
pub struct ObraCnoEstado {}

impl<C: Contexto> Comando<C> for ObraCnoEstado {
    const NOME: &'static str = "obra_cno_estado";
    type Saida = Progresso;
    async fn executar(self, _app: &C) -> Resultado<Self::Saida> {
        Ok(obras_cno::estado())
    }
}

/// Para a atualização.
#[derive(Debug, Deserialize, TS)]
pub struct ObraCnoParar {}

impl<C: Contexto> Comando<C> for ObraCnoParar {
    const NOME: &'static str = "obra_cno_parar";
    type Saida = Progresso;
    async fn executar(self, _app: &C) -> Resultado<Self::Saida> {
        Ok(obras_cno::parar())
    }
}

/// "Tenho interesse": a obra vira oportunidade, com a empresa do responsável.
#[derive(Debug, Deserialize, TS)]
pub struct ObraCnoInteresse {
    /// O número do CNO.
    pub cno: String,
    /// O serviço e o valor.
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<DadosInteresseObra>")]
    pub dados: DadosInteresseObra,
}

impl<C: Contexto> Comando<C> for ObraCnoInteresse {
    const NOME: &'static str = "obra_cno_interesse";
    type Saida = Oportunidade;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        obras_cno::interesse(&app.db().await?, &self.cno, self.dados).await
    }
}

/// Descarta obras, com o motivo.
#[derive(Debug, Deserialize, TS)]
pub struct ObraCnoDescartar {
    /// Os números do CNO.
    pub cnos: Vec<String>,
    /// O motivo.
    #[ts(optional = nullable)]
    pub motivo: Option<String>,
}

impl<C: Contexto> Comando<C> for ObraCnoDescartar {
    const NOME: &'static str = "obra_cno_descartar";
    type Saida = u32;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        obras_cno::descartar(&app.db().await?, &self.cnos, self.motivo).await
    }
}

/// Volta uma obra descartada para as novas.
#[derive(Debug, Deserialize, TS)]
pub struct ObraCnoReabrir {
    /// O número do CNO.
    pub cno: String,
}

impl<C: Contexto> Comando<C> for ObraCnoReabrir {
    const NOME: &'static str = "obra_cno_reabrir";
    type Saida = ();
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        obras_cno::reabrir(&app.db().await?, &self.cno).await
    }
}

/// [F30-R03] O Raio-X da empresa responsável pela obra (base da Receita e bases importadas; não grava).
#[derive(Debug, Deserialize, TS)]
pub struct ObraCnoRaioX {
    /// O número do CNO.
    pub cno: String,
}

impl<C: Contexto> Comando<C> for ObraCnoRaioX {
    const NOME: &'static str = "obra_cno_raio_x";
    type Saida = Option<crate::raio_x::RaioXGravado>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        obras_cno::raio_x(&app.db().await?, &self.cno).await
    }
}

/// [F30-R03] A empresa responsável pela obra nas empresas do CRM (cadastra se ainda não está); devolve o id.
#[derive(Debug, Deserialize, TS)]
pub struct ObraCnoEmpresa {
    /// O número do CNO.
    pub cno: String,
}

impl<C: Contexto> Comando<C> for ObraCnoEmpresa {
    const NOME: &'static str = "obra_cno_empresa";
    type Saida = i64;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        obras_cno::empresa(&app.db().await?, &self.cno).await
    }
}
