//! Licenças ambientais de Minas Gerais (Semad, camada `ide_2101_mg_empreendimentos_licenciados_pto`
//! do GeoServer da IDE-Sisema, WFS em JSON, sem chave): atividade pela DN Copam 217, classe,
//! modalidade, emissão e validade.
//!
//! A camada guarda o CNPJ como número: uns vêm inteiros, outros arredondados (só os 6 primeiros
//! dígitos valem, o resto é zero). O Eng guarda o que vale (inteiro ou prefixo) e, quando é
//! prefixo, confere o município. Pessoa física (CPF) fica de fora.

use super::ler_data_br;
use super::repositorio::{LicencaSemad, Semad};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_plataforma::texto::normalizar;
use eng_sistema::db::Db;
use serde_json::Value;

const URL: &str = "https://geoserver.meioambiente.mg.gov.br/ows?service=WFS&version=2.0.0&request=GetFeature&typeNames=IDE:ide_2101_mg_empreendimentos_licenciados_pto&outputFormat=application/json&propertyName=n_solicit,cpf_cnpj,nome_pf_pj,mun_solic,cod_atvpri,des_atvpri,classe,modl_licen,data_emiss,data_val,link";

/// O que vale do CNPJ da camada: inteiro, ou o prefixo quando veio arredondado (7 zeros ou mais
/// no fim). `None` para CPF e para número curto demais.
pub fn prefixo_cnpj(bruto: &str) -> Option<String> {
    let d = eng_plataforma::texto::so_digitos(bruto);
    if d.len() < 13 || d.len() > 14 {
        return None; // CPF (11) ou número que não dá para usar
    }
    let d = format!("{d:0>14}");
    let sem_zeros = d.trim_end_matches('0');
    if d.len() - sem_zeros.len() < 7 {
        return Some(d);
    }
    (sem_zeros.len() >= 5).then(|| sem_zeros.to_string())
}

/// As licenças da resposta do WFS.
pub fn ler(v: &Value) -> Vec<LicencaSemad> {
    let txt = |p: &Value, k: &str| {
        p[k].as_str()
            .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|s| !s.is_empty())
    };
    v["features"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|f| {
                    let p = &f["properties"];
                    let bruto = match &p["cpf_cnpj"] {
                        Value::String(s) => s.clone(),
                        Value::Number(n) => n.to_string(),
                        _ => return None,
                    };
                    Some(LicencaSemad {
                        solicitacao: txt(p, "n_solicit")?.chars().take(40).collect(),
                        cnpj_prefixo: prefixo_cnpj(&bruto)?,
                        nome: txt(p, "nome_pf_pj").map(|s| s.chars().take(250).collect()),
                        municipio: txt(p, "mun_solic").map(|s| s.chars().take(120).collect()),
                        codigo_atividade: Some(
                            txt(p, "cod_atvpri")
                                .unwrap_or_default()
                                .chars()
                                .take(20)
                                .collect(),
                        ),
                        atividade: txt(p, "des_atvpri").map(|s| s.chars().take(500).collect()),
                        classe: p["classe"].as_i64().map(|c| c as i32),
                        modalidade: txt(p, "modl_licen").map(|s| s.chars().take(60).collect()),
                        emissao: txt(p, "data_emiss").and_then(|d| ler_data_br(&d)),
                        validade: txt(p, "data_val").and_then(|d| ler_data_br(&d)),
                        link: txt(p, "link").map(|s| s.chars().take(300).collect()),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Baixa a camada inteira e troca a cópia local.
pub async fn importar(db: &Db, t: &Trabalho) -> Resultado<u64> {
    t.etapa("Semad: baixando as licenças ambientais de MG", 0, "");
    let v: Value = eng_sistema::ia::http()?
        .get(URL)
        .timeout(std::time::Duration::from_secs(300))
        .send()
        .await
        .map_err(|e| Erro::Regra(format!("Semad: {}", e.without_url())))?
        .json()
        .await
        .map_err(|e| Erro::Regra(format!("Semad: {}", e.without_url())))?;
    let lista = ler(&v);
    if lista.is_empty() {
        return Err(Erro::Regra(
            "Semad: a camada veio vazia ou mudou de formato".into(),
        ));
    }
    let referencia = format!(
        "IDE-Sisema, {}",
        eng_sistema::db::agora().format("%d/%m/%Y")
    );
    Semad::substituir(db, &lista, &referencia).await
}

/// As licenças que são da empresa: CNPJ inteiro igual, ou prefixo igual e mesmo município.
pub fn da_empresa(l: Vec<LicencaSemad>, cnpj: &str, cidade: Option<&str>) -> Vec<LicencaSemad> {
    let cidade = cidade.map(normalizar);
    l.into_iter()
        .filter(|x| {
            x.cnpj_prefixo == cnpj
                || cidade.is_some() && x.municipio.as_deref().map(normalizar) == cidade
        })
        .collect()
}

/// As evidências (fortes: licença oficial). O tema sai das palavras da atividade.
pub fn evidencias(l: &[LicencaSemad], hoje: chrono::NaiveDate) -> Vec<crate::dossie::Evidencia> {
    l.iter()
        .take(4)
        .map(|x| {
            let vence = x.validade.map(|v| {
                let dias = (v - hoje).num_days();
                if dias < 0 {
                    format!(", vencida em {}", v.format("%d/%m/%Y"))
                } else if dias <= 365 {
                    format!(
                        ", vence em {} (renovação pede laudos)",
                        v.format("%d/%m/%Y")
                    )
                } else {
                    format!(", válida até {}", v.format("%d/%m/%Y"))
                }
            });
            let mut e = crate::dossie::evidencia(
                "semad",
                format!(
                    "Licença ambiental em MG{}: {}{}{}{}",
                    x.municipio
                        .as_ref()
                        .map(|m| format!(" ({m})"))
                        .unwrap_or_default(),
                    x.atividade
                        .clone()
                        .map(|a| a.chars().take(140).collect::<String>())
                        .unwrap_or_else(|| "atividade não informada".into()),
                    x.classe
                        .map(|c| format!(", classe {c}"))
                        .unwrap_or_default(),
                    x.modalidade
                        .as_ref()
                        .map(|m| format!(", {m}"))
                        .unwrap_or_default(),
                    vence.unwrap_or_default()
                ),
                "forte",
                x.link.clone(),
            );
            e.data = x.emissao;
            e
        })
        .collect()
}

/// Procura a empresa na cópia local (só MG).
pub async fn coletar(db: &Db, alvo: &crate::dossie::Alvo, x: &mut crate::dossie::Extras) {
    if alvo.uf.as_deref().is_some_and(|u| u != "MG") {
        return x.consulta("semad", "pulado", "Empresa fora de Minas Gerais");
    }
    let Some(cnpj) = &alvo.cnpj else {
        return x.consulta("semad", "pulado", "Empresa sem CNPJ");
    };
    match super::repositorio::Bases::importada(db, "semad").await {
        Ok(false) => {
            return x.consulta(
                "semad",
                "pulado",
                "Base não importada (Configurações → Bases públicas)",
            )
        }
        Err(e) => return x.consulta("semad", "falhou", e.to_string()),
        Ok(true) => {}
    }
    match Semad::por_cnpj(db, cnpj).await {
        Ok(l) => {
            let l = da_empresa(l, cnpj, alvo.cidade.as_deref());
            if l.is_empty() {
                return x.consulta("semad", "nada", "Sem licença ambiental na Semad");
            }
            x.consulta("semad", "ok", format!("{} licença(s)", l.len()));
            x.evidencias
                .extend(evidencias(&l, eng_sistema::db::agora().date()));
        }
        Err(e) => x.consulta("semad", "falhou", e.to_string()),
    }
}


/// [F26-R06] O relatório de funcionamento: pede as 200 primeiras licenças da camada e confere o formato (algumas
/// são de pessoa física e ficam de fora da leitura; nas 200 sempre há empresa).
pub(super) async fn sondar() -> Resultado<String> {
    let v: Value = eng_sistema::ia::http()?
        .get(format!("{URL}&count=200"))
        .timeout(std::time::Duration::from_secs(60))
        .send()
        .await
        .map_err(|e| Erro::Regra(format!("Semad: {}", e.without_url())))?
        .json()
        .await
        .map_err(|e| Erro::Regra(format!("Semad: {}", e.without_url())))?;
    let lidas = ler(&v).len();
    if lidas == 0 {
        return Err(Erro::Regra("Semad: a camada veio vazia ou mudou de formato".into()));
    }
    Ok(format!(
        "a camada responde: {lidas} licença(s) de empresa nas 200 primeiras, {} ao todo",
        v["numberMatched"].as_u64().unwrap_or(0)
    ))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn prefixo_do_cnpj_arredondado() {
        assert_eq!(prefixo_cnpj("21443700000000").as_deref(), Some("214437"));
        assert_eq!(prefixo_cnpj("8164340000000").as_deref(), Some("0816434"));
        assert_eq!(
            prefixo_cnpj("04878790000163").as_deref(),
            Some("04878790000163")
        );
        assert_eq!(prefixo_cnpj("14587416649"), None, "CPF");
        assert_eq!(prefixo_cnpj("10000000000000"), None, "curto demais");
    }

    #[test]
    fn le_a_camada_e_confere_o_municipio() {
        // formato real do WFS (06/11/2026)
        let v = serde_json::json!({"type": "FeatureCollection", "features": [
            {"properties": {"n_solicit": "2021.02.01.003.0003266", "cpf_cnpj": "21443700000000",
             "nome_pf_pj": "JUPEL PETROLEO JUIZ DE FORA LTDA", "mun_solic": "Juiz de Fora", "cod_atvpri": "F-06-01-7",
             "des_atvpri": "Postos revendedores, postos ou pontos de abastecimento", "classe": 4,
             "modl_licen": "LAC1", "data_emiss": "24/02/2021", "data_val": "23/02/2027",
             "link": "https://ecosistemas.meioambiente.mg.gov.br/sla/#/acesso-visitante/10880/F-06-01-7"}},
            {"properties": {"n_solicit": "x", "cpf_cnpj": "14587416649", "nome_pf_pj": "FULANO", "mun_solic": "Ubá"}}
        ]});
        let l = ler(&v);
        assert_eq!(l.len(), 1);
        let cnpj = "21443712000155";
        assert_eq!(da_empresa(l.clone(), cnpj, Some("JUIZ DE FORA")).len(), 1);
        assert!(da_empresa(l.clone(), cnpj, Some("Ubá")).is_empty());
        let ev = evidencias(&l, chrono::NaiveDate::from_ymd_opt(2026, 11, 6).unwrap());
        assert_eq!(
            ev[0].fato,
            "Licença ambiental em MG (Juiz de Fora): Postos revendedores, postos ou pontos de abastecimento, classe 4, LAC1, vence em 23/02/2027 (renovação pede laudos)"
        );
    }
}
