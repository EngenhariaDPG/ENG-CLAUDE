//! O cliente HTTP da porta de integração do Eng CRM (contrato v1, `docs/integracao/eng-erp-v1.md`):
//! cada pedido leva a chave no cabeçalho `Authorization: Bearer`. Erro de rede, chave errada ou
//! resposta fora do contrato viram um [`Erro::Regra`] com o texto para a tela.

use eng_plataforma::erro::{Erro, Resultado};
use eng_protocolo::integracao_v1::{
    AvisoErpV1, ClienteV1, EventosV1, InfoV1, LegadoV1, RecebimentoV1, ServicoV1,
};
use eng_protocolo::integracao_v2::{CatalogoV2, ContratosV2, RecebidoV2};
use serde::de::DeserializeOwned;
use std::time::Duration;

/// A conversa com um Eng CRM.
pub struct ClienteCrm {
    http: reqwest::Client,
    base: String,
    chave: String,
}

impl ClienteCrm {
    /// O cliente para o `endereco` (`http://computador:8794`) com a `chave`.
    pub fn novo(endereco: &str, chave: &str) -> Resultado<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| Erro::Regra(format!("Não consegui preparar a conexão: {e}")))?;
        Ok(Self {
            http,
            base: endereco.trim_end_matches('/').to_string(),
            chave: chave.to_string(),
        })
    }

    /// Trata a resposta: 200 com o JSON esperado; 401 é a chave; o resto, o texto do Eng CRM.
    async fn ler<T: DeserializeOwned>(
        &self,
        r: reqwest::Result<reqwest::Response>,
    ) -> Resultado<T> {
        let r = r.map_err(|e| {
            Erro::Regra(format!(
                "O Eng CRM não respondeu em {} (ele está aberto, com a integração ligada?): {e}",
                self.base
            ))
        })?;
        let status = r.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(Erro::Regra(
                "O Eng CRM recusou a chave (confira a chave na tela de integração dele)".into(),
            ));
        }
        let texto = r.text().await.unwrap_or_default();
        if !status.is_success() {
            let msg = serde_json::from_str::<serde_json::Value>(&texto)
                .ok()
                .and_then(|v| v["mensagem"].as_str().map(String::from))
                .unwrap_or(texto);
            return Err(Erro::Regra(format!("O Eng CRM respondeu {status}: {msg}")));
        }
        serde_json::from_str(&texto)
            .map_err(|e| Erro::Regra(format!("Resposta do Eng CRM fora do contrato v1: {e}")))
    }

    /// `GET` em `caminho` (com a chave).
    async fn get<T: DeserializeOwned>(&self, caminho: &str) -> Resultado<T> {
        let r = self
            .http
            .get(format!("{}{caminho}", self.base))
            .bearer_auth(&self.chave)
            .send()
            .await;
        self.ler(r).await
    }

    /// Quem é o Eng CRM do outro lado.
    pub async fn info(&self) -> Resultado<InfoV1> {
        self.get("/integracao/v1/info").await
    }

    /// Os dados da empresa no Eng CRM (CRM 2.40 em diante; o 2.39 responde 404).
    pub async fn escritorio(&self) -> Resultado<eng_protocolo::integracao_v1::EscritorioV1> {
        self.get("/integracao/v1/escritorio").await
    }

    /// Uma página de clientes (carga inicial).
    pub async fn clientes(&self, depois_id: i64, limite: i64) -> Resultado<Vec<ClienteV1>> {
        self.get(&format!(
            "/integracao/v1/clientes?depois_id={depois_id}&limite={limite}"
        ))
        .await
    }

    /// O catálogo de serviços.
    pub async fn servicos(&self) -> Resultado<Vec<ServicoV1>> {
        self.get("/integracao/v1/servicos").await
    }

    /// Os avisos depois de `depois`.
    pub async fn eventos(&self, depois: i64, limite: i64) -> Resultado<EventosV1> {
        self.get(&format!(
            "/integracao/v1/eventos?depois={depois}&limite={limite}"
        ))
        .await
    }

    /// O que sobrou do antigo Eng Gestão (Eng CRM 2.38).
    pub async fn legado(&self) -> Resultado<LegadoV1> {
        self.get("/integracao/v1/legado").await
    }

    /// Confirma até onde o ERP leu.
    pub async fn confirmar(&self, ate: i64) -> Resultado<()> {
        let r = self
            .http
            .post(format!("{}/integracao/v1/confirmar", self.base))
            .bearer_auth(&self.chave)
            .json(&serde_json::json!({ "ate": ate }))
            .send()
            .await;
        let _: serde_json::Value = self.ler(r).await.or_else(|e| match e {
            // a resposta pode vir vazia
            Erro::Regra(m) if m.contains("fora do contrato") => Ok(serde_json::Value::Null),
            outro => Err(outro),
        })?;
        Ok(())
    }

    /// `PUT` da v2 (ERP 1.6, fase 5): manda `corpo` em `caminho`. O CRM 2.43 ou mais velho não tem a
    /// rota e responde 404: devolve `None` e a conversa segue sem ela.
    async fn put_v2<C: serde::Serialize, T: DeserializeOwned>(
        &self,
        caminho: &str,
        corpo: &C,
    ) -> Resultado<Option<T>> {
        let r = self
            .http
            .put(format!("{}{caminho}", self.base))
            .bearer_auth(&self.chave)
            .json(corpo)
            .send()
            .await;
        if matches!(&r, Ok(x) if x.status() == reqwest::StatusCode::NOT_FOUND) {
            return Ok(None);
        }
        self.ler(r).await.map(Some)
    }

    /// Manda o catálogo inteiro do ERP (F5-R02). `None`: o CRM ainda não fala a v2.
    pub async fn catalogo(&self, c: &CatalogoV2) -> Resultado<Option<RecebidoV2>> {
        self.put_v2("/integracao/v2/catalogo", c).await
    }

    /// Manda os contratos ativos do ERP (F5-R05). `None`: o CRM ainda não fala a v2.
    pub async fn contratos(&self, c: &ContratosV2) -> Resultado<Option<RecebidoV2>> {
        self.put_v2("/integracao/v2/contratos", c).await
    }

    /// Manda os avisos do ERP (até 500).
    pub async fn avisos(&self, avisos: &[AvisoErpV1]) -> Resultado<Vec<RecebimentoV1>> {
        let r = self
            .http
            .post(format!("{}/integracao/v1/avisos", self.base))
            .bearer_auth(&self.chave)
            .json(avisos)
            .send()
            .await;
        self.ler(r).await
    }
}
