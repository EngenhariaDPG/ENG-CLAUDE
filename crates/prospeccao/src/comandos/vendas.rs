//! Comandos do funil de vendas: oportunidades, atividades, metas, previsão e revisão comercial
//! (módulo `crm`, os que só dependem deste crate; etapa 5 da ADR 0022).

use crate::vendas;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos de `crm` que moram neste crate.
pub struct Vendas;

impl<C: Contexto> Modulo<C> for Vendas {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<MetaVer>(nome);
        r.registrar::<Previsao>(nome);
        r.registrar::<VendasTaxas>(nome);
        r.registrar::<RevisaoComercial>(nome);
        r.registrar::<MetaDefinir>(nome);
        r.registrar::<VendasCanais>(nome);
    }
}

/// Meta de vendas do mês, com o realizado e o previsto.
#[derive(Debug, Deserialize, TS)]
pub struct MetaVer {
    /// mês no formato AAAA-MM; vazio é o corrente
    #[ts(optional = nullable)]
    pub mes: Option<String>,
}

impl<C: Contexto> Comando<C> for MetaVer {
    const NOME: &'static str = "meta_ver";
    type Saida = crate::vendas::MetaMes;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::meta_mes(&app.db().await?, self.mes).await
    }
}

/// Previsão de entrada para 30, 60 e 90 dias.
#[derive(Debug, Deserialize, TS)]
pub struct Previsao {}

impl<C: Contexto> Comando<C> for Previsao {
    const NOME: &'static str = "previsao";
    type Saida = Vec<crate::vendas::JanelaPrevisao>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::previsao(&app.db().await?).await
    }
}

/// Taxas históricas (com padrões quando ainda não há dados suficientes).
#[derive(Debug, Deserialize, TS)]
pub struct VendasTaxas {}

impl<C: Contexto> Comando<C> for VendasTaxas {
    const NOME: &'static str = "vendas_taxas";
    type Saida = crate::vendas::Taxas;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::taxas(&app.db().await?).await
    }
}

/// Revisão comercial da semana (segunda-feira): tudo numa tela.
#[derive(Debug, Deserialize, TS)]
pub struct RevisaoComercial {}

impl<C: Contexto> Comando<C> for RevisaoComercial {
    const NOME: &'static str = "revisao_comercial";
    type Saida = crate::vendas::Revisao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::revisao(&app.db().await?, &app.config().await.vendas).await
    }
}

/// Números por canal (ativa, inbound, indicação, licitação, carteira) nos últimos dias (ADR 0036).
#[derive(Debug, Deserialize, TS)]
pub struct VendasCanais {
    /// quantos dias para trás (padrão 90)
    #[ts(optional = nullable)]
    pub dias: Option<i64>,
}

impl<C: Contexto> Comando<C> for VendasCanais {
    const NOME: &'static str = "vendas_canais";
    type Saida = Vec<crate::vendas::canais::NumerosCanal>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::canais::por_canal(&app.db().await?, self.dias.unwrap_or(90)).await
    }
}

/// Define a meta de vendas do mês e devolve o mês com a meta nova.
#[derive(Debug, Deserialize, TS)]
pub struct MetaDefinir {
    /// mês no formato AAAA-MM
    pub mes: String,
    /// valor da meta (R$)
    #[ts(as = "eng_plataforma::comando::Numero")]
    pub valor: rust_decimal::Decimal,
}

impl<C: Contexto> Comando<C> for MetaDefinir {
    const NOME: &'static str = "meta_definir";
    type Saida = vendas::MetaMes;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        vendas::meta_definir(&db, &self.mes, self.valor).await?;
        vendas::meta_mes(&db, Some(self.mes)).await
    }
}
