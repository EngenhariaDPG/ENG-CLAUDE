//! Comandos do Eng ERP como dono do catálogo e do preço (2.44, fase 5 do acabamento,
//! `docs/acabamento/fase-5.md`): a conferência do catálogo (F5-R01), os contratos ativos do ERP na
//! carteira (F5-R05) e o orçamento do ERP na oportunidade (F5-R04). Com a integração desligada, a
//! conferência diz que o CRM é o dono e as listas vêm vazias ou antigas (F5-R08).

use crate::catalogo::erp::{self as catalogo_erp, ConferenciaCatalogo};
use crate::integracao::v2_repositorio::{ContratoDoErp, OrcamentoDoErp};
use crate::integracao::v2;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos do ERP dono.
pub struct ComandosErp;

impl<C: Contexto> Modulo<C> for ComandosErp {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<CatalogoConferencia>(nome);
        r.registrar::<CatalogoJuntar>(nome);
        r.registrar::<ErpContratos>(nome);
        r.registrar::<ErpOrcamento>(nome);
        r.registrar::<ErpAbrir>(nome);
    }
}

/// A conferência do catálogo: quem é o dono, os pares de mesmo nome e os serviços do CRM sem par.
#[derive(Debug, Deserialize, TS)]
pub struct CatalogoConferencia {}

impl<C: Contexto> Comando<C> for CatalogoConferencia {
    const NOME: &'static str = "catalogo_conferencia";
    type Saida = ConferenciaCatalogo;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        catalogo_erp::conferencia(&app.db().await?, app.config().await.integracao.ativo).await
    }
}

/// Junta um serviço do CRM ao do ERP de mesmo nome (o do CRM fica arquivado com a ligação).
#[derive(Debug, Deserialize, TS)]
pub struct CatalogoJuntar {
    /// o serviço do CRM
    pub crm: i64,
    /// a cópia do serviço do ERP
    pub erp: i64,
}

impl<C: Contexto> Comando<C> for CatalogoJuntar {
    const NOME: &'static str = "catalogo_juntar";
    type Saida = ConferenciaCatalogo;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let ligada = app.config().await.integracao.ativo;
        catalogo_erp::juntar(&app.db().await?, ligada, self.crm, self.erp).await
    }
}

/// Os contratos ativos do Eng ERP (de uma empresa, se pedido), só para ler.
#[derive(Debug, Deserialize, TS)]
pub struct ErpContratos {
    /// só os desta empresa
    #[ts(optional = nullable)]
    pub empresa_id: Option<i64>,
}

impl<C: Contexto> Comando<C> for ErpContratos {
    const NOME: &'static str = "erp_contratos";
    type Saida = Vec<ContratoDoErp>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        // desligada, a carteira é só a do CRM (F5-R08)
        if !app.config().await.integracao.ativo {
            return Ok(vec![]);
        }
        v2::contratos(&app.db().await?, self.empresa_id).await
    }
}

/// O último orçamento do Eng ERP da oportunidade (o valor e a situação).
#[derive(Debug, Deserialize, TS)]
pub struct ErpOrcamento {
    /// a oportunidade
    pub oportunidade_id: i64,
}

impl<C: Contexto> Comando<C> for ErpOrcamento {
    const NOME: &'static str = "erp_orcamento";
    type Saida = Option<OrcamentoDoErp>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        v2::orcamento(&app.db().await?, self.oportunidade_id).await
    }
}

/// Abre o Eng ERP numa tela (F5-R07): a ficha do cliente (`/clientes/do-crm/:id`, pelo id daqui), um
/// contrato (`/contratos/:id`, pelo id de lá) ou o catálogo (`/catalogo`). Recusa outros caminhos e
/// quando o Eng ERP não está instalado neste computador.
#[derive(Debug, Deserialize, TS)]
pub struct ErpAbrir {
    /// a tela do Eng ERP
    pub rota: String,
}

/// As telas do Eng ERP que o CRM pode abrir.
fn rota_permitida(r: &str) -> bool {
    let numero = |resto: &str| !resto.is_empty() && resto.chars().all(|c| c.is_ascii_digit());
    r == "/catalogo"
        || r.strip_prefix("/clientes/do-crm/").is_some_and(numero)
        || r.strip_prefix("/contratos/").is_some_and(numero)
}

impl<C: Contexto> Comando<C> for ErpAbrir {
    const NOME: &'static str = "erp_abrir";
    type Saida = ();
    async fn executar(self, _app: &C) -> Resultado<Self::Saida> {
        if !rota_permitida(&self.rota) {
            return Err(eng_plataforma::Erro::Regra(format!("Tela do Eng ERP desconhecida: {}", self.rota)));
        }
        eng_protocolo::abrir_o_outro(&self.rota).map_err(|e| eng_plataforma::Erro::Regra(e.mensagem))
    }
}

#[cfg(test)]
mod testes {
    use super::rota_permitida;

    /// [F5-R07] O CRM só abre a ficha do cliente, um contrato ou o catálogo do Eng ERP.
    #[test]
    fn f5_r07_rotas_que_o_crm_abre_no_erp() {
        assert!(rota_permitida("/clientes/do-crm/12"));
        assert!(rota_permitida("/contratos/3"));
        assert!(rota_permitida("/catalogo"));
        assert!(!rota_permitida("/clientes/do-crm/"));
        assert!(!rota_permitida("/clientes/do-crm/12;rm"));
        assert!(!rota_permitida("/config"));
    }
}
