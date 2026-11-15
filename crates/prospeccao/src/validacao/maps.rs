//! Google Maps (Places API New): consulta com a chave do escritório, contador do mês e
//! limpeza dos dados guardados depois de 30 dias (termos do Google).

use super::*;

pub(super) fn mes_atual() -> String {
    db::hoje().format("%Y-%m").to_string()
}

/// Consultas ao Maps feitas neste mês.
pub async fn uso_maps(db: &Db) -> Resultado<i64> {
    let v = eng_sistema::parametros::ler(db, &chave_uso()).await?;
    Ok(v.and_then(|x| x.parse().ok()).unwrap_or(0))
}

pub(super) async fn contar_maps(db: &Db) -> Resultado<()> {
    eng_sistema::parametros::somar(db, &chave_uso(), 1).await?;
    Ok(())
}

/// Chave do contador de consultas do mês no `parametro`.
fn chave_uso() -> String {
    format!("maps_uso:{}", mes_atual())
}

pub(super) const CAMPOS_MAPS: &str =
    "places.id,places.displayName,places.formattedAddress,places.nationalPhoneNumber,\
places.internationalPhoneNumber,places.websiteUri,places.businessStatus";

/// Uma busca no Places API (New) — Text Search.
pub async fn buscar_maps(
    http: &reqwest::Client,
    cfg: &ConfigValidacao,
    consulta: &str,
) -> Resultado<Vec<Value>> {
    let url = format!(
        "{}/v1/places:searchText",
        cfg.maps_url.trim_end_matches('/')
    );
    let r = http
        .post(&url)
        .header("X-Goog-Api-Key", cfg.maps_chave.trim())
        .header("X-Goog-FieldMask", CAMPOS_MAPS)
        .json(&json!({
            "textQuery": consulta,
            "languageCode": "pt-BR",
            "regionCode": "BR",
            "pageSize": 5,
        }))
        .send()
        .await
        .map_err(|e| Erro::Regra(format!("Google Maps: {e}")))?;
    let status = r.status();
    let v: Value = r.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        let msg = v["error"]["message"].as_str().unwrap_or("sem detalhes");
        return Err(Erro::Regra(match status.as_u16() {
            400 | 403 if msg.to_lowercase().contains("api key") || msg.contains("API_KEY") => {
                format!("Google Maps recusou a chave: {msg}")
            }
            403 => format!(
                "Google Maps: acesso negado ({msg}). Confira se a Places API (New) está ativada no projeto da chave"
            ),
            429 => "Google Maps: limite de consultas do Google atingido; tente mais tarde".into(),
            c => format!("Google Maps respondeu {c}: {msg}"),
        }));
    }
    Ok(v["places"].as_array().cloned().unwrap_or_default())
}

/// Escolhe, entre os lugares do Maps, o que é a empresa (nome + cidade, ou mesmo telefone).
pub(super) fn escolher_lugar<'a>(
    lugares: &'a [Value],
    lead: &Lead,
    fones: &[String],
) -> Option<&'a Value> {
    let mut palavras = palavras_nome(&lead.razao_social);
    if let Some(f) = &lead.nome_fantasia {
        for p in palavras_nome(f) {
            if !palavras.contains(&p) {
                palavras.push(p);
            }
        }
    }
    let cidade = lead.cidade.as_deref().map(normalizar).unwrap_or_default();
    let chaves: Vec<String> = fones.iter().filter_map(|t| chave_telefone(t)).collect();
    let mut melhor: Option<(i32, &Value)> = None;
    for l in lugares {
        let nome = normalizar(l["displayName"]["text"].as_str().unwrap_or(""));
        let endereco = normalizar(l["formattedAddress"].as_str().unwrap_or(""));
        let acertos = palavras
            .iter()
            .filter(|p| nome.contains(p.as_str()))
            .count() as i32;
        let na_cidade = !cidade.is_empty() && endereco.contains(&cidade);
        let mesmo_fone = l["nationalPhoneNumber"]
            .as_str()
            .and_then(chave_telefone)
            .is_some_and(|k| chaves.contains(&k));
        let ok = mesmo_fone || (acertos >= 1 && (na_cidade || cidade.is_empty()));
        if !ok {
            continue;
        }
        let pontos = acertos * 10 + if na_cidade { 5 } else { 0 } + if mesmo_fone { 30 } else { 0 };
        if melhor.is_none_or(|(p, _)| pontos > p) {
            melhor = Some((pontos, l));
        }
    }
    melhor.map(|(_, l)| l)
}

pub(super) fn http() -> Resultado<reqwest::Client> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(20))
        .user_agent(eng_sistema::navegador::AGENTE)
        .build()
        .map_err(|e| Erro::Regra(format!("HTTP: {e}")))
}

/// Guarda o lugar que a pesquisa leu na página do Google Maps (sem a API), se for a empresa:
/// a validação o usa como se viesse da chave (e não gasta consulta nos 30 dias seguintes).
pub async fn maps_da_pagina(db: &Db, lead_id: i64, lugares: &[Value]) -> Resultado<bool> {
    let lead = campanha::lead_buscar(db, lead_id).await?;
    let fones: Vec<String> = [&lead.telefone1, &lead.telefone2]
        .into_iter()
        .flatten()
        .cloned()
        .collect();
    let Some(info) = escolher_lugar(lugares, &lead, &fones).map(|l| info_do_lugar(l, db::agora()))
    else {
        return Ok(false);
    };
    Leads::gravar_maps(db, lead_id, &info).await?;
    Ok(true)
}

fn info_do_lugar(l: &Value, agora: NaiveDateTime) -> InfoMaps {
    InfoMaps {
        place_id: l["id"].as_str().unwrap_or("").into(),
        nome: l["displayName"]["text"].as_str().map(String::from),
        endereco: l["formattedAddress"].as_str().map(String::from),
        telefone: l["nationalPhoneNumber"]
            .as_str()
            .or(l["internationalPhoneNumber"].as_str())
            .and_then(normalizar_telefone),
        site: l["websiteUri"].as_str().map(String::from),
        situacao: l["businessStatus"].as_str().map(String::from),
        consultado_em: agora,
        nao_achou: false,
    }
}

/// Consulta o Maps para o lead (respeitando o limite do mês). `Ok(None)` = não consultou.
pub(super) async fn consultar_maps(
    db: &Db,
    http: &reqwest::Client,
    cfg: &ConfigValidacao,
    lead: &Lead,
    avisos: &mut Vec<String>,
) -> Resultado<Option<InfoMaps>> {
    if !cfg.maps_configurado() {
        return Ok(None);
    }
    let usado = uso_maps(db).await?;
    if usado >= cfg.maps_limite_mes as i64 {
        avisos.push(format!(
            "Limite do Google Maps deste mês atingido ({usado} consultas); validado sem o Maps"
        ));
        return Ok(None);
    }
    let consulta = format!(
        "{} {} {}",
        lead.nome(),
        lead.cidade.clone().unwrap_or_default(),
        lead.uf.clone().unwrap_or_default()
    );
    contar_maps(db).await?;
    let lugares = match buscar_maps(http, cfg, consulta.trim()).await {
        Ok(l) => l,
        Err(e) => {
            avisos.push(e.to_string());
            return Ok(None);
        }
    };
    let fones: Vec<String> = [&lead.telefone1, &lead.telefone2]
        .into_iter()
        .flatten()
        .cloned()
        .collect();
    let agora = db::agora();
    Ok(Some(match escolher_lugar(&lugares, lead, &fones) {
        Some(l) => info_do_lugar(l, agora),
        None => InfoMaps {
            consultado_em: agora,
            nao_achou: true,
            ..Default::default()
        },
    }))
}

/// Os termos do Google não permitem guardar os dados do Maps por mais de 30 dias:
/// depois disso fica só o identificador do lugar.
pub async fn limpar_maps_antigos(db: &Db) -> Resultado<u64> {
    Leads::expirar_maps(db).await
}

pub(super) fn maps_do_lead(v: Option<Value>) -> Option<InfoMaps> {
    let v = v?;
    if v["expirado"].as_bool() == Some(true) {
        return None;
    }
    serde_json::from_value(v).ok()
}

pub(super) fn url_maps(m: &InfoMaps) -> String {
    // lido da página do Maps: o identificador já é o endereço do lugar
    if m.place_id.starts_with("https://") {
        return m.place_id.clone();
    }
    format!(
        "https://www.google.com/maps/place/?q=place_id:{}",
        m.place_id
    )
}

/// Situação da validação (Configurações e tela da campanha).
/// Uso do Google Maps na validação.
#[derive(Debug, Clone, Serialize, TS)]
pub struct StatusMaps {
    /// há uma chave da API salva?
    pub maps_configurado: bool,
    /// consultas feitas neste mês
    pub maps_uso_mes: i64,
    /// limite de consultas por mês
    pub maps_limite_mes: u32,
    /// a validação usa o Maps sozinha?
    pub maps_automatico: bool,
}

/// Uso do Google Maps neste mês e a configuração.
pub async fn status(db: &Db, cfg: &ConfigValidacao) -> Resultado<StatusMaps> {
    Ok(StatusMaps {
        maps_configurado: cfg.maps_configurado(),
        maps_uso_mes: uso_maps(db).await?,
        maps_limite_mes: cfg.maps_limite_mes,
        maps_automatico: cfg.maps_automatico,
    })
}

/// Um lugar devolvido pelo Maps no teste da chave.
#[derive(Debug, Clone, Serialize, TS)]
pub struct LugarMaps {
    /// nome do lugar
    pub nome: Option<String>,
    /// endereço formatado
    pub endereco: Option<String>,
    /// telefone, no formato nacional
    pub telefone: Option<String>,
}

/// Resultado do teste da chave do Maps.
#[derive(Debug, Clone, Serialize, TS)]
pub struct TesteMaps {
    /// a chave funcionou
    pub ok: bool,
    /// os três primeiros lugares achados
    pub resultados: Vec<LugarMaps>,
}

/// Testa a chave do Maps com uma consulta (conta no limite do mês).
pub async fn testar_maps(db: &Db, cfg: &ConfigValidacao, consulta: &str) -> Resultado<TesteMaps> {
    if !cfg.maps_configurado() {
        return Err(Erro::Regra("Cole a chave da API do Google primeiro".into()));
    }
    contar_maps(db).await?;
    let l = buscar_maps(&http()?, cfg, consulta).await?;
    let texto = |v: &Value| v.as_str().map(String::from);
    Ok(TesteMaps {
        ok: true,
        resultados: l
            .iter()
            .take(3)
            .map(|x| LugarMaps {
                nome: texto(&x["displayName"]["text"]),
                endereco: texto(&x["formattedAddress"]),
                telefone: texto(&x["nationalPhoneNumber"]),
            })
            .collect(),
    })
}
