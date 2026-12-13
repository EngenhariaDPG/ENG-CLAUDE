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
pub fn cliente(programa: &str) -> Resultado<reqwest::Client> {
    reqwest::Client::builder()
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
        .map_err(|e| Erro::Regra(format!("{fonte}: sem acesso (internet?): {e}")))?;
    if !r.status().is_success() {
        return Err(Erro::Regra(format!("{fonte} respondeu {}", r.status())));
    }
    r.json()
        .await
        .map_err(|e| Erro::Regra(format!("{fonte}: resposta fora do esperado: {e}")))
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
