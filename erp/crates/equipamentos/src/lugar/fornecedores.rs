//! Os fornecedores da imagem de satélite (fase 22, F22-R03): Esri (o padrão, sem chave), Mapbox (chave gratuita) e
//! Google (chave com cartão). Cada um vira uma [`CamadaSatelite`]: o endereço dos pedaços da imagem que o mapa da
//! tela (Leaflet) carrega, o aviso de direitos e, quando o fornecedor dá, a data da foto (F22-R02).
//!
//! Trocar de fornecedor, ou pôr um novo, é só aqui e na lista da tela; a ficha da obra não muda (a regra da fase 17:
//! o que depende de um serviço de fora fica trocável).

use super::fontes::pedir_json;
use super::CamadaSatelite;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::config::ConfigMapas;
use serde_json::{json, Value};

/// Os fornecedores, na ordem da tela: (código, nome).
pub const FORNECEDORES: [(&str, &str); 3] =
    [("esri", "Esri"), ("mapbox", "Mapbox"), ("google", "Google")];

/// A imagem atual do Esri, sem chave.
const ESRI_ABERTO: &str =
    "https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}";
/// A mesma imagem pela conta do Esri (com a chave da conta gratuita).
const ESRI_CONTA: &str = "https://ibasemaps-api.arcgis.com/arcgis/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}";
/// Uma versão antiga do arquivo do Esri (Wayback); `{versao}` é o número dela.
const ESRI_ANTIGA: &str =
    "https://wayback.maptiles.arcgis.com/arcgis/rest/services/World_Imagery/WMTS/1.0.0/default028mm/MapServer/tile/{versao}/{z}/{y}/{x}";
/// O satélite do Mapbox.
const MAPBOX: &str = "https://api.mapbox.com/v4/mapbox.satellite/{z}/{x}/{y}@2x.jpg90";
/// O Google: abre uma sessão e pede os pedaços com ela.
const GOOGLE_SESSAO: &str = "https://tile.googleapis.com/v1/createSession";
const GOOGLE_PEDACOS: &str = "https://tile.googleapis.com/v1/2dtiles/{z}/{x}/{y}";
const GOOGLE_AREA: &str = "https://tile.googleapis.com/tile/v1/viewport";

/// O nome do fornecedor para a tela.
pub fn nome(codigo: &str) -> &'static str {
    FORNECEDORES
        .iter()
        .find(|f| f.0 == codigo)
        .map(|f| f.1)
        .unwrap_or("Esri")
}

/// A chave guardada do fornecedor (vazia = sem chave).
pub fn chave<'a>(cfg: &'a ConfigMapas, fornecedor: &str) -> &'a str {
    match fornecedor {
        "esri" => cfg.esri_chave.trim(),
        "mapbox" => cfg.mapbox_chave.trim(),
        "google" => cfg.google_chave.trim(),
        _ => "",
    }
}

/// A camada atual do Esri: com a chave da conta, pela conta; sem ela, pelo endereço aberto.
pub fn esri(cfg: &ConfigMapas) -> CamadaSatelite {
    let k = chave(cfg, "esri");
    CamadaSatelite {
        fornecedor: "esri".into(),
        url: if k.is_empty() {
            ESRI_ABERTO.into()
        } else {
            format!("{ESRI_CONTA}?token={k}")
        },
        atribuicao: "Imagens: Esri, Vantor, Earthstar Geographics e comunidade GIS".into(),
        zoom_maximo: 19,
        data_texto: None,
    }
}

/// A camada de uma versão antiga do Esri (F22-R04).
pub fn esri_antiga(versao: i64) -> CamadaSatelite {
    CamadaSatelite {
        fornecedor: "esri".into(),
        url: ESRI_ANTIGA.replace("{versao}", &versao.to_string()),
        atribuicao: "Imagens antigas: Esri World Imagery Wayback".into(),
        zoom_maximo: 19,
        data_texto: None,
    }
}

/// A camada do Mapbox (a chave é obrigatória). O Mapbox não informa a data da foto.
pub fn mapbox(cfg: &ConfigMapas) -> Resultado<CamadaSatelite> {
    let k = obrigatoria(cfg, "mapbox")?;
    Ok(CamadaSatelite {
        fornecedor: "mapbox".into(),
        url: format!("{MAPBOX}?access_token={k}"),
        atribuicao: "© Mapbox © OpenStreetMap © Maxar".into(),
        zoom_maximo: 19,
        data_texto: None,
    })
}

/// A chave do fornecedor, ou o erro que explica onde pôr.
fn obrigatoria<'a>(cfg: &'a ConfigMapas, fornecedor: &str) -> Resultado<&'a str> {
    let k = chave(cfg, fornecedor);
    if k.is_empty() {
        return Err(Erro::Regra(format!(
            "O {} precisa de uma chave: ponha em Configurações, Mapas e satélite",
            nome(fornecedor)
        )));
    }
    Ok(k)
}

/// O ano (ou os anos) do aviso de direitos do Google ("Imagens ©2024 Airbus, Maxar Technologies" → "2024").
/// O Google não dá o dia da foto; o ano do aviso é o mais perto que ele informa (F22-R02).
pub fn anos_do_aviso(aviso: &str) -> Option<String> {
    let mut anos: Vec<&str> = aviso
        .split(|c: char| !c.is_ascii_digit())
        .filter(|t| t.len() == 4 && (t.starts_with("19") || t.starts_with("20")))
        .collect();
    anos.sort_unstable();
    anos.dedup();
    (!anos.is_empty()).then(|| anos.join(", "))
}

/// A camada do Google: abre a sessão do satélite e lê o aviso de direitos na área da obra (para o ano da foto).
/// Sem o ponto, vem sem o ano.
pub async fn google(
    http: &reqwest::Client,
    cfg: &ConfigMapas,
    ponto: Option<(f64, f64)>,
) -> Resultado<CamadaSatelite> {
    let k = obrigatoria(cfg, "google")?;
    let r = http
        .post(GOOGLE_SESSAO)
        .query(&[("key", k)])
        .json(&json!({"mapType": "satellite", "language": "pt-BR", "region": "BR"}))
        .send()
        .await
        .map_err(|e| Erro::Regra(format!("Sem acesso ao Google (internet?): {e}")))?;
    if !r.status().is_success() {
        return Err(Erro::Regra(format!(
            "O Google recusou a chave ({}): confira se a Map Tiles API está ligada no projeto",
            r.status()
        )));
    }
    let v: Value = r
        .json()
        .await
        .map_err(|e| Erro::Regra(format!("Resposta do Google fora do esperado: {e}")))?;
    let sessao = v
        .get("session")
        .and_then(Value::as_str)
        .ok_or_else(|| Erro::Regra("O Google não abriu a sessão do satélite".into()))?
        .to_string();
    let mut data_texto = None;
    if let Some((lat, lon)) = ponto {
        let d = 0.002; // uns 200 m em volta do ponto
        let consulta = [
            ("session", sessao.clone()),
            ("key", k.to_string()),
            ("zoom", "18".into()),
            ("north", (lat + d).to_string()),
            ("south", (lat - d).to_string()),
            ("east", (lon + d).to_string()),
            ("west", (lon - d).to_string()),
        ];
        if let Ok(a) = pedir_json(http, "o Google", GOOGLE_AREA, &consulta).await {
            data_texto = a
                .get("copyright")
                .and_then(Value::as_str)
                .and_then(anos_do_aviso)
                .map(|anos| format!("Foto de {anos} (o Google só informa o ano)"));
        }
    }
    Ok(CamadaSatelite {
        fornecedor: "google".into(),
        url: format!("{GOOGLE_PEDACOS}?session={sessao}&key={k}"),
        atribuicao: "Imagens © Google".into(),
        zoom_maximo: 20,
        data_texto,
    })
}

/// Testa o fornecedor (F22-R03): pede um pedaço do mundo inteiro (zoom 0). `Ok` com o texto para a tela.
pub async fn testar(
    http: &reqwest::Client,
    cfg: &ConfigMapas,
    fornecedor: &str,
) -> Resultado<String> {
    let camada = match fornecedor {
        "google" => google(http, cfg, None).await?,
        "mapbox" => mapbox(cfg)?,
        _ => esri(cfg),
    };
    let url = camada
        .url
        .replace("{z}", "0")
        .replace("{x}", "0")
        .replace("{y}", "0");
    let r = http.get(&url).send().await.map_err(|e| {
        Erro::Regra(format!(
            "Sem acesso ao {} (internet?): {e}",
            nome(fornecedor)
        ))
    })?;
    if !r.status().is_success() {
        return Err(Erro::Regra(format!(
            "O {} respondeu {}: confira a chave",
            nome(fornecedor),
            r.status()
        )));
    }
    Ok(format!(
        "O {} respondeu: a imagem de satélite está funcionando",
        nome(fornecedor)
    ))
}
