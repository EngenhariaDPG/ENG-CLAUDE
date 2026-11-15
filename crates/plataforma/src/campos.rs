//! Validação dos campos comuns a vários cadastros. Cada função devolve o valor já limpo ou
//! [`Erro::Validacao`] com o nome do campo, para a tela destacar.

use crate::erro::{Erro, Resultado};

/// Texto obrigatório, já sem espaços nas pontas. `rotulo` é o nome que o engenheiro vê.
pub fn obrigatorio(campo: &str, rotulo: &str, valor: &str) -> Resultado<String> {
    let v = valor.trim();
    if v.is_empty() {
        return Err(Erro::validacao(campo, format!("{rotulo} é obrigatório")));
    }
    Ok(v.to_string())
}

/// Texto opcional: sem espaços nas pontas; vazio vira `None`.
pub fn opcional(valor: &Option<String>) -> Option<String> {
    valor
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// CNPJ só com letras maiúsculas e números.
///
/// O CNPJ alfanumérico (emitido desde julho de 2026) tem letras nas 12 primeiras posições; os
/// 2 dígitos verificadores continuam números.
pub fn normalizar_cnpj(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Tem cara de CNPJ (para buscas)? 14 caracteres alfanuméricos com os 2 últimos números.
pub fn parece_cnpj(s: &str) -> bool {
    let c = normalizar_cnpj(s);
    c.len() == 14 && c[12..].chars().all(|x| x.is_ascii_digit())
}

/// Valida o CNPJ (numérico ou alfanumérico) pelos dígitos verificadores e devolve ele normalizado.
///
/// Regra da Receita: cada caractere vale o código ASCII − 48 (0–9 → 0–9, A → 17 … Z → 42),
/// pesos de 2 a 9 da direita para a esquerda, módulo 11.
pub fn validar_cnpj(cnpj: &str) -> Resultado<String> {
    let d = normalizar_cnpj(cnpj);
    let erro = || Erro::validacao("cnpj", "CNPJ inválido");
    if d.len() != 14
        || !d[12..].chars().all(|c| c.is_ascii_digit())
        || d.chars().all(|c| c == d.chars().next().unwrap_or('0'))
    {
        return Err(erro());
    }
    let n: Vec<u32> = d.chars().map(|c| c as u32 - 48).collect();
    let dv = |len: usize| {
        let pesos: &[u32] = if len == 12 {
            &[5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]
        } else {
            &[6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]
        };
        let s: u32 = n[..len].iter().zip(pesos).map(|(a, b)| a * b).sum();
        let r = s % 11;
        if r < 2 {
            0
        } else {
            11 - r
        }
    };
    if dv(12) != n[12] || dv(13) != n[13] {
        return Err(erro());
    }
    Ok(d)
}

/// Valida o CPF pelos dígitos verificadores e devolve só os 11 números.
///
/// Regra da Receita: o 1º dígito verificador usa pesos de 10 a 2 nos 9 primeiros números e o 2º,
/// pesos de 11 a 2 nos 10 primeiros; em cada um, (soma × 10) módulo 11, com 10 virando 0. Números
/// todos iguais (111.111.111-11) passam na conta, mas não existem.
pub fn validar_cpf(cpf: &str) -> Resultado<String> {
    let d: Vec<u32> = cpf.chars().filter_map(|c| c.to_digit(10)).collect();
    let erro = || Erro::validacao("cpf", "CPF inválido");
    if d.len() != 11 || d.iter().all(|x| *x == d[0]) {
        return Err(erro());
    }
    let dv = |len: usize| {
        let s: u32 = d[..len]
            .iter()
            .enumerate()
            .map(|(i, x)| x * (len as u32 + 1 - i as u32))
            .sum();
        (s * 10 % 11) % 10
    };
    if dv(9) != d[9] || dv(10) != d[10] {
        return Err(erro());
    }
    Ok(d.iter()
        .map(|x| char::from_digit(*x, 10).unwrap_or('0'))
        .collect())
}

/// UF opcional, em maiúsculas, conferida contra as 27 do Brasil.
pub fn validar_uf(uf: &Option<String>) -> Resultado<Option<String>> {
    const UFS: [&str; 27] = [
        "AC", "AL", "AP", "AM", "BA", "CE", "DF", "ES", "GO", "MA", "MT", "MS", "MG", "PA", "PB",
        "PR", "PE", "PI", "RJ", "RN", "RS", "RO", "RR", "SC", "SP", "SE", "TO",
    ];
    match opcional(uf) {
        None => Ok(None),
        Some(u) => {
            let u = u.to_uppercase();
            if UFS.contains(&u.as_str()) {
                Ok(Some(u))
            } else {
                Err(Erro::validacao("uf", "UF inválida"))
            }
        }
    }
}

/// E-mail opcional com o mínimo de forma (`@`, ponto, sem espaço). A conferência de que o
/// endereço existe é do módulo de prospecção.
pub fn validar_email(email: &Option<String>) -> Resultado<Option<String>> {
    match opcional(email) {
        None => Ok(None),
        Some(e) if e.contains('@') && e.contains('.') && !e.contains(' ') => Ok(Some(e)),
        Some(_) => Err(Erro::validacao("email", "E-mail inválido")),
    }
}

/// Paginação das listagens: `(limite, deslocamento)`, limite entre 1 e 1000 (padrão 100).
pub fn limites(limite: Option<i64>, pagina: Option<i64>) -> (i64, i64) {
    let lim = limite.unwrap_or(100).clamp(1, 1000);
    let pag = pagina.unwrap_or(0).max(0);
    (lim, pag * lim)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cpf_valido_e_invalido() {
        // CPFs de exemplo gerados só para teste (dígitos verificadores conferidos à mão)
        assert_eq!(validar_cpf("529.982.247-25").unwrap(), "52998224725");
        assert_eq!(validar_cpf("11144477735").unwrap(), "11144477735");
        assert!(validar_cpf("529.982.247-24").is_err(), "dígito errado");
        assert!(validar_cpf("111.111.111-11").is_err(), "todos iguais");
        assert!(validar_cpf("1234567890").is_err(), "curto");
    }

    #[test]
    fn cnpj_valido_e_invalido() {
        assert_eq!(
            validar_cnpj("11.222.333/0001-81").unwrap(),
            "11222333000181"
        );
        assert!(validar_cnpj("11.222.333/0001-82").is_err());
        assert!(validar_cnpj("11111111111111").is_err());
        assert!(validar_cnpj("123").is_err());
        // exemplo oficial da Receita para o CNPJ alfanumérico
        assert_eq!(
            validar_cnpj("12.ABC.345/01DE-35").unwrap(),
            "12ABC34501DE35"
        );
        assert!(
            validar_cnpj("12.abc.345/01de-35").is_ok(),
            "minúsculas viram maiúsculas"
        );
        assert!(validar_cnpj("12.ABC.345/01DE-36").is_err());
        assert!(
            validar_cnpj("12.ABC.345/01DE-3A").is_err(),
            "DV é sempre número"
        );
        assert!(parece_cnpj("12.ABC.345/01DE-35"));
    }

    #[test]
    fn uf_email_e_paginas() {
        assert_eq!(validar_uf(&Some("mg".into())).unwrap(), Some("MG".into()));
        assert!(validar_uf(&Some("XX".into())).is_err());
        assert!(validar_email(&Some("a@b.com".into())).is_ok());
        assert!(validar_email(&Some("ab.com".into())).is_err());
        assert_eq!(validar_email(&Some("  ".into())).unwrap(), None);
        assert_eq!(limites(Some(5000), Some(2)), (1000, 2000));
        assert_eq!(obrigatorio("n", "Nome", "  x ").unwrap(), "x");
        assert!(obrigatorio("n", "Nome", "  ").is_err());
    }
}
