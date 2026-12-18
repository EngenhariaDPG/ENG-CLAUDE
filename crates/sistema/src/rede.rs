//! Os clientes HTTP dos downloads do governo (fase 28, F28-R01) e a explicação dos erros de rede em português.
//!
//! No Windows, os downloads usam o TLS do próprio Windows (o mesmo do Edge). Ele completa a cadeia do certificado
//! quando o site manda a cadeia pela metade (comum nos sites do governo) e aceita o certificado do antivírus que
//! inspeciona o HTTPS. O TLS do Rust (rustls) recusa os dois casos e o download falhava só no Eng. No Linux, segue o
//! rustls com os certificados do sistema.

/// O construtor do cliente com o TLS do sistema no Windows.
pub fn construtor() -> reqwest::ClientBuilder {
    let b = reqwest::Client::builder();
    #[cfg(windows)]
    let b = b.use_native_tls();
    b
}

/// [F28-R02] O erro de rede em português, com a causa de verdade (a corrente de erros do reqwest; a mensagem de
/// cima, "error sending request", não diz se foi o certificado, o DNS ou o tempo). O endereço sai.
pub fn explicar(e: &reqwest::Error) -> String {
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

#[cfg(test)]
mod testes {
    use super::*;

    /// [F28-R01] O construtor monta o cliente (no Windows, com o TLS do Windows; no Linux, com o rustls) e o cliente
    /// dos downloads (`ia::http`) também.
    #[test]
    fn f28_r01_construtor() {
        assert!(construtor().user_agent("Eng").build().is_ok());
        assert!(crate::ia::http().is_ok());
    }

    /// [F28-R02] Um endereço fechado vira uma frase em português, com a causa e sem o endereço.
    #[tokio::test]
    async fn f28_r02_erro_explicado() {
        let e = construtor()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap()
            .get("http://127.0.0.1:9/x?segredo=1")
            .send()
            .await
            .unwrap_err();
        let t = explicar(&e);
        assert!(t.starts_with("o site recusou a conexão") || t.starts_with("não conectou"), "{t}");
        assert!(!t.contains("segredo"), "{t}");
    }
}
