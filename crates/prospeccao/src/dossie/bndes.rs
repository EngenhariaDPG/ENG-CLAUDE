//! Financiamentos do BNDES pelo portal de dados abertos (CKAN, `datastore_search`, sem chave):
//!
//! - operações indiretas automáticas (FINAME e as linhas pelos bancos): o CNPJ vem mascarado
//!   (`**.*70.910/0001-**`), então a busca é pela máscara montada do CNPJ e pelo município;
//! - operações não automáticas (projetos maiores, com a descrição do projeto): CNPJ inteiro.
//!
//! Quem financiou caminhão, máquina ou ampliação de fábrica tem equipamento novo para laudo, NR e
//! manutenção.

use super::{curto, evidencia, reais, Alvo, Extras};
use chrono::NaiveDate;
use serde_json::{json, Value};

const API: &str = "https://dadosabertos.bndes.gov.br/api/3/action/datastore_search";
/// Operações indiretas automáticas.
const INDIRETAS: &str = "612faa0b-b6be-4b2c-9317-da5dc2c0b901";
/// Operações não automáticas.
const NAO_AUTOMATICAS: &str = "6f56b78c-510f-44b6-8274-78a5b7e931f4";
/// Operações mostradas uma a uma (as mais recentes).
const MAX_OPERACOES: usize = 4;

/// Uma operação de financiamento.
#[derive(Debug, Clone, PartialEq)]
pub struct Operacao {
    /// Data da contratação.
    pub data: Option<NaiveDate>,
    /// Valor contratado.
    pub valor: f64,
    /// Produto e instrumento ("BNDES FINAME — BK AQUISIÇÃO E COMERCIALIZAÇÃO – ÔNIBUS E CAMINHÃO").
    pub produto: String,
    /// Descrição do projeto (só nas não automáticas).
    pub projeto: Option<String>,
    /// Subsetor da atividade.
    pub subsetor: Option<String>,
    /// Município (código IBGE de 7 dígitos).
    pub municipio: Option<i64>,
}

/// O CNPJ do jeito que a base das indiretas mostra (`**.*70.910/0001-**`).
pub fn mascara(cnpj: &str) -> Option<String> {
    (cnpj.len() == 14 && cnpj.chars().all(|c| c.is_ascii_digit()))
        .then(|| format!("**.*{}.{}/{}-**", &cnpj[3..5], &cnpj[5..8], &cnpj[8..12]))
}

/// O CNPJ formatado (`50.227.255/0001-60`), como a base das não automáticas guarda.
pub fn formatado(cnpj: &str) -> Option<String> {
    (cnpj.len() == 14).then(|| {
        format!(
            "{}.{}.{}/{}-{}",
            &cnpj[..2],
            &cnpj[2..5],
            &cnpj[5..8],
            &cnpj[8..12],
            &cnpj[12..]
        )
    })
}

fn texto(v: &Value) -> Option<String> {
    v.as_str()
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|s| !s.is_empty() && s != "-")
}

/// As operações da resposta do `datastore_search`.
pub fn ler(v: &Value) -> Vec<Operacao> {
    v["result"]["records"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|r| {
                    let produto = [texto(&r["produto"]), texto(&r["instrumento_financeiro"])]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join(" — ");
                    Operacao {
                        data: r["data_da_contratacao"]
                            .as_str()
                            .and_then(|d| d.get(..10))
                            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()),
                        valor: r["valor_da_operacao_em_reais"]
                            .as_f64()
                            .or(r["valor_contratado_reais"].as_f64())
                            .unwrap_or(0.0),
                        produto,
                        projeto: texto(&r["descricao_do_projeto"]),
                        subsetor: texto(&r["subsetor_cnae_nome"]),
                        municipio: r["municipio_codigo"].as_i64(),
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// As evidências: o resumo e as operações mais recentes. O tema de cada operação sai das palavras
/// (o Raio-X classifica); financiamento sem palavra de tema conta como crescimento.
pub fn evidencias(ops: &[Operacao], url: &str) -> Vec<super::Evidencia> {
    let mut ops: Vec<&Operacao> = ops.iter().collect();
    ops.sort_by_key(|o| std::cmp::Reverse(o.data));
    let Some(primeira) = ops.iter().filter_map(|o| o.data).min() else {
        return vec![];
    };
    let total: f64 = ops.iter().map(|o| o.valor).sum();
    let mut resumo = evidencia(
        "bndes",
        format!(
            "{} financiamento(s) do BNDES desde {}, {} contratados",
            ops.len(),
            primeira.format("%Y"),
            reais(total)
        ),
        "forte",
        Some(url.into()),
    );
    resumo.tema = Some("crescimento".into());
    resumo.data = ops.first().and_then(|o| o.data);
    let mut v = vec![resumo];
    for o in ops.iter().take(MAX_OPERACOES) {
        let o_que = o
            .projeto
            .clone()
            .map(|p| curto(&p, 150))
            .unwrap_or_else(|| o.produto.clone());
        let mut e = evidencia(
            "bndes",
            // a data vai no campo `data` (a tela e a IA mostram ao lado do fato)
            format!("Financiou pelo BNDES: {o_que} ({})", reais(o.valor)),
            "forte",
            Some(url.into()),
        );
        e.data = o.data;
        let n = eng_plataforma::texto::normalizar(&o.produto);
        if n.contains("caminhao") || n.contains("onibus") {
            e.tema = Some("frota_equipamentos".into());
        }
        v.push(e);
    }
    v
}

/// Codifica tudo que não é letra, número ou `-_.~` (o filtro do portal recusa `*` cru na URL).
pub fn codificar(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// O filtro em JSON com espaço depois de `:` e `,` (o firewall do portal recusa o JSON compacto,
/// `{"a":"b"}`, com 403; testado em 06/11/2026).
pub fn filtro(v: &Value) -> String {
    let pares: Vec<String> = v
        .as_object()
        .map(|m| {
            m.iter()
                .map(|(k, x)| format!("{}: {x}", Value::from(k.as_str())))
                .collect()
        })
        .unwrap_or_default();
    format!("{{{}}}", pares.join(", "))
}

async fn buscar(http: &reqwest::Client, recurso: &str, filtros: Value) -> Result<Value, String> {
    let url = format!(
        "{API}?resource_id={recurso}&limit=300&sort={}&filters={}",
        codificar("data_da_contratacao desc"),
        codificar(&filtro(&filtros))
    );
    let r = http
        .get(url)
        .timeout(std::time::Duration::from_secs(40))
        .send()
        .await
        .map_err(|e| e.without_url().to_string())?;
    if !r.status().is_success() {
        return Err(format!("o BNDES respondeu {}", r.status()));
    }
    r.json().await.map_err(|e| e.without_url().to_string())
}

/// Consulta as duas bases pelo CNPJ.
pub async fn coletar(http: &reqwest::Client, alvo: &Alvo, x: &mut Extras) {
    let Some(cnpj) = alvo.cnpj.clone() else {
        return x.consulta("bndes", "pulado", "Empresa sem CNPJ");
    };
    let (Some(m), Some(f)) = (mascara(&cnpj), formatado(&cnpj)) else {
        return x.consulta("bndes", "pulado", "CNPJ inválido");
    };
    let mut filtro = json!({ "cpf_cnpj": m });
    if let Some(ibge) = alvo.municipio_ibge {
        filtro["municipio_codigo"] = json!(ibge);
    }
    let mut ops = Vec::new();
    match buscar(http, INDIRETAS, filtro).await {
        Ok(v) => {
            let lidas = ler(&v);
            // sem o município, a máscara pode coincidir com outra empresa: confere o nome
            let mesmo_nome = |c: &str| {
                eng_base::cadastros::chave_nome(c)
                    == eng_base::cadastros::chave_nome(&alvo.razao_social)
            };
            let registros = v["result"]["records"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            for (o, r) in lidas.into_iter().zip(registros) {
                if alvo.municipio_ibge.is_some() || r["cliente"].as_str().is_some_and(mesmo_nome) {
                    ops.push(o);
                }
            }
        }
        Err(e) => return x.consulta("bndes", "falhou", e),
    }
    match buscar(http, NAO_AUTOMATICAS, json!({ "cnpj": f })).await {
        Ok(v) => ops.extend(ler(&v)),
        Err(e) => return x.consulta("bndes", "falhou", e),
    }
    if ops.is_empty() {
        return x.consulta("bndes", "nada", "Nenhum financiamento do BNDES");
    }
    let url = "https://dadosabertos.bndes.gov.br/dataset/operacoes-financiamento";
    x.evidencias.extend(evidencias(&ops, url));
    x.consulta("bndes", "ok", format!("{} financiamento(s)", ops.len()));
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mascara_e_formato_do_cnpj() {
        assert_eq!(
            filtro(&json!({"cpf_cnpj": "**.*70.910/0001-**", "municipio_codigo": 3136702})),
            r#"{"cpf_cnpj": "**.*70.910/0001-**", "municipio_codigo": 3136702}"#
        );
        assert_eq!(
            codificar("{\"a\":\"**.*7/0\"}"),
            "%7B%22a%22%3A%22%2A%2A.%2A7%2F0%22%7D"
        );
        assert_eq!(
            mascara("12370910000195").as_deref(),
            Some("**.*70.910/0001-**")
        );
        assert_eq!(
            formatado("50227255000160").as_deref(),
            Some("50.227.255/0001-60")
        );
        assert_eq!(mascara("123"), None);
    }

    #[test]
    fn le_as_operacoes_e_monta_evidencias() {
        // formato real das duas bases (06/11/2026), campos que o Eng usa
        let v = serde_json::json!({"result": {"records": [
            {"cliente": "TRANSPORTES JCN LTDA.", "cpf_cnpj": "**.*70.910/0001-**", "municipio_codigo": 3136702,
             "data_da_contratacao": "2026-08-17T00:00:00", "valor_da_operacao_em_reais": 1079277,
             "produto": "BNDES FINAME", "instrumento_financeiro": "BK AQUISIÇÃO E COMERCIALIZAÇÃO – ÔNIBUS E CAMINHÃO",
             "subsetor_cnae_nome": "TRANSP ROD CARGA"},
            {"cliente": "DESTILARIA AGUA BONITA LTDA", "cnpj": "50.227.255/0001-60",
             "descricao_do_projeto": "APOIAR A   AMPLIAÇÃO DA FÁBRICA   ", "data_da_contratacao": "2024-08-31T00:00:00",
             "valor_contratado_reais": 50000000.0, "produto": "BNDES FINEM", "instrumento_financeiro": "-"}
        ]}});
        let ops = ler(&v);
        assert_eq!(ops.len(), 2);
        assert_eq!(
            ops[0].produto,
            "BNDES FINAME — BK AQUISIÇÃO E COMERCIALIZAÇÃO – ÔNIBUS E CAMINHÃO"
        );
        assert_eq!(
            ops[1].projeto.as_deref(),
            Some("APOIAR A AMPLIAÇÃO DA FÁBRICA")
        );
        let ev = evidencias(&ops, "u");
        assert_eq!(
            ev[0].fato,
            "2 financiamento(s) do BNDES desde 2024, R$ 51.079.277 contratados"
        );
        assert_eq!(ev[0].tema.as_deref(), Some("crescimento"));
        assert!(ev[1].fato.starts_with("Financiou pelo BNDES: BNDES FINAME"));
        assert_eq!(ev[1].tema.as_deref(), Some("frota_equipamentos"));
        assert_eq!(
            ev[2].fato,
            "Financiou pelo BNDES: APOIAR A AMPLIAÇÃO DA FÁBRICA (R$ 50.000.000)"
        );
    }
}
