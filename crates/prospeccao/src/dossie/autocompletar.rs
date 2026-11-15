//! Autocompletar do Google: o que muita gente digita junto com o nome da empresa
//! (`suggestqueries.google.com`, público e sem chave). É agregado e anônimo: não revela o que uma
//! pessoa pesquisou. Empresa pequena quase nunca tem sugestão; empresa conhecida, sim.

use super::{evidencia, Alvo, Extras};
use eng_plataforma::texto::normalizar;
use serde_json::Value;

/// As sugestões da resposta (`["consulta", ["sugestão", …], …]`), sem a própria consulta.
pub fn ler(resposta: &str, consulta: &str) -> Vec<String> {
    let Ok(j) = serde_json::from_str::<Value>(resposta) else {
        return vec![];
    };
    let q = normalizar(consulta.trim());
    j[1].as_array()
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| normalizar(s) != q && !s.is_empty())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

/// As evidências: uma por sugestão que acrescenta algo ao nome (fracas: é o que se pesquisa, não um
/// fato verificado).
pub fn evidencias(sugestoes: &[String], consulta: &str) -> Vec<super::Evidencia> {
    sugestoes
        .iter()
        .take(6)
        .map(|s| {
            let url = format!("https://www.google.com/search?q={}", s.replace(' ', "+"));
            evidencia(
                "autocompletar",
                format!("\"{s}\" (pesquisado junto com \"{}\")", consulta.trim()),
                "fraca",
                Some(url),
            )
        })
        .collect()
}

/// Consulta o autocompletar com o nome e a cidade.
pub async fn coletar(http: &reqwest::Client, alvo: &Alvo, x: &mut Extras) {
    let consulta = format!("{} {}", alvo.nome, alvo.cidade.clone().unwrap_or_default());
    let r = http
        .get("https://suggestqueries.google.com/complete/search")
        .query(&[
            ("client", "firefox"),
            ("hl", "pt-BR"),
            ("gl", "br"),
            ("q", consulta.trim()),
        ])
        .send()
        .await;
    let corpo = match r {
        Ok(r) if r.status().is_success() => r.text().await.unwrap_or_default(),
        Ok(r) => {
            return x.consulta(
                "autocompletar",
                "falhou",
                format!("O Google respondeu {}", r.status()),
            )
        }
        Err(e) => return x.consulta("autocompletar", "falhou", e.to_string()),
    };
    let s = ler(&corpo, &consulta);
    if s.is_empty() {
        return x.consulta(
            "autocompletar",
            "nada",
            "Ninguém pesquisa nada junto com o nome",
        );
    }
    x.evidencias.extend(evidencias(&s, &consulta));
    x.consulta(
        "autocompletar",
        "ok",
        format!("{} sugestão(ões)", s.len().min(6)),
    );
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_as_sugestoes_sem_a_propria_consulta() {
        // formato real (05/11/2026)
        let r = r#"["pmoc ",["pmoc o que é","pmoc ar condicionado","pmoc"],[],{"google:suggestsubtypes":[[512]]}]"#;
        assert_eq!(
            ler(r, "pmoc "),
            vec!["pmoc o que é", "pmoc ar condicionado"]
        );
        assert!(ler(
            r#"["transmovimento juiz de fora",[]]"#,
            "transmovimento juiz de fora"
        )
        .is_empty());
        assert!(ler("<html>", "x").is_empty());
        let ev = evidencias(&["acme vagas".into()], "acme ");
        assert_eq!(ev[0].fato, "\"acme vagas\" (pesquisado junto com \"acme\")");
        assert_eq!(ev[0].forca, "fraca");
    }
}
