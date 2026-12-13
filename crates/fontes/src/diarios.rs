//! Os diários oficiais municipais pelo Querido Diário (F23-R02), da Open Knowledge Brasil, sem chave:
//! `https://api.queridodiario.ok.org.br/gazettes`. O formato da resposta vem do código da própria API
//! (`okfn-brasil/querido-diario-api`, `api/api.py`: `GazetteSearchResponse` e `GazetteItem`).
//!
//! A busca usa a "simple query string" do OpenSearch: os termos entre aspas, separados por `|` (um ou outro).
//! O CNPJ com a máscara acha alvarás, contratos, notificações e licitações; o nome entre aspas acha o resto.
//!
//! Cobertura: só as cidades que o projeto lê. Juiz de Fora não está (conferido em 13/12 na lista de raspadores):
//! para lá, o pedido é o F23-R12 (proposto). Pede-se ir devagar: no máximo 60 pedidos por minuto.

use super::{curto, pedir_json};
use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

const GAZETTES: &str = "https://api.queridodiario.ok.org.br/gazettes";

/// Uma menção num diário oficial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct Mencao {
    /// A cidade do diário.
    pub cidade: String,
    /// A UF.
    pub uf: String,
    /// O dia da edição.
    #[ts(optional = nullable)]
    pub data: Option<NaiveDate>,
    /// O trecho que cita o termo.
    pub trecho: String,
    /// O diário (o arquivo original).
    pub url: String,
}

/// A busca: os termos entre aspas, um ou outro. Aspas dentro do termo saem (quebrariam a busca).
pub fn busca(termos: &[&str]) -> String {
    termos
        .iter()
        .map(|t| {
            t.replace('"', " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|t| t.chars().count() >= 4)
        .map(|t| format!("\"{t}\""))
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Lê a resposta: (total de diários, as menções com o primeiro trecho de cada um).
pub fn ler(v: &Value) -> (u64, Vec<Mencao>) {
    let l = v["gazettes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|g| {
            Some(Mencao {
                cidade: g["territory_name"].as_str()?.to_string(),
                uf: g["state_code"].as_str().unwrap_or("").to_string(),
                data: g["date"]
                    .as_str()
                    .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()),
                trecho: curto(
                    g["excerpts"].get(0).and_then(Value::as_str).unwrap_or(""),
                    300,
                ),
                url: g["url"].as_str()?.to_string(),
            })
        })
        .collect();
    (v["total_gazettes"].as_u64().unwrap_or(0), l)
}

/// As menções mais recentes dos termos desde a data (todas as cidades lidas, ou só as dos códigos do IBGE).
pub async fn mencoes(
    http: &reqwest::Client,
    termos: &[&str],
    desde: NaiveDate,
    cidades: &[i64],
) -> Resultado<(u64, Vec<Mencao>)> {
    let q = busca(termos);
    if q.is_empty() {
        return Ok((0, vec![]));
    }
    let mut consulta: Vec<(&str, String)> = vec![
        ("querystring", q),
        ("published_since", desde.format("%Y-%m-%d").to_string()),
        ("excerpt_size", "300".into()),
        ("number_of_excerpts", "1".into()),
        ("pre_tags", String::new()),
        ("post_tags", String::new()),
        ("size", "5".into()),
        ("sort_by", "descending_date".into()),
    ];
    consulta.extend(cidades.iter().map(|c| ("territory_ids", c.to_string())));
    Ok(ler(&pedir_json(
        http,
        "Querido Diário",
        GAZETTES,
        &consulta,
    )
    .await?))
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn f23_r02_a_busca_com_aspas_e_ou() {
        assert_eq!(
            busca(&["33.356.974/0001-61", "EXEMPLO \"ENGENHARIA\" LTDA", "ab"]),
            "\"33.356.974/0001-61\" | \"EXEMPLO ENGENHARIA LTDA\""
        );
        assert_eq!(busca(&[]), "");
    }

    #[test]
    fn f23_r02_le_os_diarios() {
        // o formato do `GazetteSearchResponse`, com dados de exemplo
        let v = json!({"total_gazettes": 12, "gazettes": [
            {"territory_id": "3100000", "date": "2026-11-03", "scraped_at": "2026-11-04T01:00:00", "url": "https://exemplo/diario.pdf",
             "territory_name": "Cidade Exemplo", "state_code": "MG", "excerpts": ["Alvará de construção para EXEMPLO ENGENHARIA LTDA"],
             "edition": "1234", "is_extra_edition": false, "txt_url": "https://exemplo/diario.txt"},
            {"territory_id": "3100001", "date": "2026-10-01", "url": "https://exemplo/2.pdf", "territory_name": "Outra",
             "state_code": "MG", "excerpts": []}
        ]});
        let (n, l) = ler(&v);
        assert_eq!(n, 12);
        assert_eq!(l[0].cidade, "Cidade Exemplo");
        assert_eq!(l[0].data, NaiveDate::from_ymd_opt(2026, 11, 3));
        assert!(l[0].trecho.starts_with("Alvará"));
        assert_eq!(l[1].trecho, "");
    }
}
