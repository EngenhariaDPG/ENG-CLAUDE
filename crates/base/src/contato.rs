//! Telefones e e-mails brasileiros: normalizar, comparar, conferir o formato e mostrar.
//!
//! Funções puras, sem banco: usadas pela validação de contatos, pelas campanhas (lista de
//! descartados, WhatsApp), pelo CRM e pelo raio-X. Os contatos escolhidos depois da validação
//! ([`ContatosValidos`]) também moram aqui, porque a campanha guarda e a validação escreve.

use eng_sistema::db;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Os contatos escolhidos para a abordagem depois da validação.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
pub struct ContatosValidos {
    /// Telefone.
    pub telefone: Option<String>,
    /// WhatsApp.
    pub whatsapp: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Valores que não devem ser usados (contador, inválido, errado).
    #[serde(default)]
    pub descartados: Vec<String>,
}

/// DDDs que existem no Brasil.
const DDDS: [u8; 67] = [
    11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 24, 27, 28, 31, 32, 33, 34, 35, 37, 38, 41, 42, 43,
    44, 45, 46, 47, 48, 49, 51, 53, 54, 55, 61, 62, 63, 64, 65, 66, 67, 68, 69, 71, 73, 74, 75, 77,
    79, 81, 82, 83, 84, 85, 86, 87, 88, 89, 91, 92, 93, 94, 95, 96, 97, 98, 99,
];

/// Só dígitos, com DDD, sem o 55 nem o zero de operadora. `None` se não tiver cara de telefone.
pub fn normalizar_telefone(t: &str) -> Option<String> {
    let mut d = db::so_digitos(t);
    if (d.len() == 12 || d.len() == 13) && d.starts_with("55") {
        d = d[2..].to_string();
    }
    if (d.len() == 11 || d.len() == 12) && d.starts_with('0') {
        d = d[1..].to_string();
    }
    (d.len() == 10 || d.len() == 11).then_some(d)
}

/// Chave para comparar: DDD + 8 últimos dígitos (o "9" do celular não importa).
pub fn chave_telefone(t: &str) -> Option<String> {
    let d = normalizar_telefone(t)?;
    Some(format!("{}{}", &d[..2], &d[d.len() - 8..]))
}

/// Celular: 11 dígitos com o 9 depois do DDD.
pub fn e_celular(t: &str) -> bool {
    normalizar_telefone(t).is_some_and(|d| d.len() == 11 && d.as_bytes()[2] == b'9')
}

/// Problema no formato do telefone (DDD que não existe, número fora do padrão).
pub fn problema_telefone(t: &str) -> Option<String> {
    let Some(d) = normalizar_telefone(t) else {
        return Some("número com tamanho fora do padrão".into());
    };
    let ddd: u8 = d[..2].parse().unwrap_or(0);
    if !DDDS.contains(&ddd) {
        return Some(format!("o DDD {ddd} não existe"));
    }
    let n = &d[2..];
    if n.chars().all(|c| c == n.as_bytes()[0] as char) {
        return Some("número repetido (preenchimento de cadastro)".into());
    }
    let p = n.as_bytes()[0];
    match n.len() {
        9 if p != b'9' => Some("celular com 9 dígitos deve começar com 9".into()),
        8 if p == b'0' || p == b'1' => Some("número fixo não começa com 0 ou 1".into()),
        _ => None,
    }
}

/// Telefone para mostrar: (31) 3333-4444 / (31) 98888-7777.
pub fn formatar_telefone(t: &str) -> String {
    match normalizar_telefone(t) {
        Some(d) if d.len() == 11 => format!("({}) {}-{}", &d[..2], &d[2..7], &d[7..]),
        Some(d) => format!("({}) {}-{}", &d[..2], &d[2..6], &d[6..]),
        None => t.to_string(),
    }
}

/// Variações do mesmo número como a Receita pode ter gravado (com e sem o 9).
pub fn variacoes(t: &str) -> Vec<String> {
    let Some(d) = normalizar_telefone(t) else {
        return vec![];
    };
    let mut v = vec![d.clone()];
    if d.len() == 11 && d.as_bytes()[2] == b'9' {
        v.push(format!("{}{}", &d[..2], &d[3..]));
    } else if d.len() == 10 && matches!(d.as_bytes()[2], b'6'..=b'9') {
        v.push(format!("{}9{}", &d[..2], &d[2..]));
    }
    v
}

/// E-mail em minúsculas e sem pontuação em volta; `None` se não tiver cara de e-mail.
pub fn normalizar_email(e: &str) -> Option<String> {
    let e = e
        .trim()
        .trim_matches(['<', '>', '.', ';', ','])
        .to_lowercase();
    let (local, dominio) = e.split_once('@')?;
    let ok = !local.is_empty()
        && dominio.contains('.')
        && !dominio.starts_with('.')
        && !dominio.ends_with('.')
        && !dominio.contains("..")
        && e.chars()
            .all(|c| c.is_ascii_alphanumeric() || "@._%+-".contains(c));
    ok.then_some(e)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn telefones() {
        assert_eq!(
            normalizar_telefone("+55 (31) 98888-7777").as_deref(),
            Some("31988887777")
        );
        assert_eq!(
            normalizar_telefone("031 3333-4444").as_deref(),
            Some("3133334444")
        );
        assert_eq!(
            chave_telefone("31988887777"),
            chave_telefone("(31) 8888-7777")
        );
        assert_ne!(chave_telefone("3133334444"), chave_telefone("3233334444"));
        assert!(e_celular("31 98888 7777"));
        assert!(!e_celular("3133334444"));
        assert!(problema_telefone("1033334444").is_some()); // DDD 10 não existe
        assert!(problema_telefone("3100000000").is_some());
        assert!(problema_telefone("31888887777").is_some()); // 9 dígitos sem 9
        assert!(problema_telefone("3133334444").is_none());
        assert_eq!(formatar_telefone("31988887777"), "(31) 98888-7777");
        assert_eq!(variacoes("31988887777"), vec!["31988887777", "3188887777"]);
        assert_eq!(variacoes("3188887777"), vec!["3188887777", "31988887777"]);
        assert_eq!(variacoes("3133334444"), vec!["3133334444"]);
    }
}
