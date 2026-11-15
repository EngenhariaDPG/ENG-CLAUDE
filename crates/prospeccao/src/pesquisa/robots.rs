//! O robots.txt de cada site: o que o pesquisador pode ler.
/// Regras `Disallow`/`Allow` para `User-agent: *` (ou Eng).
#[derive(Debug, Clone, Default)]
pub struct Robots {
    regras: Vec<(bool, String)>,
}

impl Robots {
    /// Lê o `robots.txt`
    pub fn interpretar(txt: &str) -> Robots {
        let mut regras = Vec::new();
        let mut nosso = false;
        let mut lendo_agentes = false;
        for linha in txt.lines() {
            let l = linha.split('#').next().unwrap_or("").trim();
            let Some((k, v)) = l.split_once(':') else {
                continue;
            };
            let k = k.trim().to_lowercase();
            let v = v.trim();
            match k.as_str() {
                "user-agent" => {
                    if !lendo_agentes {
                        nosso = false;
                    }
                    lendo_agentes = true;
                    let a = v.to_lowercase();
                    if a == "*" || a.contains("eng") {
                        nosso = true;
                    }
                }
                "disallow" | "allow" => {
                    lendo_agentes = false;
                    if nosso && !v.is_empty() {
                        regras.push((k == "allow", v.to_string()));
                    }
                }
                _ => lendo_agentes = false,
            }
        }
        Robots { regras }
    }

    /// O site permite ler este caminho?
    pub fn permite(&self, caminho: &str) -> bool {
        // a regra mais específica (mais longa) vence
        let mut melhor: Option<(usize, bool)> = None;
        for (permite, prefixo) in &self.regras {
            let p = prefixo.trim_end_matches('*').trim_end_matches('$');
            if caminho.starts_with(p) && melhor.is_none_or(|(n, _)| p.len() > n) {
                melhor = Some((p.len(), *permite));
            }
        }
        melhor.map(|(_, a)| a).unwrap_or(true)
    }
}
