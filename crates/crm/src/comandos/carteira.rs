//! Comandos da carteira (módulo `crm`, ADR 0030): os números, a lista, editar um item e as
//! ações em lote (entregar, abrir renovação, não renova, indicação pedida).

use crate::carteira::{self, DadosItemCarteira, FiltroCarteira, ItemCarteira, ResultadoCarteira};
use chrono::NaiveDate;
use eng_plataforma::comando::{Comando, Feito, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos da carteira.
pub struct ComandosCarteira;

impl<C: Contexto> Modulo<C> for ComandosCarteira {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<CarteiraPainel>(nome);
        r.registrar::<CarteiraListar>(nome);
        r.registrar::<CarteiraEditar>(nome);
        r.registrar::<CarteiraEntregar>(nome);
        r.registrar::<CarteiraRenovar>(nome);
        r.registrar::<CarteiraNaoRenova>(nome);
        r.registrar::<CarteiraReabrir>(nome);
        r.registrar::<CarteiraAvaliar>(nome);
        r.registrar::<CarteiraIndicacao>(nome);
        r.registrar::<CarteiraArquivar>(nome);
        r.registrar::<CarteiraOfertas>(nome);
    }
}

/// Os números da carteira, quantos itens em cada aba e as ofertas para quem já é cliente.
#[derive(Debug, Deserialize, TS)]
pub struct CarteiraPainel {
    /// janela de "vencendo" em dias (padrão 90)
    #[ts(optional = nullable)]
    pub dias: Option<i64>,
}

impl<C: Contexto> Comando<C> for CarteiraPainel {
    const NOME: &'static str = "carteira_painel";
    type Saida = carteira::PainelCarteira;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        carteira::painel(&app.db().await?, self.dias.unwrap_or(90)).await
    }
}

/// Os itens da carteira com filtro.
#[derive(Debug, Deserialize, TS)]
pub struct CarteiraListar {
    /// filtro (aba, empresa, serviço, texto)
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<FiltroCarteira>")]
    pub filtro: FiltroCarteira,
}

impl<C: Contexto> Comando<C> for CarteiraListar {
    const NOME: &'static str = "carteira_listar";
    type Saida = Vec<ItemCarteira>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        carteira::listar(&app.db().await?, &self.filtro).await
    }
}

/// Edita um item (descrição, recorrência, valor mensal, validade, entrega, vencimento).
#[derive(Debug, Deserialize, TS)]
pub struct CarteiraEditar {
    /// id do item
    pub id: i64,
    /// o que mudou
    pub dados: DadosItemCarteira,
}

impl<C: Contexto> Comando<C> for CarteiraEditar {
    const NOME: &'static str = "carteira_editar";
    type Saida = ItemCarteira;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        carteira::editar(&app.db().await?, self.id, self.dados).await
    }
}

/// Marca os itens (seleção em `filtro.ids` ou todos os do filtro) como entregues na data.
#[derive(Debug, Deserialize, TS)]
pub struct CarteiraEntregar {
    /// quais itens
    pub filtro: FiltroCarteira,
    /// data da entrega
    pub em: NaiveDate,
}

impl<C: Contexto> Comando<C> for CarteiraEntregar {
    const NOME: &'static str = "carteira_entregar";
    type Saida = ResultadoCarteira;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let ids = carteira::ids_do_lote(&db, &self.filtro).await?;
        carteira::entregar(&db, &ids, self.em).await
    }
}

/// Abre a renovação dos itens: uma oportunidade no funil para cada um.
#[derive(Debug, Deserialize, TS)]
pub struct CarteiraRenovar {
    /// quais itens
    pub filtro: FiltroCarteira,
}

impl<C: Contexto> Comando<C> for CarteiraRenovar {
    const NOME: &'static str = "carteira_renovar";
    type Saida = ResultadoCarteira;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let ids = carteira::ids_do_lote(&db, &self.filtro).await?;
        carteira::renovar(&db, &ids).await
    }
}

/// O cliente não vai renovar estes itens.
#[derive(Debug, Deserialize, TS)]
pub struct CarteiraNaoRenova {
    /// quais itens
    pub filtro: FiltroCarteira,
    /// por quê
    #[ts(optional = nullable)]
    pub motivo: Option<String>,
}

impl<C: Contexto> Comando<C> for CarteiraNaoRenova {
    const NOME: &'static str = "carteira_nao_renova";
    type Saida = ResultadoCarteira;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let ids = carteira::ids_do_lote(&db, &self.filtro).await?;
        carteira::nao_renova(&db, &ids, self.motivo).await
    }
}

/// Volta o item para "entregue" (renovação perdida ou "não renova" desfeito).
#[derive(Debug, Deserialize, TS)]
pub struct CarteiraReabrir {
    /// id do item
    pub id: i64,
}

impl<C: Contexto> Comando<C> for CarteiraReabrir {
    const NOME: &'static str = "carteira_reabrir";
    type Saida = ItemCarteira;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        carteira::voltar_para_entregue(&app.db().await?, self.id).await
    }
}

/// A avaliação do cliente (0 a 10).
#[derive(Debug, Deserialize, TS)]
pub struct CarteiraAvaliar {
    /// id do item
    pub id: i64,
    /// nota de 0 a 10
    pub nota: i16,
    /// o que o cliente disse
    #[ts(optional = nullable)]
    pub obs: Option<String>,
    /// o cliente autorizou usar o que disse como depoimento
    #[ts(optional = nullable)]
    pub depoimento: Option<bool>,
}

impl<C: Contexto> Comando<C> for CarteiraAvaliar {
    const NOME: &'static str = "carteira_avaliar";
    type Saida = ItemCarteira;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        carteira::avaliar(
            &app.db().await?,
            self.id,
            self.nota,
            self.obs,
            self.depoimento.unwrap_or(false),
        )
        .await
    }
}

/// Anota que o pedido de indicação foi feito.
#[derive(Debug, Deserialize, TS)]
pub struct CarteiraIndicacao {
    /// quais itens
    pub filtro: FiltroCarteira,
}

impl<C: Contexto> Comando<C> for CarteiraIndicacao {
    const NOME: &'static str = "carteira_indicacao";
    type Saida = ResultadoCarteira;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let ids = carteira::ids_do_lote(&db, &self.filtro).await?;
        carteira::indicacao_pedida(&db, &ids).await
    }
}

/// Arquiva o item (continua guardado).
#[derive(Debug, Deserialize, TS)]
pub struct CarteiraArquivar {
    /// id do item
    pub id: i64,
}

impl<C: Contexto> Comando<C> for CarteiraArquivar {
    const NOME: &'static str = "carteira_arquivar";
    type Saida = Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        carteira::arquivar(&app.db().await?, self.id).await?;
        Ok(Feito { ok: true })
    }
}

/// Serviços relacionados para oferecer a quem já é cliente.
#[derive(Debug, Deserialize, TS)]
pub struct CarteiraOfertas {
    /// só este cliente
    #[ts(optional = nullable)]
    pub empresa_id: Option<i64>,
}

impl<C: Contexto> Comando<C> for CarteiraOfertas {
    const NOME: &'static str = "carteira_ofertas";
    type Saida = Vec<carteira::OfertaRelacionada>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        carteira::ofertas(&app.db().await?, self.empresa_id).await
    }
}
