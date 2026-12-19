//! Fontes públicas comuns ao Raio-X dos leads (Eng CRM) e ao Raio-X da obra (Eng ERP), fases 23 e 24 do acabamento
//! (`docs/acabamento/fase-23.md` e `fase-24.md`). Todas gratuitas; só o Portal da Transparência pede chave.
//!
//! | Fonte | Arquivo | O quê |
//! | --- | --- | --- |
//! | Obrasgov.br | [`obrasgov`] | contratos de obras federais pelo CNPJ do fornecedor; obras federais em execução na cidade (F23-R01) |
//! | Querido Diário | [`diarios`] | diários oficiais municipais que citam um CNPJ, um nome ou um número (F23-R02) |
//! | OpenStreetMap | [`predio`] | o contorno do prédio no ponto, a área e o tipo (F23-R08) |
//! | Portal da Transparência | [`transparencia`] | contratos federais pelo CNPJ do fornecedor; pede a chave gratuita (F24-R01) |
//! | Common Crawl | [`commoncrawl`] | as cópias públicas do site da empresa, quando o site não responde (F24-R05) |
//! | Diário de Juiz de Fora | [`diario_jf`] | os atos do Diário Oficial do Município que citam um termo (F24-R07) |
//!
//! Cada fonte tem o pedido (internet) e a leitura da resposta (`ler_*`, pura e testada com respostas no formato real).
//! Quem chama decide o que fazer com a falha: o Raio-X nunca cai por causa de uma fonte.

pub mod commoncrawl;
pub mod diario_jf;
pub mod diarios;
pub mod obrasgov;
pub mod predio;
pub mod transparencia;

use eng_plataforma::erro::{Erro, Resultado};
use serde_json::Value;
use std::time::Duration;

/// O cliente HTTP das fontes, com o nome do programa (o OpenStreetMap pede) e um prazo que não trava o Raio-X.
/// [F29-R02] No Windows, com o TLS do Windows (completa a cadeia do certificado, como o navegador).
pub fn cliente(programa: &str) -> Resultado<reqwest::Client> {
    let b = reqwest::Client::builder();
    #[cfg(windows)]
    let b = b.use_native_tls();
    b
        .user_agent(format!(
            "{programa} (Raio-X; github.com/EngenhariaDPG/ENG-CLAUDE)"
        ))
        .timeout(Duration::from_secs(30))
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
        .map_err(|e| Erro::Regra(format!("{fonte}: sem acesso: {}", explicar_erro(&e))))?;
    if !r.status().is_success() {
        return Err(Erro::Regra(format!("{fonte} respondeu {}", r.status())));
    }
    // [F29-R03] o texto primeiro: um servidor com defeito responde 200 com uma página de erro em HTML, e o erro do
    // JSON ("error decoding response body") não diz isso
    let texto = r
        .text()
        .await
        .map_err(|e| Erro::Regra(format!("{fonte}: a resposta caiu no meio: {}", explicar_erro(&e))))?;
    serde_json::from_str(&texto).map_err(|_| {
        let inicio: String = texto.trim_start().chars().take(1).collect();
        if inicio == "<" {
            Erro::Regra(format!("{fonte}: o servidor respondeu uma página de erro, não os dados ({})", resumo_html(&texto)))
        } else {
            Erro::Regra(format!("{fonte}: resposta fora do esperado"))
        }
    })
}

/// O texto de uma página de erro em HTML, sem as marcas e com no máximo 120 letras ("Error: runtime error: …").
fn resumo_html(html: &str) -> String {
    let mut s = String::new();
    let mut dentro = false;
    for c in html.chars() {
        match c {
            '<' => dentro = true,
            '>' => {
                dentro = false;
                s.push(' ');
            }
            _ if !dentro => s.push(c),
            _ => {}
        }
    }
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = s.find("Error").map(|i| &s[i..]).unwrap_or(&s).to_string();
    s.chars().take(120).collect()
}

/// [F28-R02, F29-R02] O erro de rede em português, com a causa de verdade (a corrente de erros do reqwest; a mensagem de
/// cima, "error sending request", não diz se foi o certificado, o DNS ou o tempo). O endereço sai.
pub fn explicar_erro(e: &reqwest::Error) -> String {
    let mut causas = Vec::new();
    let mut fonte: Option<&dyn std::error::Error> = std::error::Error::source(e);
    while let Some(c) = fonte {
        causas.push(c.to_string());
        fonte = c.source();
    }
    let tudo = causas.join(": ").to_lowercase();
    let dica = if e.is_timeout() || tudo.contains("timed out") {
        "o site demorou demais"
    } else if tudo.contains("certificate") || tudo.contains("certificado") || tudo.contains("unknownissuer") {
        "o certificado do site não conferiu"
    } else if tudo.contains("dns") || tudo.contains("resolve") || tudo.contains("no such host") || tudo.contains("nodename") {
        "o nome do site não foi achado (internet ou DNS)"
    } else if tudo.contains("refused") || tudo.contains("recusad") {
        "o site recusou a conexão"
    } else if tudo.contains("reset") || tudo.contains("closed") {
        "a conexão caiu no meio"
    } else if e.is_connect() {
        "não conectou no site"
    } else {
        "falha de rede"
    };
    match causas.last() {
        Some(c) => format!("{dica} ({c})"),
        None => format!("{dica} ({})", e.without_url_ref()),
    }
}

/// O texto do erro sem o endereço (o `without_url` do reqwest consome o erro).
trait SemUrl {
    fn without_url_ref(&self) -> String;
}

impl SemUrl for reqwest::Error {
    fn without_url_ref(&self) -> String {
        let s = self.to_string();
        match s.find(" for url (") {
            Some(i) => s[..i].to_string(),
            None => s,
        }
    }
}



/// O CNPJ com a máscara da Receita ("12.345.678/0001-90"); `None` se não tem 14 algarismos.
pub fn cnpj_formatado(cnpj: &str) -> Option<String> {
    let d: String = cnpj.chars().filter(char::is_ascii_digit).collect();
    (d.len() == 14).then(|| {
        format!(
            "{}.{}.{}/{}-{}",
            &d[0..2],
            &d[2..5],
            &d[5..8],
            &d[8..12],
            &d[12..14]
        )
    })
}

/// O texto em uma linha, cortado em `n` letras com "…" quando passa.
pub fn curto(s: &str, n: usize) -> String {
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= n {
        s
    } else {
        format!("{}…", s.chars().take(n).collect::<String>().trim_end())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F29-R03] A página de erro do Overpass vira uma frase curta.
    #[test]
    fn f29_r03_resumo_da_pagina_de_erro() {
        let html = "<?xml version=\"1.0\"?><html><head><title>OSM3S Response</title></head><body><p>The data</p>\
                    <p><strong>Error</strong>: runtime error: open64: 2 No such file</p></body></html>";
        assert_eq!(resumo_html(html), "Error : runtime error: open64: 2 No such file");
    }

    #[test]
    fn f23_r01_cnpj_com_mascara() {
        assert_eq!(
            cnpj_formatado("33356974000161").as_deref(),
            Some("33.356.974/0001-61")
        );
        assert_eq!(
            cnpj_formatado("33.356.974/0001-61").as_deref(),
            Some("33.356.974/0001-61")
        );
        assert_eq!(cnpj_formatado("123"), None);
        assert_eq!(curto("um  texto\nlongo demais", 8), "um texto…");
    }
}
