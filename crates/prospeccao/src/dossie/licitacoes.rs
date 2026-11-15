//! Licitações que a empresa ganhou (Lei 14.133, todo o país): resultados de item publicados no
//! PNCP, consultados pelo CNPJ do fornecedor na API de dados abertos do Compras.gov (sem chave),
//! e o objeto das compras mais recentes na API de consulta do PNCP.
//!
//! O PNCP mostra quem ganhou, não todos os participantes. Os licitantes que perderam ficam nos
//! dados do TCE-MG e nas atas (link para você abrir).

use super::{curto, evidencia, reais, Alvo, Extras};
use chrono::{Duration, NaiveDate};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

const RESULTADOS: &str = "https://dadosabertos.compras.gov.br/modulo-contratacoes/3_consultarResultadoItensContratacoes_PNCP_14133";
const COMPRA: &str = "https://pncp.gov.br/api/consulta/v1/orgaos";
/// Anos para trás (a API aceita janelas de até 365 dias: uma consulta por ano).
const ANOS: i64 = 3;
/// Compras mais recentes cujo objeto o Eng lê.
const MAX_OBJETOS: usize = 5;

/// Um item ganho (o que importa do resultado).
#[derive(Debug, Clone, PartialEq)]
pub struct ItemGanho {
    /// "13864377000130-1-001540/2025"
    pub compra: String,
    /// CNPJ do órgão.
    pub orgao: String,
    /// UF do órgão.
    pub uf: Option<String>,
    /// Valor homologado do item.
    pub valor: f64,
    /// Data do resultado.
    pub data: Option<NaiveDate>,
}

/// Os itens de uma página de resultados.
pub fn ler_resultados(v: &Value) -> Vec<ItemGanho> {
    v["resultado"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| {
                    Some(ItemGanho {
                        compra: x["numeroControlePNCPCompra"].as_str()?.to_string(),
                        orgao: x["orgaoEntidadeCnpj"].as_str().unwrap_or("").to_string(),
                        uf: x["unidadeOrgaoUfSigla"].as_str().map(String::from),
                        valor: x["valorTotalHomologado"].as_f64().unwrap_or(0.0),
                        data: x["dataResultadoPncp"]
                            .as_str()
                            .and_then(|d| d.get(..10))
                            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// (CNPJ do órgão, ano, sequencial) do número de controle "cnpj-1-000123/2025".
pub fn partes_da_compra(controle: &str) -> Option<(String, i32, i64)> {
    let (antes, ano) = controle.split_once('/')?;
    let mut p = antes.split('-');
    let cnpj = p.next()?.to_string();
    let _tipo = p.next()?;
    let seq: i64 = p.next()?.trim_start_matches('0').parse().ok()?;
    Some((cnpj, ano.parse().ok()?, seq))
}

/// Endereço da compra no portal do PNCP.
pub fn link_da_compra(controle: &str) -> Option<String> {
    let (cnpj, ano, seq) = partes_da_compra(controle)?;
    Some(format!(
        "https://pncp.gov.br/app/editais/{cnpj}/{ano}/{seq}"
    ))
}

/// O objeto da compra (resposta da API de consulta do PNCP): (objeto, órgão, município/UF, modalidade).
pub fn ler_compra(v: &Value) -> Option<(String, String, String, String)> {
    let objeto = v["objetoCompra"].as_str()?.trim();
    let objeto: String = objeto.split_whitespace().collect::<Vec<_>>().join(" ");
    let orgao = v["orgaoEntidade"]["razaoSocial"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_string();
    let lugar = match (
        v["unidadeOrgao"]["municipioNome"].as_str(),
        v["unidadeOrgao"]["ufSigla"].as_str(),
    ) {
        (Some(m), Some(u)) => format!("{m}/{u}"),
        _ => String::new(),
    };
    let modalidade = v["modalidadeNome"].as_str().unwrap_or("").to_string();
    Some((objeto, orgao, lugar, modalidade))
}

/// A evidência-resumo dos itens ganhos.
pub fn resumo(itens: &[ItemGanho], desde: NaiveDate) -> Option<super::Evidencia> {
    if itens.is_empty() {
        return None;
    }
    let compras: BTreeSet<&str> = itens.iter().map(|i| i.compra.as_str()).collect();
    let orgaos: BTreeSet<&str> = itens.iter().map(|i| i.orgao.as_str()).collect();
    let ufs: BTreeSet<&str> = itens.iter().filter_map(|i| i.uf.as_deref()).collect();
    let total: f64 = itens.iter().map(|i| i.valor).sum();
    let ultima = itens.iter().filter_map(|i| i.data).max();
    let ufs: Vec<&str> = ufs.into_iter().collect();
    let mut e = evidencia(
        "licitacoes",
        format!(
            "Ganhou {} item(ns) em {} licitação(ões) públicas desde {} (PNCP), {} no total, para {} órgão(s){}",
            itens.len(),
            compras.len(),
            desde.format("%m/%Y"),
            reais(total),
            orgaos.len(),
            if ufs.is_empty() {
                String::new()
            } else {
                format!(" em {}", ufs.join(", "))
            }
        ),
        "forte",
        itens
            .iter()
            .max_by_key(|i| i.data)
            .and_then(|i| link_da_compra(&i.compra)),
    );
    e.tema = Some("licitacoes".into());
    e.data = ultima;
    Some(e)
}

/// As compras mais recentes (sem repetir), da mais nova para a mais antiga.
pub fn mais_recentes(itens: &[ItemGanho], n: usize) -> Vec<(String, Option<NaiveDate>)> {
    let mut por_compra: HashMap<&str, Option<NaiveDate>> = HashMap::new();
    for i in itens {
        let d = por_compra.entry(&i.compra).or_insert(i.data);
        if i.data > *d {
            *d = i.data;
        }
    }
    let mut v: Vec<(String, Option<NaiveDate>)> = por_compra
        .into_iter()
        .map(|(c, d)| (c.to_string(), d))
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(n);
    v
}

async fn pegar(http: &reqwest::Client, url: &str, q: &[(&str, String)]) -> Result<Value, String> {
    let r = http
        .get(url)
        .query(q)
        .timeout(std::time::Duration::from_secs(40))
        .send()
        .await
        .map_err(|e| e.without_url().to_string())?;
    if !r.status().is_success() {
        return Err(format!("respondeu {}", r.status()));
    }
    r.json().await.map_err(|e| e.without_url().to_string())
}

/// Os itens ganhos nos últimos [`ANOS`] (uma janela de 365 dias por consulta, até 4 páginas).
async fn itens_ganhos(
    http: &reqwest::Client,
    cnpj: &str,
    hoje: NaiveDate,
) -> Result<Vec<ItemGanho>, String> {
    let mut itens = Vec::new();
    for ano in 0..ANOS {
        let fim = hoje - Duration::days(365 * ano);
        let inicio = fim - Duration::days(364);
        for pagina in 1..=4 {
            let q = [
                ("pagina", pagina.to_string()),
                ("tamanhoPagina", "500".to_string()),
                ("niFornecedor", cnpj.to_string()),
                ("dataResultadoPncpInicial", inicio.to_string()),
                ("dataResultadoPncpFinal", fim.to_string()),
            ];
            let v = pegar(http, RESULTADOS, &q)
                .await
                .map_err(|e| format!("Compras.gov (resultados do PNCP) {e}"))?;
            itens.extend(ler_resultados(&v));
            if v["paginasRestantes"].as_i64().unwrap_or(0) <= 0 {
                break;
            }
        }
    }
    Ok(itens)
}

/// A evidência do objeto de uma compra ganha (lido na API do PNCP).
async fn objeto_da_compra(
    http: &reqwest::Client,
    compra: &str,
    data: Option<NaiveDate>,
) -> Option<super::Evidencia> {
    let (orgao, ano, seq) = partes_da_compra(compra)?;
    let v = pegar(http, &format!("{COMPRA}/{orgao}/compras/{ano}/{seq}"), &[])
        .await
        .ok()?;
    let (objeto, nome_orgao, lugar, modalidade) = ler_compra(&v)?;
    let modalidade = if modalidade.is_empty() {
        "licitação".to_string()
    } else {
        modalidade.to_lowercase()
    };
    let lugar = if lugar.is_empty() {
        String::new()
    } else {
        format!(", {lugar}")
    };
    let mut e = evidencia(
        "licitacoes",
        format!(
            "Ganhou {modalidade}: “{}” — {nome_orgao}{lugar}",
            curto(&objeto, 170)
        ),
        "media",
        link_da_compra(compra),
    );
    e.data = data;
    Some(e)
}

/// Consulta os itens ganhos nos últimos anos e o objeto das compras mais recentes.
pub async fn coletar(http: &reqwest::Client, alvo: &Alvo, x: &mut Extras) {
    let Some(cnpj) = alvo.cnpj.clone() else {
        return x.consulta("licitacoes", "pulado", "Empresa sem CNPJ");
    };
    let hoje = eng_sistema::db::agora().date();
    let itens = match itens_ganhos(http, &cnpj, hoje).await {
        Ok(i) => i,
        Err(e) => return x.consulta("licitacoes", "falhou", e),
    };
    let desde = hoje - Duration::days(365 * ANOS);
    let Some(r) = resumo(&itens, desde) else {
        return x.consulta(
            "licitacoes",
            "nada",
            format!(
                "Nenhuma licitação ganha no PNCP desde {}",
                desde.format("%m/%Y")
            ),
        );
    };
    x.evidencias.push(r);
    for (compra, data) in mais_recentes(&itens, MAX_OBJETOS) {
        if let Some(e) = objeto_da_compra(http, &compra, data).await {
            x.evidencias.push(e);
        }
    }
    let compras: BTreeSet<&str> = itens.iter().map(|i| i.compra.as_str()).collect();
    x.consulta(
        "licitacoes",
        "ok",
        format!(
            "{} item(ns) ganho(s) em {} licitação(ões)",
            itens.len(),
            compras.len()
        ),
    );
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_resultado_e_monta_resumo() {
        // formato real da API do Compras.gov (06/11/2026), campos que o Eng usa
        let v = serde_json::json!({"resultado": [
            {"numeroControlePNCPCompra": "13864377000130-1-001540/2025", "orgaoEntidadeCnpj": "13864377000130",
             "unidadeOrgaoUfSigla": "SP", "valorTotalHomologado": 648.0, "dataResultadoPncp": "2025-10-01T00:00:00"},
            {"numeroControlePNCPCompra": "18715383000140-1-000966/2025", "orgaoEntidadeCnpj": "18715383000140",
             "unidadeOrgaoUfSigla": "MG", "valorTotalHomologado": 16568.0, "dataResultadoPncp": "2025-12-19T00:00:00"},
            {"numeroControlePNCPCompra": "18715383000140-1-000966/2025", "orgaoEntidadeCnpj": "18715383000140",
             "unidadeOrgaoUfSigla": "MG", "valorTotalHomologado": 1000.0, "dataResultadoPncp": "2025-12-19T00:00:00"}
        ], "totalRegistros": 3, "totalPaginas": 1, "paginasRestantes": 0});
        let itens = ler_resultados(&v);
        assert_eq!(itens.len(), 3);
        assert_eq!(
            partes_da_compra("13864377000130-1-001540/2025"),
            Some(("13864377000130".into(), 2025, 1540))
        );
        let r = resumo(&itens, NaiveDate::from_ymd_opt(2023, 11, 6).unwrap()).unwrap();
        assert_eq!(
            r.fato,
            "Ganhou 3 item(ns) em 2 licitação(ões) públicas desde 11/2023 (PNCP), R$ 18.216 no total, para 2 órgão(s) em MG, SP"
        );
        assert_eq!(r.tema.as_deref(), Some("licitacoes"));
        assert_eq!(
            r.url.as_deref(),
            Some("https://pncp.gov.br/app/editais/18715383000140/2025/966")
        );
        let rec = mais_recentes(&itens, 5);
        assert_eq!(rec.len(), 2);
        assert_eq!(rec[0].0, "18715383000140-1-000966/2025");
    }

    #[test]
    fn le_a_compra_do_pncp() {
        let v = serde_json::json!({"objetoCompra": "Equipamentos   Médicos Hospitalares",
            "modalidadeNome": "Dispensa", "orgaoEntidade": {"razaoSocial": "FUNDO MUNICIPAL DE SAUDE - FMS"},
            "unidadeOrgao": {"municipioNome": "São Paulo", "ufSigla": "SP"}});
        let (o, org, lugar, m) = ler_compra(&v).unwrap();
        assert_eq!(o, "Equipamentos Médicos Hospitalares");
        assert_eq!(org, "FUNDO MUNICIPAL DE SAUDE - FMS");
        assert_eq!(lugar, "São Paulo/SP");
        assert_eq!(m, "Dispensa");
    }
}
