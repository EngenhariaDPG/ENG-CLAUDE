//! Obras públicas federais pela API aberta do Obrasgov.br (F23-R01), sem chave:
//! `https://api-publica.obrasgov.gestao.gov.br/obras` (a documentação fica em `/obras`, OpenAPI em `/obras/openapi.json`).
//!
//! - No Raio-X do lead: os contratos em que a empresa é a fornecedora (`/contrato?cnpj_fornecedor_contrato=`). O filtro
//!   só acha o CNPJ com a máscara ("33.356.974/0001-61"); só os algarismos não acham nada (conferido em 13/12).
//! - No Raio-X da obra: as obras federais em execução na cidade (`/projeto-investimento`, pelo texto do endereço e a
//!   situação). Ex.: em Juiz de Fora havia 8, uma delas a "geração e distribuição do sistema de vapor" de uma fábrica.

use super::{cnpj_formatado, curto, pedir_json};
use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

const BASE: &str = "https://api-publica.obrasgov.gestao.gov.br/obras";
/// O registro de cada obra na própria API (para conferir: o painel público não tem endereço por obra).
const REGISTRO: &str = "https://api-publica.obrasgov.gestao.gov.br/obras/projeto-investimento?id_projeto_investimento=";

/// Um contrato de obra federal (o que o Raio-X mostra).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct ContratoFederal {
    /// O número ("00002/2024").
    pub numero: String,
    /// O órgão que contratou.
    pub orgao: String,
    /// O objeto, em uma linha curta.
    pub objeto: String,
    /// Obras, serviços de engenharia...
    #[ts(optional = nullable)]
    pub categoria: Option<String>,
    /// A assinatura.
    #[ts(optional = nullable)]
    pub assinatura: Option<NaiveDate>,
    /// O fim da vigência.
    #[ts(optional = nullable)]
    pub fim: Option<NaiveDate>,
    /// O valor global.
    #[ts(optional = nullable)]
    pub valor: Option<f64>,
    /// O contrato no Comprasnet (transparência).
    #[ts(optional = nullable)]
    pub link: Option<String>,
}

/// Uma obra federal (o projeto de investimento).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct ObraFederal {
    /// O código do projeto ("41628.31-25").
    pub id: String,
    /// O nome, em uma linha curta.
    pub nome: String,
    /// "Em execução", "Paralisada"...
    #[ts(optional = nullable)]
    pub situacao: Option<String>,
    /// O endereço.
    #[ts(optional = nullable)]
    pub endereco: Option<String>,
    /// Quem executa.
    #[ts(optional = nullable)]
    pub executor: Option<String>,
    /// O fim previsto.
    #[ts(optional = nullable)]
    pub fim_previsto: Option<NaiveDate>,
    /// O investimento previsto (soma das fontes).
    #[ts(optional = nullable)]
    pub investimento: Option<f64>,
    /// O registro da obra no Obrasgov.br (para conferir).
    pub link: String,
}

/// Uma data "AAAA-MM-DD" (às vezes com a hora).
fn data(v: &Value) -> Option<NaiveDate> {
    v.as_str()
        .and_then(|d| d.get(..10))
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
}

/// Um texto aparado e não vazio.
fn texto(v: &Value) -> Option<String> {
    v.as_str()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(String::from)
}

/// Lê os contratos da resposta (`{"data": [...], "total_items": N}`), do mais novo para o mais velho.
pub fn ler_contratos(v: &Value) -> Vec<ContratoFederal> {
    let mut l: Vec<ContratoFederal> = v["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            Some(ContratoFederal {
                numero: texto(&c["numero_contrato"])?,
                orgao: texto(&c["orgao_contrato"]).unwrap_or_default(),
                objeto: curto(&texto(&c["objeto_contrato"]).unwrap_or_default(), 180),
                categoria: texto(&c["categoria_contrato"]).filter(|t| t != "A definir"),
                assinatura: data(&c["data_assinatura_contrato"]),
                fim: data(&c["vigencia_fim_contrato"]),
                valor: c["valor_global_contrato"].as_f64(),
                link: texto(&c["link_transparencia"]),
            })
        })
        .collect();
    l.sort_by_key(|c| std::cmp::Reverse(c.assinatura));
    l
}

/// Os contratos de obra federal em que a empresa é a fornecedora: (total, os mais novos).
pub async fn contratos_do_fornecedor(
    http: &reqwest::Client,
    cnpj: &str,
) -> Resultado<(u64, Vec<ContratoFederal>)> {
    let Some(c) = cnpj_formatado(cnpj) else {
        return Ok((0, vec![]));
    };
    let consulta = [
        ("cnpj_fornecedor_contrato", c),
        ("pagina", "1".into()),
        ("tamanho_da_pagina", "20".into()),
    ];
    let v = pedir_json(http, "Obrasgov.br", &format!("{BASE}/contrato"), &consulta).await?;
    Ok((v["total_items"].as_u64().unwrap_or(0), ler_contratos(&v)))
}

/// Lê as obras da resposta do `/projeto-investimento`.
pub fn ler_obras(v: &Value) -> Vec<ObraFederal> {
    v["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|o| {
            let id = texto(&o["id_projeto_investimento"])?;
            let investimento: f64 = o["investimentos_previstos"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|i| i["vl_investimento_previsto"].as_f64())
                .sum();
            Some(ObraFederal {
                nome: curto(&texto(&o["desc_nome"])?, 160),
                situacao: texto(&o["situacao"]),
                endereco: texto(&o["desc_endereco"]),
                executor: o["executores"]
                    .get(0)
                    .and_then(|e| texto(&e["organizacao_executor"])),
                fim_previsto: data(&o["dt_final_prevista"]),
                investimento: (investimento > 0.0).then_some(investimento),
                link: format!("{REGISTRO}{id}"),
                id,
            })
        })
        .collect()
}

/// As obras federais em execução na cidade (pelo texto do endereço) e da UF: (total, as primeiras).
pub async fn obras_na_cidade(
    http: &reqwest::Client,
    cidade: &str,
    uf: &str,
) -> Resultado<(u64, Vec<ObraFederal>)> {
    let consulta = [
        ("desc_endereco", cidade.trim().to_string()),
        ("uf_principal", uf.trim().to_uppercase()),
        ("situacao", "Em execução".to_string()),
        ("pagina", "1".into()),
        ("tamanho_da_pagina", "10".into()),
    ];
    let v = pedir_json(
        http,
        "Obrasgov.br",
        &format!("{BASE}/projeto-investimento"),
        &consulta,
    )
    .await?;
    Ok((v["total_items"].as_u64().unwrap_or(0), ler_obras(&v)))
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn f23_r01_contratos_do_mais_novo() {
        // o formato da resposta real (13/12), com dados de exemplo
        let v = json!({"data": [
            {"numero_contrato": "00461/2017", "orgao_contrato": "ÓRGÃO EXEMPLO", "objeto_contrato": "OBRA   DE\nEXEMPLO",
             "categoria_contrato": "A definir", "data_assinatura_contrato": "2017-07-24", "vigencia_fim_contrato": "2024-06-30",
             "valor_global_contrato": 1000.5, "link_transparencia": "https://exemplo/1"},
            {"numero_contrato": "00002/2024", "orgao_contrato": "INSTITUTO EXEMPLO", "objeto_contrato": "REFORMA DO CAMPUS",
             "categoria_contrato": "Obras", "data_assinatura_contrato": "2024-03-27", "valor_global_contrato": null},
            {"numero_contrato": null}
        ], "total_items": 3});
        let l = ler_contratos(&v);
        assert_eq!(
            l.iter().map(|c| c.numero.as_str()).collect::<Vec<_>>(),
            ["00002/2024", "00461/2017"]
        );
        assert_eq!(l[0].categoria.as_deref(), Some("Obras"));
        assert_eq!(l[1].categoria, None, "\"A definir\" não é categoria");
        assert_eq!(l[1].objeto, "OBRA DE EXEMPLO");
        assert_eq!(l[0].valor, None);
    }

    #[test]
    fn f23_r01_obras_com_investimento_e_link() {
        let v = json!({"data": [{"id_projeto_investimento": "41628.31-25", "desc_nome": "Construção de prédio de exemplo",
            "situacao": "Em execução", "desc_endereco": "Rua Exemplo, s/n - Cidade Exemplo (MG)",
            "executores": [{"organizacao_executor": "UNIVERSIDADE EXEMPLO"}], "dt_final_prevista": "2026-12-31",
            "investimentos_previstos": [{"vl_investimento_previsto": 1000.0}, {"vl_investimento_previsto": 500.0}]}],
            "total_items": 8});
        let o = &ler_obras(&v)[0];
        assert_eq!(o.investimento, Some(1500.0));
        assert_eq!(o.executor.as_deref(), Some("UNIVERSIDADE EXEMPLO"));
        assert!(o.link.ends_with("=41628.31-25"));
    }

    /// Pela internet (rode com `--ignored`): as obras federais em execução numa cidade grande.
    #[tokio::test]
    #[ignore]
    async fn f23_r01_obrasgov_de_verdade() {
        let http = crate::cliente("Eng teste").unwrap();
        let (n, l) = obras_na_cidade(&http, "Juiz de Fora", "MG").await.unwrap();
        assert!(n > 0 && !l.is_empty(), "{n}");
        println!("{n} obras; {}", l[0].nome);
    }
}
