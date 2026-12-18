//! O que as bases da fase 10 têm em comum (F10-R01 a F10-R04):
//! - o endereço de cada base, trocável por variável de ambiente (`ENG_BASE_<FONTE>`) para os testes;
//! - o recurso mais novo de um portal de dados abertos CKAN (ANTT, Turismo), pela API `package_show`;
//! - as colunas achadas pelo nome sem acento, sem maiúsculas e sem pontuação (os portais mudam a ordem e às vezes
//!   o nome das colunas; quando falta uma coluna essencial, a mensagem diz quais colunas o arquivo tem);
//! - a leitura de planilha xlsx (o Cadastur) e de CSV com o separador e a codificação de cada órgão.

use eng_plataforma::erro::{Erro, Resultado};
use serde_json::Value;

/// O endereço da base: o padrão ou o da variável `ENG_BASE_<FONTE>` (os testes apontam para um servidor falso).
pub fn endereco(fonte: &str, padrao: &str) -> String {
    std::env::var(format!("ENG_BASE_{}", fonte.to_uppercase()))
        .unwrap_or_else(|_| padrao.to_string())
}

/// O nome de uma coluna para comparar: sem acento, minúsculo, só letras e números separados por um espaço.
pub fn chave(nome: &str) -> String {
    let n = eng_plataforma::texto::normalizar(nome.trim_start_matches('\u{feff}'));
    n.split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// As colunas de um arquivo, para achar cada uma pelo nome.
#[derive(Debug, Clone)]
pub struct Colunas {
    /// Os nomes como vieram (para a mensagem de erro).
    originais: Vec<String>,
    /// Os nomes comparáveis.
    chaves: Vec<String>,
}

impl Colunas {
    /// As colunas do cabeçalho.
    pub fn new<S: AsRef<str>>(cabecalho: &[S]) -> Self {
        let originais: Vec<String> = cabecalho
            .iter()
            .map(|c| c.as_ref().trim().to_string())
            .collect();
        let chaves = originais.iter().map(|c| chave(c)).collect();
        Colunas { originais, chaves }
    }

    /// A primeira coluna com um dos nomes (igual), ou que contém o nome (na ordem dos candidatos).
    pub fn achar(&self, candidatos: &[&str]) -> Option<usize> {
        let cs: Vec<String> = candidatos.iter().map(|c| chave(c)).collect();
        cs.iter()
            .find_map(|c| self.chaves.iter().position(|k| k == c))
            .or_else(|| {
                cs.iter()
                    .find_map(|c| self.chaves.iter().position(|k| k.contains(c.as_str())))
            })
    }

    /// A coluna com exatamente este nome (sem aceitar a que só contém o nome: QT_MAT_BAS e não QT_MAT_BAS_FEM).
    pub fn exata(&self, nome: &str) -> Option<usize> {
        let c = chave(nome);
        self.chaves.iter().position(|k| *k == c)
    }

    /// Como `achar`, mas erro claro quando falta: "RNTRC: o arquivo não tem a coluna do CNPJ (tem: …)".
    pub fn exigir(&self, base: &str, oque: &str, candidatos: &[&str]) -> Resultado<usize> {
        self.achar(candidatos).ok_or_else(|| {
            Erro::Regra(format!(
                "{base}: o arquivo não tem a coluna {oque} (tem: {})",
                self.originais.join(", ")
            ))
        })
    }
}

/// As UFs e o código do IBGE de cada uma (os 2 primeiros algarismos do código do município).
pub const UFS: [(&str, u32); 27] = [
    ("RO", 11),
    ("AC", 12),
    ("AM", 13),
    ("RR", 14),
    ("PA", 15),
    ("AP", 16),
    ("TO", 17),
    ("MA", 21),
    ("PI", 22),
    ("CE", 23),
    ("RN", 24),
    ("PB", 25),
    ("PE", 26),
    ("AL", 27),
    ("SE", 28),
    ("BA", 29),
    ("MG", 31),
    ("ES", 32),
    ("RJ", 33),
    ("SP", 35),
    ("PR", 41),
    ("SC", 42),
    ("RS", 43),
    ("MS", 50),
    ("MT", 51),
    ("GO", 52),
    ("DF", 53),
];

/// A UF do código do IBGE de um município (6 ou 7 algarismos) ou do código da própria UF (2 algarismos).
pub fn uf_do_codigo(codigo: u32) -> Option<&'static str> {
    let mut c = codigo;
    while c >= 100 {
        c /= 10;
    }
    UFS.iter().find(|(_, n)| *n == c).map(|(u, _)| *u)
}

/// A UF entra na importação? (lista vazia = o país todo).
pub fn uf_aceita(ufs: &[String], uf: Option<&str>) -> bool {
    ufs.is_empty() || uf.is_some_and(|u| ufs.iter().any(|x| x.eq_ignore_ascii_case(u)))
}

/// O valor de uma célula sem espaços sobrando; vazio vira `None`.
pub fn texto(s: &str, max: usize) -> Option<String> {
    let t: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    (!t.is_empty()).then(|| t.chars().take(max).collect())
}

/// O CNPJ de 14 algarismos (pessoa física e CPF mascarado ficam de fora).
pub fn cnpj(s: &str) -> Option<String> {
    let d = eng_plataforma::texto::so_digitos(s);
    (d.len() == 14).then_some(d)
}

/// A data nos formatos dos órgãos: "dd/mm/aaaa", "aaaa-mm-dd" (com ou sem hora) ou o número de série do Excel.
pub fn data(s: &str) -> Option<chrono::NaiveDate> {
    let t = s.trim();
    let dia = t.get(..10).unwrap_or(t);
    chrono::NaiveDate::parse_from_str(dia, "%d/%m/%Y")
        .or_else(|_| chrono::NaiveDate::parse_from_str(dia, "%Y-%m-%d"))
        .ok()
        .or_else(|| {
            // a planilha guarda a data como número de dias desde 30/12/1899
            let n: f64 = t
                .parse()
                .ok()
                .filter(|n: &f64| (1.0..80_000.0).contains(n))?;
            chrono::NaiveDate::from_ymd_opt(1899, 12, 30)?
                .checked_add_days(chrono::Days::new(n as u64))
        })
}

/// O texto de um campo: UTF-8 quando é UTF-8, senão latin-1 (cada órgão grava de um jeito).
pub fn decodificar(b: &[u8]) -> String {
    match std::str::from_utf8(b) {
        Ok(s) => s.trim().trim_start_matches('\u{feff}').to_string(),
        Err(_) => super::latin1(b),
    }
}

/// Lê um CSV linha a linha, com o separador achado no cabeçalho (`;`, `,` ou tabulação). `cada` recebe as colunas e
/// os campos de cada linha; devolve quantas linhas leu. O arquivo grande (o RNTRC tem 130 MB) não vai todo para a
/// memória.
pub fn ler_csv<R: std::io::Read>(
    leitor: R,
    base: &str,
    mut cada: impl FnMut(&Colunas, &[String]) -> Resultado<()>,
) -> Resultado<u64> {
    use std::io::{BufRead, Read};
    let mut b = std::io::BufReader::new(leitor);
    let mut primeira = Vec::new();
    b.read_until(b'\n', &mut primeira)?;
    let conta = |c: u8| primeira.iter().filter(|&&x| x == c).count();
    let sep = [b';', b',', b'\t']
        .into_iter()
        .max_by_key(|&c| conta(c))
        .unwrap_or(b';');
    let mut r = csv::ReaderBuilder::new()
        .delimiter(sep)
        .flexible(true)
        .from_reader(std::io::Cursor::new(primeira).chain(b));
    let cab: Vec<String> = r
        .byte_headers()
        .map_err(|e| Erro::Regra(format!("{base}: {e}")))?
        .iter()
        .map(decodificar)
        .collect();
    let colunas = Colunas::new(&cab);
    let mut reg = csv::ByteRecord::new();
    let mut n = 0u64;
    while r
        .read_byte_record(&mut reg)
        .map_err(|e| Erro::Regra(format!("{base}: {e}")))?
    {
        let campos: Vec<String> = reg.iter().map(decodificar).collect();
        cada(&colunas, &campos)?;
        n += 1;
    }
    Ok(n)
}

/// A linha do cabeçalho numa planilha que tem título em cima: a primeira (das 15 primeiras) com uma célula que tem
/// um dos nomes.
pub fn linha_do_cabecalho(linhas: &[Vec<String>], nomes: &[&str]) -> Option<usize> {
    let ks: Vec<String> = nomes.iter().map(|n| chave(n)).collect();
    linhas.iter().take(15).position(|l| {
        l.iter()
            .any(|c| ks.iter().any(|k| chave(c).contains(k.as_str())))
    })
}

/// O campo `i` da linha (vazio quando a coluna não existe).
pub fn campo(l: &[String], i: Option<usize>) -> &str {
    i.and_then(|i| l.get(i)).map(String::as_str).unwrap_or("")
}

/// O arquivo existe no servidor? Pergunta com um GET e larga a resposta sem ler o corpo (o download de verdade repete
/// a tentativa 5 vezes com espera; aqui o arquivo que ainda não saiu, como o do dia, responde 404 na hora).
pub async fn existe(url: &str) -> bool {
    matches!(perguntar(url).await, Ok(true))
}

/// [F28-R02] Como `existe`, mas diz por que não conectou: `Ok(false)` é a resposta de "não tem" (404, 403); o erro
/// é a rede (certificado, DNS, tempo) explicada em português.
pub async fn perguntar(url: &str) -> Result<bool, String> {
    let http = eng_sistema::rede::construtor()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Eng")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| eng_sistema::rede::explicar(&e))?;
    match http.get(url).send().await {
        Ok(r) => Ok(r.status().is_success()),
        Err(e) => Err(eng_sistema::rede::explicar(&e)),
    }
}

/// Um arquivo num portal CKAN.
#[derive(Debug, Clone, PartialEq)]
pub struct Recurso {
    /// O endereço para baixar.
    pub url: String,
    /// O nome que o portal dá (o mês ou o trimestre).
    pub nome: String,
    /// A última mudança (texto ISO do portal), para a referência da importação.
    pub data: String,
}

/// Os recursos da resposta do `package_show` de um dos formatos (CSV, XLSX…), na ordem do portal.
pub fn recursos(pacote: &Value, formatos: &[&str]) -> Vec<Recurso> {
    let Some(lista) = pacote
        .pointer("/result/resources")
        .and_then(Value::as_array)
    else {
        return vec![];
    };
    lista
        .iter()
        .filter(|r| {
            let f = r["format"].as_str().unwrap_or("").to_uppercase();
            let url = r["url"].as_str().unwrap_or("").to_lowercase();
            formatos
                .iter()
                .any(|x| f == *x || url.ends_with(&format!(".{}", x.to_lowercase())))
        })
        .filter_map(|r| {
            let data = r["last_modified"]
                .as_str()
                .or(r["created"].as_str())
                .unwrap_or("")
                .to_string();
            Some(Recurso {
                url: r["url"].as_str()?.to_string(),
                nome: r["name"].as_str().unwrap_or("").to_string(),
                data,
            })
        })
        .collect()
}

/// Escolhe na resposta do `package_show` o recurso mais novo de um dos formatos (CSV, XLSX…).
pub fn mais_novo(pacote: &Value, formatos: &[&str]) -> Option<Recurso> {
    recursos(pacote, formatos)
        .into_iter()
        .max_by(|a, b| a.data.cmp(&b.data))
}

/// A resposta do `package_show` do conjunto num portal CKAN (`portal` sem a barra do fim).
pub async fn pacote_ckan(base: &str, portal: &str, conjunto: &str) -> Resultado<Value> {
    let url = format!(
        "{}/api/3/action/package_show?id={conjunto}",
        portal.trim_end_matches('/')
    );
    let http = eng_sistema::rede::construtor()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Eng")
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| Erro::Regra(format!("{base}: {e}")))?;
    // F28-R02: a causa de verdade (certificado, DNS, tempo) em vez de "error sending request"
    let r = http.get(&url).send().await.map_err(|e| {
        Erro::Regra(format!("{base}: o portal não respondeu: {}", eng_sistema::rede::explicar(&e)))
    })?;
    if !r.status().is_success() {
        return Err(Erro::Regra(format!(
            "{base}: o portal respondeu {}",
            r.status()
        )));
    }
    r.json()
        .await
        .map_err(|e| Erro::Regra(format!("{base}: resposta estranha do portal ({e})")))
}

/// Pergunta ao portal CKAN qual é o recurso mais novo do conjunto (`portal` sem a barra do fim).
pub async fn recurso_ckan(
    base: &str,
    portal: &str,
    conjunto: &str,
    formatos: &[&str],
) -> Resultado<Recurso> {
    let v = pacote_ckan(base, portal, conjunto).await?;
    mais_novo(&v, formatos)
        .ok_or_else(|| Erro::Regra(format!("{base}: o portal não tem arquivo para baixar")))
}

/// As linhas da primeira aba de uma planilha xlsx, como texto (a primeira linha é o cabeçalho).
pub fn planilha(caminho: &std::path::Path, base: &str) -> Resultado<Vec<Vec<String>>> {
    use calamine::{Reader, Xlsx};
    let mut x: Xlsx<_> =
        calamine::open_workbook(caminho).map_err(|e| Erro::Regra(format!("{base}: {e}")))?;
    let aba = x
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| Erro::Regra(format!("{base}: a planilha está vazia")))?;
    let r = x
        .worksheet_range(&aba)
        .map_err(|e| Erro::Regra(format!("{base}: {e}")))?;
    Ok(r.rows().map(|l| l.iter().map(celula).collect()).collect())
}

/// O texto de uma célula da planilha (número inteiro sem ".0", para o CNPJ e o código não estragarem).
pub fn celula(c: &calamine::Data) -> String {
    use calamine::Data;
    match c {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Float(f) if f.fract() == 0.0 && f.abs() < 1e15 => format!("{}", *f as i64),
        Data::Float(f) => f.to_string(),
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(d) => {
            let (a, m, dia, ..) = d.to_ymd_hms_milli();
            format!("{a:04}-{m:02}-{dia:02}")
        }
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(_) => String::new(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn colunas_pelo_nome_e_o_recurso_mais_novo() {
        let c = Colunas::new(&[
            "\u{feff}CPF OU CNPJ DO SANCIONADO",
            "DATA INÍCIO SANÇÃO",
            "Município",
        ]);
        assert_eq!(c.achar(&["cpf ou cnpj do sancionado"]), Some(0));
        assert_eq!(c.achar(&["data inicio sancao"]), Some(1));
        assert_eq!(c.achar(&["municipio"]), Some(2));
        assert_eq!(c.achar(&["cnpj"]), Some(0), "contém");
        let e = c.exigir("Teste", "da UF", &["uf"]).unwrap_err().to_string();
        assert!(e.contains("Município"), "{e}");
        assert_eq!(
            cnpj("11.222.333/0001-81").as_deref(),
            Some("11222333000181")
        );
        assert_eq!(cnpj("***.222.333-**"), None);
        let d = chrono::NaiveDate::from_ymd_opt(2026, 3, 5);
        assert_eq!(
            (
                data("05/03/2026"),
                data("2026-03-05 00:00:00"),
                data("46086")
            ),
            (d, d, d)
        );
        let p = json!({"result": {"resources": [
            {"url": "http://x/jan.csv", "name": "Jan26", "format": "CSV", "last_modified": "2026-02-10T00:00:00"},
            {"url": "http://x/fev.csv", "name": "Fev26", "format": "CSV", "last_modified": "2026-03-10T00:00:00"},
            {"url": "http://x/dic.pdf", "name": "Dicionário", "format": "PDF", "last_modified": "2026-04-10T00:00:00"}
        ]}});
        assert_eq!(mais_novo(&p, &["CSV"]).unwrap().nome, "Fev26");
    }
}
