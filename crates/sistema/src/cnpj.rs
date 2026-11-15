//! Consulta de CNPJ nos dados abertos da Receita Federal.
//!
//! A Receita não oferece API gratuita própria; os dados públicos do CNPJ são publicados
//! mensalmente e servidos por APIs abertas. Tentamos, nesta ordem, até uma responder:
//! BrasilAPI → Minha Receita → CNPJá (open) → CNPJ.ws (pública).
//! Cada resposta é convertida para [`DadosReceita`]; campos ausentes ficam `None`.
//!
//! Fica na base comum porque os dois produtos consultam CNPJ (o Comercial ao cadastrar empresas, o
//! Eng ERP ao cadastrar clientes e fornecedores — ADR 0040). O `eng-base` reexporta este módulo.

use crate::db::{so_digitos, validar_cnpj};
use chrono::NaiveDate;
use eng_plataforma::erro::{Erro, Resultado};
use serde::Serialize;
use serde_json::Value;
use std::time::Duration;
use ts_rs::TS;

/// Sócio ou administrador da empresa na Receita.
#[derive(Debug, Clone, Serialize, Default, PartialEq, TS)]
pub struct Socio {
    /// Nome.
    pub nome: String,
    /// Qualificação na sociedade (administrador, sócio…)
    pub qualificacao: Option<String>,
}

/// Dados de uma empresa na Receita Federal, como as APIs públicas devolvem.
#[derive(Debug, Clone, Serialize, Default, PartialEq, TS)]
pub struct DadosReceita {
    /// CNPJ.
    pub cnpj: String,
    /// Razão social.
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// "ATIVA", "BAIXADA", "INAPTA", "SUSPENSA", "NULA"
    pub situacao: Option<String>,
    /// Data da última mudança de situação.
    pub data_situacao: Option<NaiveDate>,
    /// Data de abertura na Receita.
    pub data_abertura: Option<NaiveDate>,
    /// "6422-1/00 — Bancos múltiplos, com carteira comercial"
    pub cnae: Option<String>,
    /// Natureza jurídica (ex.: "206-2 — Sociedade Empresária Limitada")
    pub natureza_juridica: Option<String>,
    /// Porte da empresa na Receita.
    pub porte: Option<String>,
    /// Endereço (rua, número, complemento).
    pub endereco: Option<String>,
    /// Bairro.
    pub bairro: Option<String>,
    /// CEP.
    pub cep: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF (sigla do estado).
    pub uf: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Sócios e administradores.
    pub socios: Vec<Socio>,
    /// Qual API respondeu.
    pub fonte: String,
}

impl DadosReceita {
    /// A empresa está ativa na Receita? (situação vazia conta como ativa)
    pub fn ativa(&self) -> bool {
        self.situacao
            .as_deref()
            .map(|s| s.eq_ignore_ascii_case("ATIVA"))
            .unwrap_or(true)
    }
}

// ------------------------------------------------------------------ utilidades

fn txt(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => {
            let s = s.trim();
            (!s.is_empty()).then(|| s.to_string())
        }
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// Caminho tipo "a.b.c" num JSON.
fn em<'a>(v: &'a Value, caminho: &str) -> &'a Value {
    caminho
        .split('.')
        .fold(v, |acc, k| acc.get(k).unwrap_or(&Value::Null))
}

fn campo(v: &Value, caminho: &str) -> Option<String> {
    txt(em(v, caminho))
}

fn data(v: &Value, caminho: &str) -> Option<NaiveDate> {
    let s = campo(v, caminho)?;
    NaiveDate::parse_from_str(&s.chars().take(10).collect::<String>(), "%Y-%m-%d").ok()
}

/// Nome curto para título de tarefa: sem "Ltda", "ME", "EPP", "S/A"… no fim, capitalizado se veio
/// todo em maiúsculas e com até 28 letras (corta entre palavras, com "…").
pub fn nome_curto(nome: &str) -> String {
    const FIM: [&str; 11] = [
        "LTDA", "LTDA.", "ME", "EPP", "EIRELI", "MEI", "SA", "S/A", "S.A.", "S.A", "-",
    ];
    let base = if nome.chars().any(|c| c.is_lowercase()) {
        nome.to_string()
    } else {
        capitalizar(nome)
    };
    let mut palavras: Vec<&str> = base.split_whitespace().collect();
    while palavras.len() > 1
        && palavras
            .last()
            .is_some_and(|p| FIM.contains(&p.to_uppercase().as_str()))
    {
        palavras.pop();
    }
    let mut out = String::new();
    for p in &palavras {
        if !out.is_empty() && out.chars().count() + 1 + p.chars().count() > 28 {
            let corte = out.trim_end_matches([',', '-', ' ']).to_string();
            let fim = corte.rsplit_once(' ').map(|(_, f)| f.to_lowercase());
            // não termina em "de", "e", "da"…
            let corte = match fim.as_deref() {
                Some("de" | "da" | "do" | "das" | "dos" | "e" | "em") => corte
                    .rsplit_once(' ')
                    .map(|(c, _)| c.to_string())
                    .unwrap_or(corte),
                _ => corte,
            };
            return format!("{corte}…");
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(p);
    }
    out
}

/// "BANCO DO BRASIL SA" → "Banco do Brasil SA" (mantém siglas curtas em maiúsculas).
pub fn capitalizar(s: &str) -> String {
    const MINUSCULAS: [&str; 9] = ["da", "de", "do", "das", "dos", "e", "em", "a", "o"];
    const SIGLAS: [&str; 10] = [
        "SA", "S/A", "LTDA", "ME", "EPP", "EIRELI", "MEI", "S.A.", "CIA", "S.A",
    ];
    s.split_whitespace()
        .enumerate()
        .map(|(i, p)| {
            let maius = p.to_uppercase();
            let min = p.to_lowercase();
            if SIGLAS.contains(&maius.as_str()) {
                if maius == "LTDA" {
                    "Ltda".into()
                } else if maius == "CIA" {
                    "Cia".into()
                } else {
                    maius
                }
            } else if i > 0 && MINUSCULAS.contains(&min.as_str()) {
                min
            } else if p.chars().any(|c| c.is_ascii_digit()) || p.chars().count() <= 2 {
                // "BR", "KM", "II", "040", "3A": mantém como veio em maiúsculas
                maius
            } else {
                let mut cs = min.chars();
                match cs.next() {
                    Some(c) => c.to_uppercase().collect::<String>() + cs.as_str(),
                    None => String::new(),
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn cnae_formatado(codigo: Option<String>, descricao: Option<String>) -> Option<String> {
    // vem como número (6422100) e às vezes perde o zero à esquerda (111301 → 0111301)
    let cod = codigo
        .map(|c| so_digitos(&c))
        .filter(|c| (5..=7).contains(&c.len()))
        .map(|c| format!("{c:0>7}"));
    let cod = cod
        .filter(|c| c.len() == 7)
        .map(|c| format!("{}-{}/{}", &c[0..4], &c[4..5], &c[5..7]));
    match (cod, descricao) {
        (Some(c), Some(d)) => Some(format!("{c} — {d}")),
        (Some(c), None) => Some(c),
        (None, Some(d)) => Some(d),
        (None, None) => None,
    }
}

fn juntar_endereco(partes: &[Option<String>]) -> Option<String> {
    // [tipo + logradouro, número, complemento]
    let rua = partes.first().cloned().flatten();
    let numero = partes.get(1).cloned().flatten();
    let compl = partes.get(2).cloned().flatten();
    let mut s = capitalizar(&rua?);
    match numero.filter(|n| !matches!(n.to_uppercase().as_str(), "S/N" | "SN" | "S N")) {
        Some(n) => s.push_str(&format!(", {n}")),
        None => s.push_str(", s/n"),
    }
    if let Some(c) = compl {
        s.push_str(&format!(" — {}", capitalizar(&c)));
    }
    Some(s)
}

fn telefone(t: Option<String>) -> Option<String> {
    t.map(|t| so_digitos(&t))
        .filter(|d| d.len() >= 10 && d.len() <= 11)
}

fn email(e: Option<String>) -> Option<String> {
    e.map(|e| e.to_lowercase()).filter(|e| e.contains('@'))
}

// ------------------------------------------------------------- formatos de API

/// Formato do Minha Receita (o mesmo da BrasilAPI).
pub fn de_minha_receita(v: &Value, fonte: &str) -> Option<DadosReceita> {
    let razao = campo(v, "razao_social")?;
    let rua = match (
        campo(v, "descricao_tipo_de_logradouro"),
        campo(v, "logradouro"),
    ) {
        (Some(t), Some(l)) if !l.to_uppercase().starts_with(&t.to_uppercase()) => {
            Some(format!("{t} {l}"))
        }
        (_, l) => l,
    };
    let socios = em(v, "qsa")
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|s| {
                    Some(Socio {
                        nome: capitalizar(&campo(s, "nome_socio")?),
                        qualificacao: campo(s, "qualificacao_socio"),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Some(DadosReceita {
        cnpj: crate::db::normalizar_cnpj(&campo(v, "cnpj").unwrap_or_default()),
        razao_social: razao,
        nome_fantasia: campo(v, "nome_fantasia").map(|f| capitalizar(&f)),
        situacao: campo(v, "descricao_situacao_cadastral").map(|s| s.to_uppercase()),
        data_situacao: data(v, "data_situacao_cadastral"),
        data_abertura: data(v, "data_inicio_atividade"),
        cnae: cnae_formatado(campo(v, "cnae_fiscal"), campo(v, "cnae_fiscal_descricao")),
        natureza_juridica: campo(v, "natureza_juridica"),
        porte: campo(v, "porte"),
        endereco: juntar_endereco(&[rua, campo(v, "numero"), campo(v, "complemento")]),
        bairro: campo(v, "bairro").map(|b| capitalizar(&b)),
        cep: campo(v, "cep").map(|c| so_digitos(&c)),
        cidade: campo(v, "municipio").map(|c| capitalizar(&c)),
        uf: campo(v, "uf").map(|u| u.to_uppercase()),
        telefone: telefone(campo(v, "ddd_telefone_1")).or(telefone(campo(v, "ddd_telefone_2"))),
        email: email(campo(v, "email")),
        socios,
        fonte: fonte.into(),
    })
}

/// Formato do CNPJá (open.cnpja.com/office/<cnpj>).
pub fn de_cnpja(v: &Value) -> Option<DadosReceita> {
    let razao = campo(v, "company.name")?;
    let fone = em(v, "phones").as_array().and_then(|a| a.first()).map(|p| {
        format!(
            "{}{}",
            campo(p, "area").unwrap_or_default(),
            campo(p, "number").unwrap_or_default()
        )
    });
    let socios = em(v, "company.members")
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|m| {
                    Some(Socio {
                        nome: capitalizar(&campo(m, "person.name")?),
                        qualificacao: campo(m, "role.text"),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Some(DadosReceita {
        cnpj: crate::db::normalizar_cnpj(&campo(v, "taxId").unwrap_or_default()),
        razao_social: razao,
        nome_fantasia: campo(v, "alias").map(|f| capitalizar(&f)),
        situacao: campo(v, "status.text").map(|s| s.to_uppercase()),
        data_situacao: data(v, "statusDate"),
        data_abertura: data(v, "founded"),
        cnae: cnae_formatado(campo(v, "mainActivity.id"), campo(v, "mainActivity.text")),
        natureza_juridica: campo(v, "company.nature.text"),
        porte: campo(v, "company.size.text"),
        endereco: juntar_endereco(&[
            campo(v, "address.street"),
            campo(v, "address.number"),
            campo(v, "address.details"),
        ]),
        bairro: campo(v, "address.district").map(|b| capitalizar(&b)),
        cep: campo(v, "address.zip").map(|c| so_digitos(&c)),
        cidade: campo(v, "address.city").map(|c| capitalizar(&c)),
        uf: campo(v, "address.state").map(|u| u.to_uppercase()),
        telefone: telefone(fone),
        email: email(
            em(v, "emails")
                .as_array()
                .and_then(|a| a.first())
                .and_then(|e| campo(e, "address")),
        ),
        socios,
        fonte: "CNPJá".into(),
    })
}

/// Formato do CNPJ.ws público (publica.cnpj.ws/cnpj/<cnpj>).
pub fn de_cnpj_ws(v: &Value) -> Option<DadosReceita> {
    let razao = campo(v, "razao_social")?;
    let e = em(v, "estabelecimento");
    let rua = match (campo(e, "tipo_logradouro"), campo(e, "logradouro")) {
        (Some(t), Some(l)) => Some(format!("{t} {l}")),
        (_, l) => l,
    };
    let fone = match (campo(e, "ddd1"), campo(e, "telefone1")) {
        (Some(d), Some(t)) => Some(format!("{d}{t}")),
        _ => None,
    };
    let socios = em(v, "socios")
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|s| {
                    Some(Socio {
                        nome: capitalizar(&campo(s, "nome")?),
                        qualificacao: campo(s, "qualificacao_socio.descricao"),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Some(DadosReceita {
        cnpj: crate::db::normalizar_cnpj(&campo(e, "cnpj").unwrap_or_default()),
        razao_social: razao,
        nome_fantasia: campo(e, "nome_fantasia").map(|f| capitalizar(&f)),
        situacao: campo(e, "situacao_cadastral").map(|s| s.to_uppercase()),
        data_situacao: data(e, "data_situacao_cadastral"),
        data_abertura: data(e, "data_inicio_atividade"),
        cnae: cnae_formatado(
            campo(e, "atividade_principal.id").or(campo(e, "atividade_principal.subclasse")),
            campo(e, "atividade_principal.descricao"),
        ),
        natureza_juridica: campo(v, "natureza_juridica.descricao"),
        porte: campo(v, "porte.descricao"),
        endereco: juntar_endereco(&[rua, campo(e, "numero"), campo(e, "complemento")]),
        bairro: campo(e, "bairro").map(|b| capitalizar(&b)),
        cep: campo(e, "cep").map(|c| so_digitos(&c)),
        cidade: campo(e, "cidade.nome").map(|c| capitalizar(&c)),
        uf: campo(e, "estado.sigla").map(|u| u.to_uppercase()),
        telefone: telefone(fone),
        email: email(campo(e, "email")),
        socios,
        fonte: "CNPJ.ws".into(),
    })
}

// ------------------------------------------------------------------ consulta

enum Url {
    Fixa(fn(&str) -> String),
    Modelo(String),
}

impl Url {
    fn montar(&self, cnpj: &str) -> String {
        match self {
            Url::Fixa(f) => f(cnpj),
            Url::Modelo(m) => m.replace("{cnpj}", cnpj),
        }
    }
}

struct Fonte {
    nome: &'static str,
    url: Url,
    converter: fn(&Value) -> Option<DadosReceita>,
}

const FONTES: &[Fonte] = &[
    Fonte {
        nome: "BrasilAPI",
        url: Url::Fixa(|c| format!("https://brasilapi.com.br/api/cnpj/v1/{c}")),
        converter: |v| de_minha_receita(v, "BrasilAPI"),
    },
    Fonte {
        nome: "Minha Receita",
        url: Url::Fixa(|c| format!("https://minhareceita.org/{c}")),
        converter: |v| de_minha_receita(v, "Minha Receita"),
    },
    Fonte {
        nome: "CNPJá",
        url: Url::Fixa(|c| format!("https://open.cnpja.com/office/{c}")),
        converter: de_cnpja,
    },
    Fonte {
        nome: "CNPJ.ws",
        url: Url::Fixa(|c| format!("https://publica.cnpj.ws/cnpj/{c}")),
        converter: de_cnpj_ws,
    },
];

enum Falha {
    /// A fonte respondeu que o CNPJ não existe.
    NaoExiste,
    /// Fora do ar, limite de consultas, formato inesperado: tenta a próxima.
    Outra(String),
}

async fn tentar(cliente: &reqwest::Client, f: &Fonte, cnpj: &str) -> Result<DadosReceita, Falha> {
    let r = cliente
        .get(f.url.montar(cnpj))
        .send()
        .await
        .map_err(|e| Falha::Outra(format!("{}: {e}", f.nome)))?;
    let status = r.status();
    if status.as_u16() == 404 {
        return Err(Falha::NaoExiste);
    }
    if !status.is_success() {
        return Err(Falha::Outra(format!(
            "{}: HTTP {}",
            f.nome,
            status.as_u16()
        )));
    }
    let v: Value = r
        .json()
        .await
        .map_err(|e| Falha::Outra(format!("{}: resposta inválida ({e})", f.nome)))?;
    let mut d =
        (f.converter)(&v).ok_or_else(|| Falha::Outra(format!("{}: formato inesperado", f.nome)))?;
    if d.cnpj.is_empty() {
        d.cnpj = cnpj.to_string();
    }
    Ok(d)
}

/// Consulta o CNPJ nas fontes abertas. Erro de validação se o CNPJ for inválido;
/// `NaoEncontrado` se as fontes disserem que não existe.
pub async fn consultar(cnpj: &str) -> Resultado<DadosReceita> {
    let cnpj = validar_cnpj(cnpj)?;
    let cliente = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .connect_timeout(Duration::from_secs(5))
        .user_agent(concat!("Eng/", env!("CARGO_PKG_VERSION"), " (CRM local)"))
        .build()
        .map_err(|e| Erro::Io(e.to_string()))?;
    let mut falhas = vec![];
    let mut nao_existe = 0;
    // ENG_CNPJ_URL: fonte alternativa no formato Minha Receita (ex.: instância própria,
    // ou testes). Aceita várias separadas por vírgula; `{cnpj}` é substituído.
    let extras: Vec<Fonte> = std::env::var("ENG_CNPJ_URL")
        .map(|v| {
            v.split(',')
                .filter(|u| !u.trim().is_empty())
                .map(|u| Fonte {
                    nome: "Fonte configurada",
                    url: Url::Modelo(u.trim().to_string()),
                    converter: |v| de_minha_receita(v, "Fonte configurada"),
                })
                .collect()
        })
        .unwrap_or_default();
    let fontes: Vec<&Fonte> = if extras.is_empty() {
        FONTES.iter().collect()
    } else {
        extras.iter().collect()
    };
    for f in fontes {
        match tentar(&cliente, f, &cnpj).await {
            Ok(d) => return Ok(d),
            Err(Falha::NaoExiste) => {
                nao_existe += 1;
                // duas fontes dizendo que não existe já basta
                if nao_existe >= 2 {
                    break;
                }
            }
            Err(Falha::Outra(m)) => {
                tracing::warn!("consulta CNPJ: {m}");
                falhas.push(m);
            }
        }
    }
    if nao_existe > 0 {
        return Err(Erro::Regra(
            "Este CNPJ não consta na base da Receita Federal. Confira os números.".into(),
        ));
    }
    Err(Erro::Regra(format!(
        "Não consegui consultar a Receita agora (sem internet ou serviços fora do ar). Preencha à mão ou tente de novo. [{}]",
        falhas.join("; ")
    )))
}

#[cfg(test)]
mod testes {
    #[test]
    fn nome_curto_para_tarefa() {
        assert_eq!(
            nome_curto("AAA ARSENIC ARQUITETURA E CONSTRUCAO LTDA"),
            "Aaa Arsenic Arquitetura…"
        );
        assert_eq!(nome_curto("Alfa Engenharia Ltda"), "Alfa Engenharia");
        assert_eq!(
            nome_curto("PADARIA E CONFEITARIA DE JUIZ DE FORA ME"),
            "Padaria e Confeitaria…"
        );
        assert_eq!(nome_curto("Beta"), "Beta");
    }

    use super::*;
    use serde_json::json;

    #[test]
    fn converte_minha_receita() {
        let v = json!({
            "cnpj": "33000167000101",
            "razao_social": "PETROLEO BRASILEIRO S A PETROBRAS",
            "nome_fantasia": "PETROBRAS - EDISE",
            "descricao_situacao_cadastral": "ATIVA",
            "data_situacao_cadastral": "2005-11-03",
            "data_inicio_atividade": "1966-09-28",
            "cnae_fiscal": 600001,
            "cnae_fiscal_descricao": "Extração de petróleo e gás natural",
            "natureza_juridica": "Sociedade de Economia Mista",
            "porte": "DEMAIS",
            "descricao_tipo_de_logradouro": "AVENIDA",
            "logradouro": "REPUBLICA DO CHILE",
            "numero": "65",
            "complemento": "ANDAR 7",
            "bairro": "CENTRO",
            "cep": "20031912",
            "uf": "RJ",
            "municipio": "RIO DE JANEIRO",
            "ddd_telefone_1": "2132242164",
            "email": "SECRETARIA@PETROBRAS.COM.BR",
            "qsa": [{ "nome_socio": "JOSE DA SILVA", "qualificacao_socio": "Diretor" }]
        });
        let d = de_minha_receita(&v, "BrasilAPI").unwrap();
        assert_eq!(d.razao_social, "PETROLEO BRASILEIRO S A PETROBRAS");
        assert_eq!(d.nome_fantasia.as_deref(), Some("Petrobras - Edise"));
        assert_eq!(d.situacao.as_deref(), Some("ATIVA"));
        assert!(d.ativa());
        assert_eq!(
            d.cnae.as_deref(),
            Some("0600-0/01 — Extração de petróleo e gás natural")
        );
        assert_eq!(
            d.endereco.as_deref(),
            Some("Avenida Republica do Chile, 65 — Andar 7")
        );
        assert_eq!(d.cidade.as_deref(), Some("Rio de Janeiro"));
        assert_eq!(d.cep.as_deref(), Some("20031912"));
        assert_eq!(d.telefone.as_deref(), Some("2132242164"));
        assert_eq!(d.email.as_deref(), Some("secretaria@petrobras.com.br"));
        assert_eq!(d.socios[0].nome, "Jose da Silva");
        assert_eq!(d.data_abertura, NaiveDate::from_ymd_opt(1966, 9, 28));
    }

    #[test]
    fn cnae_com_zero_a_esquerda() {
        // cnae_fiscal vem como número: 6422100 (7 dígitos) ou 111301 (perde o zero)
        assert_eq!(
            cnae_formatado(Some("6422100".into()), Some("Bancos".into())).as_deref(),
            Some("6422-1/00 — Bancos")
        );
    }

    #[test]
    fn converte_cnpja() {
        let v = json!({
            "taxId": "00000000000191",
            "alias": "Direcao Geral",
            "founded": "1966-08-01",
            "status": { "id": 2, "text": "Ativa" },
            "company": { "name": "BANCO DO BRASIL SA", "nature": { "text": "Sociedade de Economia Mista" },
                         "size": { "text": "Demais" }, "members": [ { "person": { "name": "FULANO DE TAL" }, "role": { "text": "Presidente" } } ] },
            "address": { "street": "Quadra Saun Quadra 5 Bloco B", "number": "S/N", "district": "Asa Norte",
                         "city": "Brasília", "state": "DF", "zip": "70040912" },
            "phones": [ { "area": "61", "number": "34939002" } ],
            "emails": [ { "address": "secex@bb.com.br" } ],
            "mainActivity": { "id": 6422100, "text": "Bancos múltiplos, com carteira comercial" }
        });
        let d = de_cnpja(&v).unwrap();
        assert_eq!(d.razao_social, "BANCO DO BRASIL SA");
        assert_eq!(d.situacao.as_deref(), Some("ATIVA"));
        assert_eq!(d.uf.as_deref(), Some("DF"));
        assert_eq!(d.telefone.as_deref(), Some("6134939002"));
        assert_eq!(
            d.cnae.as_deref(),
            Some("6422-1/00 — Bancos múltiplos, com carteira comercial")
        );
        assert!(d.endereco.unwrap().ends_with(", s/n"));
        assert_eq!(d.socios[0].qualificacao.as_deref(), Some("Presidente"));
    }

    #[test]
    fn converte_cnpj_ws() {
        let v = json!({
            "razao_social": "EMPRESA TESTE LTDA",
            "porte": { "descricao": "Micro Empresa" },
            "natureza_juridica": { "descricao": "Sociedade Empresária Limitada" },
            "socios": [ { "nome": "MARIA DOS SANTOS", "qualificacao_socio": { "descricao": "Sócio-Administrador" } } ],
            "estabelecimento": {
                "cnpj": "11222333000181", "nome_fantasia": "TESTE", "situacao_cadastral": "Baixada",
                "data_inicio_atividade": "2010-05-20", "tipo_logradouro": "RUA", "logradouro": "HALFELD",
                "numero": "100", "bairro": "CENTRO", "cep": "36010000", "ddd1": "32", "telefone1": "32150000",
                "email": "contato@teste.com.br",
                "atividade_principal": { "id": "7112000", "descricao": "Serviços de engenharia" },
                "cidade": { "nome": "Juiz de Fora" }, "estado": { "sigla": "MG" }
            }
        });
        let d = de_cnpj_ws(&v).unwrap();
        assert_eq!(d.cidade.as_deref(), Some("Juiz de Fora"));
        assert_eq!(d.endereco.as_deref(), Some("Rua Halfeld, 100"));
        assert!(!d.ativa());
        assert_eq!(d.porte.as_deref(), Some("Micro Empresa"));
        assert_eq!(
            d.cnae.as_deref(),
            Some("7112-0/00 — Serviços de engenharia")
        );
    }

    #[test]
    fn capitaliza_nomes() {
        assert_eq!(capitalizar("BANCO DO BRASIL SA"), "Banco do Brasil SA");
        assert_eq!(
            capitalizar("MUNCK FORTE TRANSPORTES LTDA"),
            "Munck Forte Transportes Ltda"
        );
        assert_eq!(capitalizar("JUIZ DE FORA"), "Juiz de Fora");
        assert_eq!(
            capitalizar("RODOVIA BR 040 KM 768"),
            "Rodovia BR 040 KM 768"
        );
    }

    #[test]
    fn formato_desconhecido_vira_none() {
        assert!(de_minha_receita(&json!({ "erro": "x" }), "x").is_none());
        assert!(de_cnpja(&json!([])).is_none());
    }
}
