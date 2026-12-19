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

/// [F28-R02] O erro de rede em português, com a causa (a implementação está em `eng_fontes`, a caixa mais baixa que
/// faz pedidos na internet; as fontes do Raio-X usam a mesma).
pub use eng_fontes::explicar_erro as explicar;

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
