//! As fontes públicas do lugar da obra (fase 22): a data da foto de satélite e as fotos antigas (Esri), o município
//! (IBGE), a altitude (OpenTopoData) e o endereço do ponto (OpenStreetMap). Todas gratuitas e sem chave.
//!
//! Cada fonte tem duas partes: o pedido (precisa de internet) e a leitura da resposta (`ler_*`, função pura, testada
//! com respostas guardadas em `testes.rs`). Uma fonte que falha não derruba as outras: quem chama junta os avisos.

use super::{FotoSatelite, Municipio};
use chrono::{DateTime, NaiveDate};
use eng_plataforma::erro::{Erro, Resultado};
use serde_json::Value;
use std::time::Duration;

/// A lista das versões do arquivo de imagens do Esri (Wayback): cada versão é uma foto do mundo numa data.
pub const WAYBACK_CONFIG: &str =
    "https://s3-us-west-2.amazonaws.com/config.maptiles.arcgis.com/waybackconfig.json";
/// As camadas de metadados que valem para o ponto da obra, da mais fina para a mais grossa: 15 cm, 30 cm, 60 cm,
/// 1,2 m e 2,4 m. A primeira com resposta é a foto que aparece no zoom de obra.
const CAMADAS_METADADOS: [u8; 5] = [3, 4, 5, 6, 7];
/// O município pelo código do IBGE.
const IBGE_MUNICIPIO: &str = "https://servicodados.ibge.gov.br/api/v1/localidades/municipios";
/// A população residente do Censo 2022 (tabela 4709, variável 93).
const IBGE_POPULACAO: &str =
    "https://servicodados.ibge.gov.br/api/v3/agregados/4709/periodos/2022/variaveis/93";
/// A altitude do terreno pelo modelo SRTM de 30 m (uso público: até 1 pedido por segundo e 1.000 por dia).
const ALTITUDE: &str = "https://api.opentopodata.org/v1/srtm30m";
/// O endereço do ponto (o mesmo serviço do mapa de clientes, `eng_geo`).
const NOMINATIM_REVERSO: &str = "https://nominatim.openstreetmap.org/reverse";

/// O cliente HTTP das fontes, com o nome do programa (o OpenStreetMap pede) e um prazo curto: a ficha não trava.
pub fn cliente() -> Resultado<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent("Eng ERP (ficha da obra; github.com/EngenhariaDPG/ENG-CLAUDE)")
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| Erro::Regra(format!("Não consegui preparar o acesso à internet: {e}")))
}

/// Um pedido GET que devolve JSON; o erro já vem em português, com o nome da fonte.
pub async fn pedir_json(
    http: &reqwest::Client,
    fonte: &str,
    url: &str,
    consulta: &[(&str, String)],
) -> Resultado<Value> {
    let r = http
        .get(url)
        .query(consulta)
        .send()
        .await
        .map_err(|e| Erro::Regra(format!("Sem acesso a {fonte} (internet?): {e}")))?;
    if !r.status().is_success() {
        return Err(Erro::Regra(format!("{fonte} respondeu {}", r.status())));
    }
    r.json()
        .await
        .map_err(|e| Erro::Regra(format!("Resposta de {fonte} fora do esperado: {e}")))
}

// ---------------------------------------------------------------------------------------------------------------
// Esri: as versões do arquivo (Wayback) e a data da foto num ponto
// ---------------------------------------------------------------------------------------------------------------

/// Uma versão do arquivo de imagens do Esri.
#[derive(Debug, Clone, PartialEq)]
pub struct VersaoWayback {
    /// O número da versão (vai no endereço dos pedaços da imagem).
    pub numero: i64,
    /// A data em que o Esri publicou a versão (não é a data da foto).
    pub publicada: NaiveDate,
    /// O serviço de metadados desta versão (onde está a data de cada foto).
    pub metadados: String,
}

/// Lê a lista das versões, da mais velha para a mais nova. A data de publicação está no título
/// ("World Imagery (Wayback 2026-11-18)"); versão sem data ou sem metadados fica fora.
pub fn ler_versoes(v: &Value) -> Vec<VersaoWayback> {
    let mut l: Vec<VersaoWayback> = v
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(num, item)| {
            let titulo = item.get("itemTitle")?.as_str()?;
            let data = titulo.rsplit(' ').next()?.trim_end_matches(')');
            Some(VersaoWayback {
                numero: num.parse().ok()?,
                publicada: NaiveDate::parse_from_str(data, "%Y-%m-%d").ok()?,
                metadados: item.get("metadataLayerUrl")?.as_str()?.to_string(),
            })
        })
        .collect();
    l.sort_by_key(|x| x.publicada);
    l
}

/// As versões que valem a pena consultar para as fotos antigas: a primeira de cada ano e a última. Consultar as
/// quase 200 versões levaria minutos; uma por ano acha cada foto nova do ponto (o Esri troca a foto do lugar a
/// cada um ou dois anos).
pub fn amostra_por_ano(versoes: &[VersaoWayback]) -> Vec<VersaoWayback> {
    let mut l: Vec<VersaoWayback> = Vec::new();
    for v in versoes {
        if l.last().is_none_or(|u| {
            u.publicada.format("%Y").to_string() != v.publicada.format("%Y").to_string()
        }) {
            l.push(v.clone());
        }
    }
    if let (Some(ultima), Some(u)) = (versoes.last(), l.last()) {
        if ultima.numero != u.numero {
            l.push(ultima.clone());
        }
    }
    l
}

/// Lê a resposta de uma camada de metadados: a foto que cobre o ponto, ou nada. `SRC_DATE2` vem em milissegundos.
pub fn ler_foto(v: &Value) -> Resultado<Option<FotoSatelite>> {
    if let Some(e) = v.get("error") {
        return Err(Erro::Regra(format!(
            "o Esri respondeu: {}",
            e.get("message").and_then(Value::as_str).unwrap_or("erro")
        )));
    }
    let Some(a) = v
        .get("features")
        .and_then(Value::as_array)
        .and_then(|f| f.first())
        .and_then(|f| f.get("attributes"))
    else {
        return Ok(None);
    };
    let texto = |c: &str| {
        a.get(c)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(String::from)
    };
    let data = a
        .get("SRC_DATE2")
        .and_then(Value::as_i64)
        .and_then(DateTime::from_timestamp_millis)
        .map(|d| d.date_naive());
    Ok(Some(FotoSatelite {
        data,
        resolucao_m: a.get("SRC_RES").and_then(Value::as_f64),
        precisao_m: a.get("SRC_ACC").and_then(Value::as_f64),
        origem: texto("NICE_DESC"),
        produto: texto("NICE_NAME"),
        versao: None,
        versao_publicada: None,
    }))
}

/// A foto de satélite que cobre o ponto numa versão do arquivo: a camada mais fina com resposta.
pub async fn foto_na_versao(
    http: &reqwest::Client,
    v: &VersaoWayback,
    lat: f64,
    lon: f64,
) -> Resultado<Option<FotoSatelite>> {
    for camada in CAMADAS_METADADOS {
        let consulta = [
            ("geometry", format!("{lon},{lat}")),
            ("geometryType", "esriGeometryPoint".into()),
            ("inSR", "4326".into()),
            ("spatialRel", "esriSpatialRelIntersects".into()),
            (
                "outFields",
                "SRC_DATE2,SRC_RES,SRC_ACC,NICE_NAME,NICE_DESC".into(),
            ),
            ("returnGeometry", "false".into()),
            ("f", "json".into()),
        ];
        let url = format!("{}/{camada}/query", v.metadados);
        if let Some(mut f) = ler_foto(&pedir_json(http, "o Esri", &url, &consulta).await?)? {
            f.versao = Some(v.numero);
            f.versao_publicada = Some(v.publicada);
            return Ok(Some(f));
        }
    }
    Ok(None)
}

/// Junta as fotos achadas nas versões: uma por data de foto (fica a versão mais velha que já a tinha, para o
/// endereço dos pedaços), da mais nova para a mais velha. Foto sem data fica fora: não dá para dizer quando foi.
pub fn uma_por_data(fotos: Vec<FotoSatelite>) -> Vec<FotoSatelite> {
    let mut l: Vec<FotoSatelite> = Vec::new();
    for f in fotos.into_iter().filter(|f| f.data.is_some()) {
        if !l.iter().any(|x| x.data == f.data) {
            l.push(f);
        }
    }
    l.sort_by_key(|f| std::cmp::Reverse(f.data));
    l
}

// ---------------------------------------------------------------------------------------------------------------
// IBGE, altitude e endereço do ponto
// ---------------------------------------------------------------------------------------------------------------

/// Lê o município do IBGE (o nome, a UF e as regiões). A população vem de outro pedido ([`ler_populacao`]).
pub fn ler_municipio(v: &Value) -> Option<Municipio> {
    let micro = v.get("microrregiao");
    let meso = micro.and_then(|m| m.get("mesorregiao"));
    let uf = meso.and_then(|m| m.get("UF"));
    let nome = |x: Option<&Value>| {
        x.and_then(|y| y.get("nome"))
            .and_then(Value::as_str)
            .map(String::from)
    };
    Some(Municipio {
        codigo: v.get("id")?.as_i64()?,
        nome: v.get("nome")?.as_str()?.to_string(),
        uf: uf
            .and_then(|u| u.get("sigla"))
            .and_then(Value::as_str)
            .map(String::from),
        mesorregiao: nome(meso),
        regiao_imediata: nome(v.get("regiao-imediata")),
        populacao: None,
        ano_censo: None,
    })
}

/// Lê a população residente do Censo 2022 na resposta da tabela 4709.
pub fn ler_populacao(v: &Value) -> Option<i64> {
    v.get(0)?
        .get("resultados")?
        .get(0)?
        .get("series")?
        .get(0)?
        .get("serie")?
        .get("2022")?
        .as_str()?
        .parse()
        .ok()
}

/// O município pelo código, com a população do Censo 2022 (sem a população, o município vem assim mesmo).
pub async fn municipio(http: &reqwest::Client, codigo: i64) -> Resultado<Option<Municipio>> {
    let v = pedir_json(http, "o IBGE", &format!("{IBGE_MUNICIPIO}/{codigo}"), &[]).await?;
    let Some(mut m) = ler_municipio(&v) else {
        return Ok(None);
    };
    let pop = pedir_json(
        http,
        "o IBGE",
        IBGE_POPULACAO,
        &[("localidades", format!("N6[{codigo}]"))],
    )
    .await;
    if let Some(p) = pop.ok().as_ref().and_then(ler_populacao) {
        m.populacao = Some(p);
        m.ano_censo = Some(2022);
    }
    Ok(Some(m))
}

/// Lê a altitude (metros) da resposta do OpenTopoData.
pub fn ler_altitude(v: &Value) -> Option<f64> {
    v.get("results")?.get(0)?.get("elevation")?.as_f64()
}

/// A altitude do terreno no ponto.
pub async fn altitude(http: &reqwest::Client, lat: f64, lon: f64) -> Resultado<Option<f64>> {
    let v = pedir_json(
        http,
        "o OpenTopoData",
        ALTITUDE,
        &[("locations", format!("{lat},{lon}"))],
    )
    .await?;
    Ok(ler_altitude(&v))
}

/// Lê o endereço que o OpenStreetMap dá para o ponto.
pub fn ler_endereco(v: &Value) -> Option<String> {
    v.get("display_name")
        .and_then(Value::as_str)
        .map(String::from)
}

/// O endereço do ponto, pelo OpenStreetMap.
pub async fn endereco_do_ponto(
    http: &reqwest::Client,
    lat: f64,
    lon: f64,
) -> Resultado<Option<String>> {
    let consulta = [
        ("lat", lat.to_string()),
        ("lon", lon.to_string()),
        ("format", "jsonv2".into()),
        ("zoom", "18".into()),
        ("accept-language", "pt-BR".into()),
    ];
    Ok(ler_endereco(
        &pedir_json(http, "o OpenStreetMap", NOMINATIM_REVERSO, &consulta).await?,
    ))
}
