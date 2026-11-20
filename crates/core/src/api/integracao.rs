//! Integração com o Eng ERP no `App` (ADR 0039): a configuração da porta, a chave, a situação para
//! a tela e as chamadas que a porta de integração (`eng-servidor`) faz. As regras moram em
//! `eng_crm::integracao`; aqui só se junta a configuração e o banco.

use super::App;
use crate::erro::Resultado;
use eng_crm::integracao::{self as integ, AvisoErpV1, SituacaoIntegracao};
use eng_sistema::config::ConfigIntegracao;
use serde::Serialize;
use ts_rs::TS;

/// Como o servidor HTTP deixou a porta de integração.
#[derive(Debug, Clone, Default, Serialize, TS, PartialEq)]
pub struct EstadoPorta {
    /// Endereço em que está ouvindo ("0.0.0.0:8794"); vazio = fechada.
    pub ouvindo: Option<String>,
    /// Erro ao abrir (porta em uso…).
    pub erro: Option<String>,
}

/// A integração na tela (Configurações → Integração com o Eng ERP).
#[derive(Debug, Clone, Serialize, TS)]
pub struct IntegracaoTela {
    /// A configuração (com a chave, para copiar no ERP).
    pub config: ConfigIntegracao,
    /// A porta como está agora.
    pub porta: EstadoPorta,
    /// Endereços para configurar no ERP.
    pub enderecos: Vec<String>,
    /// Avisos pendentes, último contato, avisos recebidos (vazio sem banco).
    pub situacao: Option<SituacaoIntegracao>,
}

/// O endereço deste computador na rede local (para mostrar no ERP), se houver.
fn ip_na_rede() -> Option<String> {
    // "conectar" um socket UDP não manda nada: só escolhe a interface de saída
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then(|| ip.to_string())
}

impl App {
    /// A configuração da integração (a porta lê a cada pedido: trocar a chave vale na hora).
    pub async fn integracao_config(&self) -> ConfigIntegracao {
        self.config.read().await.integracao.clone()
    }

    /// O servidor HTTP anota como deixou a porta.
    pub fn anotar_porta_integracao(&self, e: EstadoPorta) {
        if let Ok(mut p) = self.porta_integracao.lock() {
            *p = e;
        }
    }

    fn porta_agora(&self) -> EstadoPorta {
        self.porta_integracao
            .lock()
            .map(|p| p.clone())
            .unwrap_or_default()
    }

    /// A integração para a tela.
    pub(crate) async fn integracao_tela(&self) -> Resultado<IntegracaoTela> {
        let config = self.integracao_config().await;
        let mut enderecos = vec![format!("http://127.0.0.1:{}", config.porta)];
        if config.na_rede {
            if let Some(ip) = ip_na_rede() {
                enderecos.push(format!("http://{ip}:{}", config.porta));
            }
        }
        let situacao = match self.db().await {
            Ok(db) => Some(integ::situacao(&db).await?),
            Err(_) => None,
        };
        Ok(IntegracaoTela {
            config,
            porta: self.porta_agora(),
            enderecos,
            situacao,
        })
    }

    /// Liga ou desliga a porta, troca a porta e se aceita a rede; ao ligar sem chave, gera uma.
    pub(crate) async fn integracao_salvar(
        &self,
        ativo: bool,
        porta: u16,
        na_rede: bool,
    ) -> Resultado<IntegracaoTela> {
        if porta < 1024 {
            return Err(crate::Erro::validacao("porta", "Porta de 1024 a 65535"));
        }
        {
            let mut c = self.config.write().await;
            c.integracao.ativo = ativo;
            c.integracao.porta = porta;
            c.integracao.na_rede = na_rede;
            if ativo && c.integracao.chave.len() < 32 {
                c.integracao.chave = eng_protocolo::gerar_token();
            }
            c.salvar()?;
        }
        self.integracao_tela().await
    }

    /// Gera uma chave nova (a antiga para de valer na hora: o ERP precisa da nova).
    pub(crate) async fn integracao_nova_chave(&self) -> Resultado<IntegracaoTela> {
        {
            let mut c = self.config.write().await;
            c.integracao.chave = eng_protocolo::gerar_token();
            c.salvar()?;
        }
        self.integracao_tela().await
    }

    /// `GET /integracao/v1/info`.
    pub async fn integracao_info(&self) -> Resultado<integ::InfoV1> {
        let db = self.db().await?;
        integ::anotar_contato(&db).await?;
        integ::info(&db, crate::VERSAO).await
    }

    /// `GET /integracao/v1/eventos`.
    pub async fn integracao_eventos(
        &self,
        depois: i64,
        limite: i64,
    ) -> Resultado<integ::EventosV1> {
        let db = self.db().await?;
        integ::anotar_contato(&db).await?;
        integ::eventos(&db, depois, limite).await
    }

    /// `POST /integracao/v1/confirmar`.
    pub async fn integracao_confirmar(&self, ate: i64) -> Resultado<()> {
        integ::confirmar(&self.db().await?, ate).await
    }

    /// `GET /integracao/v1/clientes`.
    pub async fn integracao_clientes(
        &self,
        depois_id: i64,
        limite: i64,
    ) -> Resultado<Vec<integ::ClienteV1>> {
        let db = self.db().await?;
        integ::anotar_contato(&db).await?;
        integ::clientes(&db, depois_id, limite).await
    }

    /// `GET /integracao/v1/servicos`.
    pub async fn integracao_servicos(&self) -> Resultado<Vec<integ::ServicoV1>> {
        integ::servicos(&self.db().await?).await
    }

    /// `GET /integracao/v1/vendas`.
    pub async fn integracao_vendas(
        &self,
        desde: chrono::NaiveDate,
    ) -> Resultado<Vec<integ::VendaV1>> {
        integ::vendas_desde(&self.db().await?, desde).await
    }

    /// `GET /integracao/v1/escritorio` (2.40): os dados da empresa, para o ERP trazer.
    pub async fn integracao_escritorio(
        &self,
    ) -> Resultado<eng_protocolo::integracao_v1::EscritorioV1> {
        let db = self.db().await?;
        integ::anotar_contato(&db).await?;
        integ::escritorio(&db).await
    }

    /// `GET /integracao/v1/legado` (2.38, ADR 0043): o que sobrou do antigo Eng Gestão.
    pub async fn integracao_legado(&self) -> Resultado<integ::LegadoV1> {
        integ::legado(&self.db().await?).await
    }

    /// `PUT /integracao/v2/catalogo` (2.44, F5-R02): o catálogo inteiro do ERP.
    pub async fn integracao_v2_catalogo(
        &self,
        c: eng_protocolo::integracao_v2::CatalogoV2,
    ) -> Resultado<eng_protocolo::integracao_v2::RecebidoV2> {
        eng_crm::catalogo::erp::receber(&self.db().await?, c).await
    }

    /// `PUT /integracao/v2/contratos` (2.44, F5-R05): os contratos ativos do ERP.
    pub async fn integracao_v2_contratos(
        &self,
        c: eng_protocolo::integracao_v2::ContratosV2,
    ) -> Resultado<eng_protocolo::integracao_v2::RecebidoV2> {
        integ::v2::receber_contratos(&self.db().await?, c).await
    }

    /// `POST /integracao/v1/avisos`.
    pub async fn integracao_receber(
        &self,
        avisos: Vec<AvisoErpV1>,
    ) -> Resultado<Vec<integ::RecebimentoV1>> {
        integ::entrada::receber(&self.db().await?, avisos).await
    }
}
