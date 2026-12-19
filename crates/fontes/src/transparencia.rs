//! Os contratos federais pelo Portal da Transparência (F24-R01): `GET /api-de-dados/contratos/cpf-cnpj`, com a chave
//! gratuita no cabeçalho `chave-api-dados` (cadastro do e-mail em
//! `https://portaldatransparencia.gov.br/api-de-dados/cadastrar-email`). O formato vem da especificação da própria API
//! (`https://api.portaldatransparencia.gov.br/v3/api-docs`, `ContratoDTO`), conferida em 13/12.
//!
//! O Portal pede no máximo 90 pedidos por minuto (400 de madrugada); o Raio-X faz um por empresa.

use super::curto;
use chrono::NaiveDate;
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

const CONTRATOS: &str = "https://api.portaldatransparencia.gov.br/api-de-dados/contratos/cpf-cnpj";
/// A página do contrato no Portal (para conferir).
const PAGINA: &str = "https://portaldatransparencia.gov.br/contratos/";

/// Um contrato do Poder Executivo Federal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct ContratoTransparencia {
    /// O número.
    pub numero: String,
    /// O objeto, em uma linha curta.
    pub objeto: String,
    /// O órgão (o vinculado da unidade gestora).
    pub orgao: String,
    /// A situação ("Ativo", "Encerrado"...).
    #[ts(optional = nullable)]
    pub situacao: Option<String>,
    /// O início da vigência.
    #[ts(optional = nullable)]
    pub inicio: Option<NaiveDate>,
    /// O fim da vigência.
    #[ts(optional = nullable)]
    pub fim: Option<NaiveDate>,
    /// O valor final (ou o inicial, sem o final).
    #[ts(optional = nullable)]
    pub valor: Option<f64>,
    /// O contrato no Portal.
    pub link: String,
}

/// Uma data "AAAA-MM-DD" ou "dd/mm/aaaa" (a API usa as duas em versões diferentes).
fn data(v: &Value) -> Option<NaiveDate> {
    let t = v.as_str()?.trim().get(..10)?;
    NaiveDate::parse_from_str(t, "%Y-%m-%d")
        .or_else(|_| NaiveDate::parse_from_str(t, "%d/%m/%Y"))
        .ok()
}

/// Lê a resposta (uma lista de `ContratoDTO`), do mais novo para o mais velho.
pub fn ler(v: &Value) -> Vec<ContratoTransparencia> {
    let mut l: Vec<ContratoTransparencia> = v
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let ug = &c["unidadeGestora"];
            let orgao = ug["orgaoVinculado"]["nome"]
                .as_str()
                .or(ug["nome"].as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            Some(ContratoTransparencia {
                numero: c["numero"].as_str()?.trim().to_string(),
                objeto: curto(c["objeto"].as_str().unwrap_or(""), 180),
                orgao,
                situacao: c["situacaoContrato"]
                    .as_str()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty()),
                inicio: data(&c["dataInicioVigencia"]).or(data(&c["dataAssinatura"])),
                fim: data(&c["dataFimVigencia"]),
                valor: c["valorFinalCompra"]
                    .as_f64()
                    .filter(|v| *v > 0.0)
                    .or(c["valorInicialCompra"].as_f64()),
                link: format!("{PAGINA}{}", c["id"]),
            })
        })
        .collect();
    l.sort_by_key(|c| std::cmp::Reverse(c.inicio));
    l
}

/// Os contratos federais em que a empresa é a fornecedora (a primeira página, até 15 contratos).
pub async fn contratos(
    http: &reqwest::Client,
    chave: &str,
    cnpj: &str,
) -> Resultado<Vec<ContratoTransparencia>> {
    let digitos: String = cnpj.chars().filter(char::is_ascii_digit).collect();
    if digitos.len() != 14 {
        return Ok(vec![]);
    }
    let r = http
        .get(CONTRATOS)
        .header("chave-api-dados", chave.trim())
        .query(&[("cpfCnpj", digitos.as_str()), ("pagina", "1")])
        .send()
        .await
        .map_err(|e| {
            Erro::Regra(format!(
                "Portal da Transparência: sem acesso: {}", crate::explicar_erro(&e)
            ))
        })?;
    match r.status().as_u16() {
        200 => {}
        401 | 403 => {
            return Err(Erro::Regra(
                "Portal da Transparência recusou a chave: confira nas configurações".into(),
            ))
        }
        429 => {
            return Err(Erro::Regra(
                "Portal da Transparência: pedidos demais por minuto; tente daqui a pouco".into(),
            ))
        }
        s => {
            return Err(Erro::Regra(format!(
                "Portal da Transparência respondeu {s}"
            )))
        }
    }
    let v: Value = r.json().await.map_err(|e| {
        Erro::Regra(format!(
            "Portal da Transparência: resposta fora do esperado: {e}"
        ))
    })?;
    Ok(ler(&v))
}

/// Testa a chave com um pedido pequeno: o CNPJ de um órgão público (o Ministério da Fazenda), que não expõe
/// ninguém; só a resposta importa (a chave aceita ou recusada).
pub async fn testar(http: &reqwest::Client, chave: &str) -> Resultado<String> {
    contratos(http, chave, "00394460000141").await?;
    Ok("O Portal da Transparência aceitou a chave".into())
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn f24_r01_le_os_contratos() {
        // o formato do `ContratoDTO`, com dados de exemplo
        let v = json!([
            {"id": 1001, "numero": "12/2023", "objeto": "Manutenção   preventiva\nde caldeiras", "situacaoContrato": "Encerrado",
             "unidadeGestora": {"nome": "UG EXEMPLO", "orgaoVinculado": {"nome": "Ministério Exemplo"}},
             "dataInicioVigencia": "2023-05-02", "dataFimVigencia": "2024-05-01", "valorInicialCompra": 1000.0, "valorFinalCompra": 0.0},
            {"id": 1002, "numero": "3/2025", "objeto": "PMOC", "situacaoContrato": "Ativo",
             "unidadeGestora": {"nome": "UG SEM ÓRGÃO"}, "dataAssinatura": "10/01/2025", "valorFinalCompra": 2500.5},
            {"id": 1003}
        ]);
        let l = ler(&v);
        assert_eq!(
            l.iter().map(|c| c.numero.as_str()).collect::<Vec<_>>(),
            ["3/2025", "12/2023"]
        );
        assert_eq!(l[0].orgao, "UG SEM ÓRGÃO");
        assert_eq!(
            l[0].inicio,
            NaiveDate::from_ymd_opt(2025, 1, 10),
            "a assinatura em dd/mm/aaaa"
        );
        assert_eq!(
            l[1].valor,
            Some(1000.0),
            "sem o valor final, fica o inicial"
        );
        assert_eq!(l[1].objeto, "Manutenção preventiva de caldeiras");
        assert_eq!(
            l[1].link,
            "https://portaldatransparencia.gov.br/contratos/1001"
        );
    }
}
