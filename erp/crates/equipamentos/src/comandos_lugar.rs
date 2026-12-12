//! Os comandos do lugar da obra e do Raio-X da obra (fase 22, `docs/acabamento/fase-22.md`). Todos começam por
//! `obra_`: o mapa e o satélite (F22-R01 a F22-R03), as fotos antigas (F22-R04), os dados públicos (F22-R05), o
//! Raio-X (F22-R06) e as configurações do satélite.

use crate::lugar::raio_x::{self, RaioXObraGravado};
use crate::lugar::{self, fontes, fornecedores, CamadaSatelite, ConfigSatelite, LugarDaObra};
use eng_plataforma::comando::{Comando, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Registra os comandos deste arquivo no módulo `nome`.
pub fn registrar<C: Contexto>(r: &mut Registro<C>, nome: &'static str) {
    r.registrar::<ObraLugar>(nome);
    r.registrar::<ObraLugarAtualizar>(nome);
    r.registrar::<ObraLugarAntigas>(nome);
    r.registrar::<ObraLugarPonto>(nome);
    r.registrar::<ObraSatelite>(nome);
    r.registrar::<ObraSateliteConfig>(nome);
    r.registrar::<ObraSateliteConfigSalvar>(nome);
    r.registrar::<ObraSateliteTestar>(nome);
    r.registrar::<ObraRaioX>(nome);
    r.registrar::<ObraRaioXGerar>(nome);
}

/// O lugar guardado da obra (abre sem internet).
#[derive(Debug, Deserialize, TS)]
pub struct ObraLugar {
    /// A obra.
    pub obra_id: i64,
}

impl<C: Contexto> Comando<C> for ObraLugar {
    const NOME: &'static str = "obra_lugar";
    type Saida = LugarDaObra;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        lugar::ver(&app.db().await?, self.obra_id).await
    }
}

/// Consulta de novo a data da foto e os dados públicos (sem ponto, procura o endereço antes).
#[derive(Debug, Deserialize, TS)]
pub struct ObraLugarAtualizar {
    /// A obra.
    pub obra_id: i64,
}

impl<C: Contexto> Comando<C> for ObraLugarAtualizar {
    const NOME: &'static str = "obra_lugar_atualizar";
    type Saida = LugarDaObra;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        lugar::atualizar(&app.db().await?, self.obra_id).await
    }
}

/// Busca as fotos antigas do ponto (F22-R04).
#[derive(Debug, Deserialize, TS)]
pub struct ObraLugarAntigas {
    /// A obra.
    pub obra_id: i64,
}

impl<C: Contexto> Comando<C> for ObraLugarAntigas {
    const NOME: &'static str = "obra_lugar_antigas";
    type Saida = LugarDaObra;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        lugar::buscar_antigas(&app.db().await?, self.obra_id).await
    }
}

/// Marca o ponto da obra (o clique no mapa, F22-R01), com auditoria.
#[derive(Debug, Deserialize, TS)]
pub struct ObraLugarPonto {
    /// A obra.
    pub obra_id: i64,
    /// A latitude.
    pub lat: f64,
    /// A longitude.
    pub lon: f64,
}

impl<C: Contexto> Comando<C> for ObraLugarPonto {
    const NOME: &'static str = "obra_lugar_ponto";
    type Saida = LugarDaObra;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        lugar::mudar_ponto(&app.db().await?, self.obra_id, self.lat, self.lon).await
    }
}

/// A camada de satélite para o mapa (F22-R03): o fornecedor pedido, ou o padrão; com a obra, a data do Google.
#[derive(Debug, Deserialize, TS)]
pub struct ObraSatelite {
    /// `esri`, `mapbox` ou `google`; vazio = o padrão das configurações.
    #[ts(optional = nullable)]
    pub fornecedor: Option<String>,
    /// A obra (para o Google dizer o ano da foto no ponto).
    #[ts(optional = nullable)]
    pub obra_id: Option<i64>,
    /// Uma versão antiga do arquivo do Esri (F22-R04); vazio = a imagem atual.
    #[ts(optional = nullable)]
    pub versao: Option<i64>,
}

impl<C: Contexto> Comando<C> for ObraSatelite {
    const NOME: &'static str = "obra_satelite";
    type Saida = CamadaSatelite;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        if let Some(v) = self.versao {
            return Ok(fornecedores::esri_antiga(v));
        }
        let ponto = match self.obra_id {
            Some(id) => lugar::ver(&app.db().await?, id).await?.ponto,
            None => None,
        };
        lugar::camada(&app.config().await.mapas, self.fornecedor.as_deref(), ponto).await
    }
}

/// As configurações do satélite (sem as chaves: só se cada uma existe).
#[derive(Debug, Deserialize, TS)]
pub struct ObraSateliteConfig {}

impl<C: Contexto> Comando<C> for ObraSateliteConfig {
    const NOME: &'static str = "obra_satelite_config";
    type Saida = ConfigSatelite;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        Ok(lugar::config_para_tela(&app.config().await.mapas))
    }
}

/// Grava o fornecedor padrão e as chaves (`None` fica como está; vazio apaga).
#[derive(Debug, Deserialize, TS)]
pub struct ObraSateliteConfigSalvar {
    /// O fornecedor padrão.
    pub fornecedor: String,
    /// A chave do Esri.
    #[ts(optional = nullable)]
    pub esri: Option<String>,
    /// A chave do Mapbox.
    #[ts(optional = nullable)]
    pub mapbox: Option<String>,
    /// A chave do Google.
    #[ts(optional = nullable)]
    pub google: Option<String>,
}

impl<C: Contexto> Comando<C> for ObraSateliteConfigSalvar {
    const NOME: &'static str = "obra_satelite_config_salvar";
    type Saida = ConfigSatelite;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let chaves = [
            ("esri".to_string(), self.esri),
            ("mapbox".into(), self.mapbox),
            ("google".into(), self.google),
        ];
        // confere antes de gravar: o fornecedor desconhecido não chega ao disco
        lugar::mudar_config(&mut app.config().await.mapas, &self.fornecedor, &chaves)?;
        let mut erro = None;
        let cfg = app
            .mudar_config(|c| {
                if let Err(e) = lugar::mudar_config(&mut c.mapas, &self.fornecedor, &chaves) {
                    erro = Some(e);
                }
            })
            .await?;
        if let Some(e) = erro {
            return Err(e);
        }
        Ok(lugar::config_para_tela(&cfg.mapas))
    }
}

/// Testa o fornecedor com a chave guardada (F22-R03).
#[derive(Debug, Deserialize, TS)]
pub struct ObraSateliteTestar {
    /// `esri`, `mapbox` ou `google`.
    pub fornecedor: String,
}

impl<C: Contexto> Comando<C> for ObraSateliteTestar {
    const NOME: &'static str = "obra_satelite_testar";
    type Saida = String;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        fornecedores::testar(
            &fontes::cliente()?,
            &app.config().await.mapas,
            &self.fornecedor,
        )
        .await
    }
}

/// O último Raio-X da obra (F22-R06).
#[derive(Debug, Deserialize, TS)]
pub struct ObraRaioX {
    /// A obra.
    pub obra_id: i64,
}

impl<C: Contexto> Comando<C> for ObraRaioX {
    const NOME: &'static str = "obra_raio_x";
    type Saida = Option<RaioXObraGravado>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        raio_x::ultimo(&app.db().await?, self.obra_id).await
    }
}

/// Gera o Raio-X da obra: com a IA local quando `ia` e ela está pronta; senão, por regras.
#[derive(Debug, Deserialize, TS)]
pub struct ObraRaioXGerar {
    /// A obra.
    pub obra_id: i64,
    /// Usar a IA local.
    pub ia: bool,
}

impl<C: Contexto> Comando<C> for ObraRaioXGerar {
    const NOME: &'static str = "obra_raio_x_gerar";
    type Saida = RaioXObraGravado;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let cfg = app.config().await;
        raio_x::gerar(&app.db().await?, &app.ia(), &cfg.ia, self.obra_id, self.ia).await
    }
}
