//! Impressão de listas JSON como tabela alinhada no terminal.

use serde_json::Value;

pub struct Coluna {
    pub titulo: &'static str,
    pub campo: &'static str,
    pub dinheiro: bool,
}

impl Coluna {
    /// Coluna de texto.
    pub fn texto(titulo: &'static str, campo: &'static str) -> Self {
        Coluna {
            titulo,
            campo,
            dinheiro: false,
        }
    }
    /// Coluna de dinheiro.
    pub fn dinheiro(titulo: &'static str, campo: &'static str) -> Self {
        Coluna {
            titulo,
            campo,
            dinheiro: true,
        }
    }
}

/// "1234.5" → "R$ 1.234,50"
pub fn dinheiro(v: &Value) -> String {
    let s = match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return "-".into(),
    };
    let n: f64 = s.parse().unwrap_or(0.0);
    let txt = format!("{:.2}", n.abs());
    let (int, dec) = txt.split_once('.').unwrap_or((&txt, "00"));
    let mut out = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    format!("{}R$ {out},{dec}", if n < 0.0 { "-" } else { "" })
}

fn celula(v: &Value, c: &Coluna) -> String {
    if c.dinheiro {
        return dinheiro(v);
    }
    match v {
        Value::Null => "-".into(),
        Value::String(s) => s.clone(),
        outro => outro.to_string(),
    }
}

fn largura(s: &str) -> usize {
    s.chars().count()
}

/// Imprime a lista como tabela.
pub fn imprimir(lista: &Value, colunas: &[Coluna]) {
    let linhas: Vec<Vec<String>> = lista
        .as_array()
        .into_iter()
        .flatten()
        .map(|item| colunas.iter().map(|c| celula(&item[c.campo], c)).collect())
        .collect();
    if linhas.is_empty() {
        println!("(nenhum registro)");
        return;
    }
    let mut larg: Vec<usize> = colunas.iter().map(|c| largura(c.titulo)).collect();
    for l in &linhas {
        for (i, v) in l.iter().enumerate() {
            larg[i] = larg[i].max(largura(v)).min(48);
        }
    }
    let fmt = |v: &str, i: usize, dir: bool| {
        let v: String = if largura(v) > larg[i] {
            v.chars().take(larg[i] - 1).collect::<String>() + "…"
        } else {
            v.to_string()
        };
        let pad = " ".repeat(larg[i] - largura(&v));
        if dir {
            format!("{pad}{v}")
        } else {
            format!("{v}{pad}")
        }
    };
    let cab: Vec<String> = colunas
        .iter()
        .enumerate()
        .map(|(i, c)| fmt(c.titulo, i, c.dinheiro))
        .collect();
    println!("{}", cab.join("  "));
    println!(
        "{}",
        larg.iter()
            .map(|l| "─".repeat(*l))
            .collect::<Vec<_>>()
            .join("  ")
    );
    for l in linhas {
        let cel: Vec<String> = l
            .iter()
            .enumerate()
            .map(|(i, v)| fmt(v, i, colunas[i].dinheiro))
            .collect();
        println!("{}", cel.join("  "));
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn formata_dinheiro() {
        assert_eq!(dinheiro(&json!("1234567.891")), "R$ 1.234.567,89");
        assert_eq!(dinheiro(&json!(null)), "-");
    }
}
