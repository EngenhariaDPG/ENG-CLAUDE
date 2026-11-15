//! O esquema da resposta e a gramática GBNF que o llama.cpp segue.

use super::*;

/// Formato esperado da resposta. Vira uma gramática GBNF para o llama.cpp.
#[derive(Debug, Clone)]
pub enum Esquema {
    /// Um texto.
    Texto,
    /// Texto sem colchetes/chaves (impede "[Nome do cliente]" em mensagens).
    Mensagem,
    /// Um número inteiro entre `min` e `max`
    Inteiro {
        /// Menor valor aceito.
        min: u32,
        /// Maior valor aceito.
        max: u32,
    },
    /// Uma lista de textos.
    ListaTexto {
        /// Máximo de itens.
        max: u32,
    },
    /// Um objeto com estes campos, nesta ordem.
    Objeto(Vec<(&'static str, Esquema)>),
    /// Uma lista de objetos.
    ListaObjeto {
        /// O formato de cada item.
        item: Box<Esquema>,
        /// Máximo de itens.
        max: u32,
    },
    /// Um destes textos (ex.: a ferramenta escolhida pelo assistente).
    Escolha(Vec<String>),
    /// Número inteiro sem limite fixo (ids).
    Id,
    /// Número com até 2 casas (valores).
    Numero,
    /// Verdadeiro ou falso.
    Booleano,
    /// Data AAAA-MM-DD.
    Data,
    /// O valor ou `null`.
    Opcional(Box<Esquema>),
}

impl Esquema {
    /// A gramática GBNF que obriga o modelo a responder neste formato.
    pub fn gramatica(&self) -> String {
        let mut regras: Vec<String> = Vec::new();
        let raiz = self.regra(&mut regras, "root");
        let mut g = format!("root ::= {raiz}\n");
        for r in regras {
            g.push_str(&r);
            g.push('\n');
        }
        g.push_str(
            r#"ws ::= [ \n]{0,2}
string ::= "\"" char{0,1500} "\""
char ::= [^"\\\x00-\x1F] | "\\" (["\\/bfnrt] | "u" [0-9a-fA-F]{4})
mensagem ::= "\"" charm{0,2500} "\""
charm ::= [^"\\\x00-\x1F\x5B\x5D{}] | "\\" (["\\/nt] | "u" [0-9a-fA-F]{4})
id ::= [1-9] [0-9]{0,11}
numero ::= "-"? [0-9]{1,12} ("." [0-9]{1,2})?
booleano ::= "true" | "false"
data ::= "\"" [12] [0-9]{3} "-" [01] [0-9] "-" [0-3] [0-9] "\""
"#,
        );
        g
    }

    fn regra(&self, regras: &mut Vec<String>, nome: &str) -> String {
        match self {
            Esquema::Texto => "string".into(),
            Esquema::Mensagem => "mensagem".into(),
            Esquema::Inteiro { min, max } => {
                // enumera os valores (0–100 é pequeno o suficiente)
                let alternativas: Vec<String> =
                    (*min..=*max).rev().map(|n| format!("\"{n}\"")).collect();
                let r = format!("{nome}-int");
                regras.push(format!("{r} ::= {}", alternativas.join(" | ")));
                r
            }
            Esquema::ListaTexto { max } => {
                let r = format!("{nome}-lista");
                regras.push(format!(
                    "{r} ::= \"[\" ws ( string ( \",\" ws string ){{0,{}}} )? ws \"]\"",
                    max.saturating_sub(1)
                ));
                r
            }
            Esquema::ListaObjeto { item, max } => {
                let it = item.regra(regras, &format!("{nome}-item"));
                let r = format!("{nome}-lista");
                regras.push(format!(
                    "{r} ::= \"[\" ws ( {it} ( \",\" ws {it} ){{0,{}}} )? ws \"]\"",
                    max.saturating_sub(1)
                ));
                r
            }
            Esquema::Escolha(opcoes) => {
                let r = format!("{nome}-escolha");
                let alt: Vec<String> = opcoes
                    .iter()
                    .map(|o| format!("\"\\\"{}\\\"\"", o.replace(['"', '\\'], "")))
                    .collect();
                regras.push(format!("{r} ::= {}", alt.join(" | ")));
                r
            }
            Esquema::Id => "id".into(),
            Esquema::Numero => "numero".into(),
            Esquema::Booleano => "booleano".into(),
            Esquema::Data => "data".into(),
            Esquema::Opcional(e) => {
                let sub = e.regra(regras, &format!("{nome}-v"));
                let r = format!("{nome}-opc");
                regras.push(format!("{r} ::= {sub} | \"null\""));
                r
            }
            Esquema::Objeto(campos) => {
                let r = if nome == "root" {
                    "obj".to_string()
                } else {
                    format!("{nome}-obj")
                };
                let mut partes = Vec::new();
                for (campo, e) in campos {
                    let sub = e.regra(regras, &format!("{nome}-{campo}"));
                    partes.push(format!("\"\\\"{campo}\\\"\" ws \":\" ws {sub}"));
                }
                regras.push(format!(
                    "{r} ::= \"{{\" ws {} ws \"}}\"",
                    partes.join(" \",\" ws ")
                ));
                r
            }
        }
    }

    /// Exemplo do formato (para servidores externos sem gramática).
    pub fn exemplo(&self) -> String {
        fn ex(e: &Esquema) -> Value {
            match e {
                Esquema::Texto | Esquema::Mensagem => json!("texto"),
                Esquema::Inteiro { min, max } => json!((min + max) / 2),
                Esquema::Escolha(o) => json!(o.first().cloned().unwrap_or_default()),
                Esquema::Id => json!(1),
                Esquema::Numero => json!(0),
                Esquema::Booleano => json!(false),
                Esquema::Data => json!("2026-01-31"),
                Esquema::Opcional(e) => ex(e),
                Esquema::ListaTexto { .. } => json!(["texto"]),
                Esquema::ListaObjeto { item, .. } => json!([ex(item)]),
                Esquema::Objeto(c) => {
                    let mut m = serde_json::Map::new();
                    for (k, v) in c {
                        m.insert((*k).into(), ex(v));
                    }
                    Value::Object(m)
                }
            }
        }
        ex(self).to_string()
    }
}
