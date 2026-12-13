//! O lugar da obra (fase 22 do acabamento, `docs/acabamento/fase-22.md`): o ponto no mapa (F22-R01), a imagem de
//! satélite com a data da foto (F22-R02) de mais de um fornecedor (F22-R03), as fotos antigas do ponto (F22-R04) e
//! os dados públicos do lugar (F22-R05). O Raio-X da obra (F22-R06) fica em [`raio_x`].
//!
//! O ponto é o do GPS da obra (fase 15). Sem ele, o ERP procura o endereço no OpenStreetMap e grava o ponto achado,
//! com auditoria, como qualquer mudança da obra. O que as fontes dizem fica guardado (`lugar_obra`): a ficha abre
//! sem internet e só consulta de novo quando a pessoa pede ou quando o ponto muda.

pub mod fontes;
pub mod fornecedores;
pub mod raio_x;
pub mod repositorio;
#[cfg(test)]
mod testes;
pub mod vizinhanca;

use crate::modelo::DadosObra;
use crate::obras;
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::config::ConfigMapas;
use eng_sistema::db::Db;
use fontes::VersaoWayback;
use futures_util::{stream, StreamExt};
use repositorio::Lugares;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use ts_rs::TS;

/// Uma foto de satélite do ponto, com o que o fornecedor diz dela (F22-R02).
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, PartialEq)]
pub struct FotoSatelite {
    /// O dia em que a foto foi tirada (nada = o fornecedor não informa).
    #[ts(optional = nullable)]
    pub data: Option<NaiveDate>,
    /// O tamanho de um pixel no chão, em metros.
    #[ts(optional = nullable)]
    pub resolucao_m: Option<f64>,
    /// A precisão da posição da foto, em metros.
    #[ts(optional = nullable)]
    pub precisao_m: Option<f64>,
    /// De quem é a foto (Vantor, Maxar, Airbus).
    #[ts(optional = nullable)]
    pub origem: Option<String>,
    /// O produto do fornecedor ("Vivid Advanced").
    #[ts(optional = nullable)]
    pub produto: Option<String>,
    /// A versão do arquivo do Esri que tem esta foto (para mostrar a foto antiga no mapa).
    #[ts(optional = nullable)]
    pub versao: Option<i64>,
    /// Quando o Esri publicou essa versão.
    #[ts(optional = nullable)]
    pub versao_publicada: Option<NaiveDate>,
}

/// O município do IBGE (F22-R05).
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, PartialEq)]
pub struct Municipio {
    /// O código do IBGE (7 algarismos).
    pub codigo: i64,
    /// O nome.
    pub nome: String,
    /// A UF.
    #[ts(optional = nullable)]
    pub uf: Option<String>,
    /// A mesorregião ("Zona da Mata").
    #[ts(optional = nullable)]
    pub mesorregiao: Option<String>,
    /// A região imediata.
    #[ts(optional = nullable)]
    pub regiao_imediata: Option<String>,
    /// A população residente no censo.
    #[ts(optional = nullable)]
    pub populacao: Option<i64>,
    /// O ano do censo da população.
    #[ts(optional = nullable)]
    pub ano_censo: Option<i32>,
}

/// Os dados públicos do lugar (F22-R05).
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, PartialEq)]
pub struct DadosPublicos {
    /// O município da obra.
    #[ts(optional = nullable)]
    pub municipio: Option<Municipio>,
    /// A altitude do terreno no ponto, em metros (SRTM 30 m).
    #[ts(optional = nullable)]
    pub altitude_m: Option<f64>,
    /// O endereço que o OpenStreetMap dá para o ponto.
    #[ts(optional = nullable)]
    pub endereco_osm: Option<String>,
    /// O prédio no ponto, com a área do contorno (fase 23, F23-R08).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub predio: Option<eng_fontes::predio::Predio>,
    /// As obras federais em execução na cidade: (total, as primeiras) (fase 23, F23-R01).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub obras_federais: Option<(u64, Vec<eng_fontes::obrasgov::ObraFederal>)>,
    /// Os diários oficiais que citam o número do CNO: (total, os mais novos) (fase 23, F23-R02).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub diarios: Option<(u64, Vec<eng_fontes::diarios::Mencao>)>,
    /// Os atos do Diário Oficial de Juiz de Fora que citam o número do CNO (fase 24, F24-R07; só obras de JF).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub atos_jf: Option<Vec<eng_fontes::diario_jf::AtoJf>>,
}

/// Tudo do lugar da obra para a ficha.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, PartialEq)]
pub struct LugarDaObra {
    /// O ponto da obra (latitude, longitude); nada = sem GPS e sem endereço achado.
    #[ts(optional = nullable)]
    pub ponto: Option<(f64, f64)>,
    /// A foto atual do Esri no ponto, com a data (F22-R02).
    #[ts(optional = nullable)]
    pub foto: Option<FotoSatelite>,
    /// Os dados públicos (F22-R05).
    pub publicos: DadosPublicos,
    /// Quando a foto e os dados públicos foram consultados.
    #[ts(optional = nullable)]
    pub consultado_em: Option<NaiveDateTime>,
    /// As fotos antigas, uma por data, da mais nova para a mais velha (F22-R04).
    pub antigas: Vec<FotoSatelite>,
    /// Quando as fotos antigas foram buscadas (nada = ainda não).
    #[ts(optional = nullable)]
    pub antigas_em: Option<NaiveDateTime>,
    /// O que não deu para consultar (uma fonte fora do ar não derruba as outras).
    pub avisos: Vec<String>,
}

/// Uma camada de satélite para o mapa da tela (F22-R03).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct CamadaSatelite {
    /// `esri`, `mapbox` ou `google`.
    pub fornecedor: String,
    /// O endereço dos pedaços, com `{z}`, `{x}` e `{y}`.
    pub url: String,
    /// O aviso de direitos, no canto do mapa.
    pub atribuicao: String,
    /// O maior zoom que o fornecedor tem.
    pub zoom_maximo: u8,
    /// A data da foto quando é o próprio fornecedor que a dá (o Google: só o ano).
    #[ts(optional = nullable)]
    pub data_texto: Option<String>,
}

/// Um fornecedor nas configurações: se tem chave e se ela é obrigatória.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct FornecedorSatelite {
    /// `esri`, `mapbox` ou `google`.
    pub codigo: String,
    /// O nome.
    pub nome: String,
    /// Já tem chave guardada.
    pub tem_chave: bool,
    /// Só funciona com chave.
    pub chave_obrigatoria: bool,
}

/// As configurações do satélite para a tela (as chaves não vão para a tela, só se existem).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ConfigSatelite {
    /// O fornecedor padrão.
    pub fornecedor: String,
    /// Os fornecedores.
    pub fornecedores: Vec<FornecedorSatelite>,
}

/// As configurações para a tela.
pub fn config_para_tela(cfg: &ConfigMapas) -> ConfigSatelite {
    ConfigSatelite {
        fornecedor: cfg.fornecedor.clone(),
        fornecedores: fornecedores::FORNECEDORES
            .iter()
            .map(|(c, n)| FornecedorSatelite {
                codigo: (*c).into(),
                nome: (*n).into(),
                tem_chave: !fornecedores::chave(cfg, c).is_empty(),
                chave_obrigatoria: *c != "esri",
            })
            .collect(),
    }
}

/// Grava o fornecedor padrão e as chaves: chave `None` fica como está; vazia apaga.
pub fn mudar_config(
    cfg: &mut ConfigMapas,
    fornecedor: &str,
    chaves: &[(String, Option<String>)],
) -> Resultado<()> {
    if !fornecedores::FORNECEDORES.iter().any(|f| f.0 == fornecedor) {
        return Err(Erro::validacao(
            "fornecedor",
            "Fornecedor de satélite desconhecido",
        ));
    }
    cfg.fornecedor = fornecedor.into();
    for (f, k) in chaves {
        let Some(k) = k else { continue };
        let k = k.trim().to_string();
        match f.as_str() {
            "esri" => cfg.esri_chave = k,
            "mapbox" => cfg.mapbox_chave = k,
            "google" => cfg.google_chave = k,
            _ => {
                return Err(Erro::validacao(
                    "fornecedor",
                    "Fornecedor de satélite desconhecido",
                ))
            }
        }
    }
    Ok(())
}

/// O ponto gravado na obra.
fn ponto_da_obra(d: &DadosObra) -> Option<(f64, f64)> {
    Some((d.latitude?, d.longitude?))
}

/// O que está guardado do lugar, se foi consultado no mesmo ponto; senão, só o ponto.
pub async fn ver(db: &Db, obra_id: i64) -> Resultado<LugarDaObra> {
    let obra = obras::ver(db, obra_id).await?;
    let ponto = ponto_da_obra(&obra.resumo.dados);
    let guardado = Lugares::ler(db, obra_id).await?;
    Ok(
        match guardado.and_then(|(v, _)| serde_json::from_value::<LugarDaObra>(v).ok()) {
            Some(l) if l.ponto.is_some() && l.ponto == ponto => l,
            _ => LugarDaObra {
                ponto,
                ..Default::default()
            },
        },
    )
}

/// Confere e grava o ponto da obra (F22-R01: o clique no mapa ou o endereço achado), com auditoria.
pub async fn mudar_ponto(db: &Db, obra_id: i64, lat: f64, lon: f64) -> Resultado<LugarDaObra> {
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return Err(Erro::validacao("ponto", "O ponto está fora do mapa"));
    }
    let mut d = obras::ver(db, obra_id).await?.resumo.dados;
    // seis casas: uns 10 cm, mais que a precisão de um GPS de celular
    d.latitude = Some((lat * 1e6).round() / 1e6);
    d.longitude = Some((lon * 1e6).round() / 1e6);
    let mut tx = db.begin().await?;
    obras::salvar_na_transacao(&mut tx, Some(obra_id), d).await?;
    tx.commit().await?;
    ver(db, obra_id).await
}

/// Procura o endereço da obra no OpenStreetMap e grava o ponto (F22-R01). `Ok(false)` = não achou.
async fn ponto_pelo_endereco(db: &Db, obra_id: i64, d: &DadosObra) -> Resultado<bool> {
    let e = eng_geo::Endereco {
        logradouro: d.endereco.as_deref(),
        cidade: d.cidade.as_deref(),
        uf: d.uf.as_deref(),
        ..Default::default()
    };
    if !e.procuravel() {
        return Ok(false);
    }
    let http = eng_geo::cliente_http("Eng ERP")?;
    match eng_geo::localizar(&http, &e).await? {
        Some(p) => mudar_ponto(db, obra_id, p.lat, p.lon).await.map(|_| true),
        None => Ok(false),
    }
}

/// As versões do arquivo do Esri, guardadas por um dia (a lista tem uns 40 kB e muda a cada mês).
async fn versoes(http: &reqwest::Client) -> Resultado<Vec<VersaoWayback>> {
    static GUARDADAS: Mutex<Option<(Instant, Vec<VersaoWayback>)>> = Mutex::new(None);
    if let Some((quando, l)) = GUARDADAS.lock().map(|g| g.clone()).ok().flatten() {
        if quando.elapsed() < Duration::from_secs(86_400) {
            return Ok(l);
        }
    }
    let l =
        fontes::ler_versoes(&fontes::pedir_json(http, "Esri", fontes::WAYBACK_CONFIG, &[]).await?);
    if l.is_empty() {
        return Err(Erro::Regra("O Esri não mandou a lista das imagens".into()));
    }
    if let Ok(mut g) = GUARDADAS.lock() {
        *g = Some((Instant::now(), l.clone()));
    }
    Ok(l)
}

/// Junta um resultado de fonte: o valor, ou o aviso na lista.
fn ou_aviso<T>(r: Resultado<Option<T>>, fonte: &str, avisos: &mut Vec<String>) -> Option<T> {
    r.unwrap_or_else(|e| {
        avisos.push(format!("{fonte}: {e}"));
        None
    })
}

/// Consulta de novo a foto atual e os dados públicos (F22-R02, F22-R05). Sem ponto, tenta o endereço antes.
pub async fn atualizar(db: &Db, obra_id: i64) -> Resultado<LugarDaObra> {
    let mut lugar = ver(db, obra_id).await?;
    let d = obras::ver(db, obra_id).await?.resumo.dados;
    let mut avisos = Vec::new();
    if lugar.ponto.is_none() {
        match ponto_pelo_endereco(db, obra_id, &d).await {
            Ok(true) => lugar = ver(db, obra_id).await?,
            Ok(false) => avisos.push("Sem o ponto da obra: o endereço não foi achado no mapa. Clique no mapa para marcar.".into()),
            Err(e) => avisos.push(format!("A busca do endereço: {e}")),
        }
    }
    let http = fontes::cliente()?;
    // o município vem da cidade e da UF da obra, que valem mesmo sem o ponto
    let codigo = d
        .cidade
        .as_deref()
        .zip(d.uf.as_deref())
        .and_then(|(c, u)| eng_geo::codigo_ibge(c, u));
    let mut publicos = DadosPublicos::default();
    if let Some(c) = codigo {
        publicos.municipio = ou_aviso(fontes::municipio(&http, c).await, "O IBGE", &mut avisos);
    }
    let mut foto = None;
    if let Some((lat, lon)) = lugar.ponto {
        foto = match versoes(&http).await {
            Ok(v) => ou_aviso(
                fontes::foto_na_versao(&http, v.last().expect("lista não vazia"), lat, lon).await,
                "A data da foto",
                &mut avisos,
            ),
            Err(e) => ou_aviso::<FotoSatelite>(Err(e), "A data da foto", &mut avisos),
        };
        publicos.altitude_m = ou_aviso(
            fontes::altitude(&http, lat, lon).await,
            "A altitude",
            &mut avisos,
        );
        publicos.endereco_osm = ou_aviso(
            fontes::endereco_do_ponto(&http, lat, lon).await,
            "O endereço do ponto",
            &mut avisos,
        );
    }
    // fase 23: o prédio no ponto, as obras federais da cidade e os diários que citam o CNO
    vizinhanca::consultar(&d, lugar.ponto, &mut publicos, &mut avisos).await;
    let novo = LugarDaObra {
        foto,
        publicos,
        avisos,
        ..lugar
    };
    guardar(db, obra_id, novo).await
}

/// Busca as fotos antigas do ponto no arquivo do Esri (F22-R04): uma versão por ano, quatro pedidos de cada vez.
pub async fn buscar_antigas(db: &Db, obra_id: i64) -> Resultado<LugarDaObra> {
    let lugar = ver(db, obra_id).await?;
    let Some((lat, lon)) = lugar.ponto else {
        return Err(Erro::Regra(
            "Marque o ponto da obra no mapa antes de buscar as fotos antigas".into(),
        ));
    };
    let http = fontes::cliente()?;
    let amostra = fontes::amostra_por_ano(&versoes(&http).await?);
    // cada pedido leva a sua cópia do cliente e da versão (o comando roda em outra tarefa e não pode emprestar)
    let respostas: Vec<Resultado<Option<FotoSatelite>>> = stream::iter(amostra.clone())
        .map(|v| {
            let http = http.clone();
            async move { fontes::foto_na_versao(&http, &v, lat, lon).await }
        })
        .buffer_unordered(4)
        .collect()
        .await;
    let falhas = respostas.iter().filter(|r| r.is_err()).count();
    let fotos = fontes::uma_por_data(
        respostas
            .into_iter()
            .filter_map(|r| r.ok().flatten())
            .collect(),
    );
    if fotos.is_empty() && falhas > 0 {
        return Err(Erro::Regra(
            "O arquivo de imagens do Esri não respondeu: tente de novo daqui a pouco".into(),
        ));
    }
    let mut avisos = lugar.avisos.clone();
    if falhas > 0 {
        avisos.push(format!(
            "{falhas} de {} consultas às fotos antigas falharam: pode faltar alguma data",
            amostra.len()
        ));
    }
    let novo = LugarDaObra {
        antigas: fotos,
        antigas_em: Some(chrono::Local::now().naive_local()),
        avisos,
        ..lugar
    };
    guardar(db, obra_id, novo).await
}

/// Guarda o lugar consultado e devolve com a hora da consulta.
async fn guardar(db: &Db, obra_id: i64, mut l: LugarDaObra) -> Resultado<LugarDaObra> {
    l.consultado_em = Some(chrono::Local::now().naive_local());
    let mut tx = db.begin().await?;
    let json = serde_json::to_value(&l)
        .map_err(|e| Erro::Regra(format!("Não consegui guardar o lugar da obra: {e}")))?;
    Lugares::gravar(&mut tx, obra_id, &json).await?;
    tx.commit().await?;
    Ok(l)
}

/// A camada de satélite do fornecedor pedido (sem pedido, o padrão das configurações) para o ponto (F22-R03).
pub async fn camada(
    cfg: &ConfigMapas,
    fornecedor: Option<&str>,
    ponto: Option<(f64, f64)>,
) -> Resultado<CamadaSatelite> {
    match fornecedor.unwrap_or(cfg.fornecedor.as_str()) {
        "mapbox" => fornecedores::mapbox(cfg),
        "google" => fornecedores::google(&fontes::cliente()?, cfg, ponto).await,
        _ => Ok(fornecedores::esri(cfg)),
    }
}
