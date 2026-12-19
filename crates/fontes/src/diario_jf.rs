//! O Diário Oficial do Município de Juiz de Fora (F24-R07), que o Querido Diário não lê: a busca dos "Atos do
//! Governo" no site da prefeitura (`https://www.pjf.mg.gov.br/e_atos/e_atos.php`), um pedido por termo.
//!
//! Como a busca funciona (conferido em 13/12):
//! - é um formulário POST com `filtro1` (o tipo do ato; vazio = todos), `filtro2` (o texto, 3 a 50 letras),
//!   `dataArea0` e `dataArea1` (o período, "dd/mm/aaaa") e `sb_psq2`;
//! - a página é ISO-8859-1: o texto vai e volta nessa codificação (com acento em UTF-8, não acha nada);
//! - o CNPJ com a máscara acha os atos certos; só os algarismos acham atos demais (a busca é por pedaço);
//! - cada ato vem num bloco `ato_cab` com a data, o tipo, o começo do texto e o link `e_atos_vis.php?id=`.

use super::curto;
use chrono::NaiveDate;
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

const BUSCA: &str = "https://www.pjf.mg.gov.br/e_atos/e_atos.php";
const ATO: &str = "https://www.pjf.mg.gov.br/e_atos/e_atos_vis.php?id=";
/// O maior texto que a busca aceita.
const MAX_TERMO: usize = 50;

/// Um ato no diário de Juiz de Fora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct AtoJf {
    /// O dia da publicação.
    #[ts(optional = nullable)]
    pub data: Option<NaiveDate>,
    /// O tipo ("Extrato de Contrato", "Pregão Eletrônico/ Pregão Presencial"...).
    pub tipo: String,
    /// O começo do texto do ato.
    pub trecho: String,
    /// O ato completo no site da prefeitura.
    pub url: String,
}

/// Troca as entidades HTML mais comuns em português pelo caractere (a página usa `&atilde;`, `&ccedil;`, `&ordm;`...).
pub fn sem_entidades(s: &str) -> String {
    const TABELA: [(&str, &str); 30] = [
        ("&nbsp;", " "),
        ("&amp;", "&"),
        ("&quot;", "\""),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&ordm;", "º"),
        ("&ordf;", "ª"),
        ("&sect;", "§"),
        ("&aacute;", "á"),
        ("&eacute;", "é"),
        ("&iacute;", "í"),
        ("&oacute;", "ó"),
        ("&uacute;", "ú"),
        ("&Aacute;", "Á"),
        ("&Eacute;", "É"),
        ("&Iacute;", "Í"),
        ("&Oacute;", "Ó"),
        ("&Uacute;", "Ú"),
        ("&atilde;", "ã"),
        ("&otilde;", "õ"),
        ("&Atilde;", "Ã"),
        ("&Otilde;", "Õ"),
        ("&acirc;", "â"),
        ("&ecirc;", "ê"),
        ("&ocirc;", "ô"),
        ("&Acirc;", "Â"),
        ("&Ecirc;", "Ê"),
        ("&ccedil;", "ç"),
        ("&Ccedil;", "Ç"),
        ("&agrave;", "à"),
    ];
    let mut t = s.to_string();
    for (e, c) in TABELA {
        t = t.replace(e, c);
    }
    t
}

/// O texto sem as etiquetas HTML.
fn sem_etiquetas(s: &str) -> String {
    let mut t = String::with_capacity(s.len());
    let mut dentro = false;
    for c in s.chars() {
        match c {
            '<' => dentro = true,
            '>' => {
                dentro = false;
                t.push(' ');
            }
            _ if !dentro => t.push(c),
            _ => {}
        }
    }
    t
}

/// O pedaço entre `de` e `ate` (o primeiro depois de `de`).
fn entre<'a>(s: &'a str, de: &str, ate: &str) -> Option<&'a str> {
    let i = s.find(de)? + de.len();
    let j = s[i..].find(ate)? + i;
    Some(&s[i..j])
}

/// Lê a página de resultados (já em texto, decodificada da ISO-8859-1).
pub fn ler(html: &str) -> Vec<AtoJf> {
    html.split("<div class='ato_cab'>")
        .skip(1)
        .filter_map(|b| {
            let id = entre(b, "e_atos_vis.php?id=", "'")?;
            let data = entre(b, "Publicado em: <strong>", "</strong>")
                .and_then(|d| NaiveDate::parse_from_str(d.trim(), "%d/%m/%Y").ok());
            let tipo = sem_entidades(
                entre(b, "<div class='tp_ato'>", "</div>")
                    .unwrap_or("")
                    .trim(),
            );
            let texto = entre(b, "<div class='atotextindex'>", "[<a").unwrap_or("");
            let trecho = curto(
                sem_entidades(&sem_etiquetas(texto)).trim_end_matches("..."),
                280,
            );
            Some(AtoJf {
                data,
                tipo,
                trecho,
                url: format!("{ATO}{id}"),
            })
        })
        .collect()
}

/// O texto do formulário na codificação da página (ISO-8859-1, em %XX).
fn em_latin1(s: &str) -> String {
    let (bytes, _, _) = encoding_rs::WINDOWS_1252.encode(s);
    bytes
        .iter()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' => {
                (*b as char).to_string()
            }
            b' ' => "+".into(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// O corpo do POST da busca: o termo (cortado em 50 letras) e o período.
pub fn formulario(termo: &str, desde: NaiveDate, ate: NaiveDate) -> String {
    let termo: String = termo
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_TERMO)
        .collect();
    format!(
        "filtro1=&filtro2={}&dataArea0={}&dataArea1={}&sb_psq2=Pesquisar",
        em_latin1(termo.trim()),
        em_latin1(&desde.format("%d/%m/%Y").to_string()),
        em_latin1(&ate.format("%d/%m/%Y").to_string())
    )
}

/// Os atos do período que citam o termo (o termo precisa de 3 letras ou mais).
pub async fn buscar(
    http: &reqwest::Client,
    termo: &str,
    desde: NaiveDate,
    ate: NaiveDate,
) -> Resultado<Vec<AtoJf>> {
    if termo.trim().chars().count() < 3 {
        return Ok(vec![]);
    }
    let r = http
        .post(BUSCA)
        .header("content-type", "application/x-www-form-urlencoded")
        .body(formulario(termo, desde, ate))
        .send()
        .await
        .map_err(|e| {
            Erro::Regra(format!(
                "Diário de Juiz de Fora: sem acesso: {}", crate::explicar_erro(&e)
            ))
        })?;
    if !r.status().is_success() {
        return Err(Erro::Regra(format!(
            "Diário de Juiz de Fora respondeu {}",
            r.status()
        )));
    }
    let bytes = r
        .bytes()
        .await
        .map_err(|e| Erro::Regra(format!("Diário de Juiz de Fora: {e}")))?;
    let (html, _, _) = encoding_rs::WINDOWS_1252.decode(&bytes);
    Ok(ler(&html))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um bloco no formato da página de resultados (13/12), com dados de exemplo.
    const PAGINA: &str = "<div id=\"conteudo\"><div class='ato_cab'><div class='dataatoindex' align='center'>Publicado em: \
<strong>09/12/2026</strong></div><div class='tp_ato'>Extrato de Contrato</div><div class='dmarc_amar_atos'></div></div>\
<div class='atotextindex'><p>\n\t\tEXTRATO DO CONTRATO N&ordm; 01.2026.139. Contratada: EXEMPLO ENGENHARIA LTDA, \
CNPJ 11.000.111/0001-01. Objeto: manuten&ccedil;&atilde;o... [<a href='e_atos_vis.php?id=148825' target='_blank' \
class='ato_leia_mais'>Leia Mais</a>]</p></div><br><br><div class='ato_cab'><div class='tp_ato'>Aviso</div>sem link</div>";

    #[test]
    fn f24_r07_le_os_atos() {
        let l = ler(PAGINA);
        assert_eq!(l.len(), 1, "o bloco sem link fica fora");
        assert_eq!(l[0].data, NaiveDate::from_ymd_opt(2026, 12, 9));
        assert_eq!(l[0].tipo, "Extrato de Contrato");
        assert_eq!(
            l[0].url,
            "https://www.pjf.mg.gov.br/e_atos/e_atos_vis.php?id=148825"
        );
        assert!(
            l[0].trecho
                .starts_with("EXTRATO DO CONTRATO Nº 01.2026.139")
                && l[0].trecho.contains("manutenção"),
            "{}",
            l[0].trecho
        );
    }

    #[test]
    fn f24_r07_o_formulario_em_latin1() {
        let d = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let f = formulario("Manutenção  Exemplo", d, d);
        // "ç" e "ã" em ISO-8859-1 (E7, E3), espaço como "+", a data com a barra em %2F
        assert_eq!(f, "filtro1=&filtro2=Manuten%E7%E3o+Exemplo&dataArea0=01%2F01%2F2026&dataArea1=01%2F01%2F2026&sb_psq2=Pesquisar");
        let longo = "A".repeat(80);
        assert!(
            formulario(&longo, d, d).contains(&format!("filtro2={}&", "A".repeat(50))),
            "corta em 50 letras"
        );
    }

    /// Pela internet (rode com `--ignored`): o CNPJ da própria prefeitura aparece nos atos do ano.
    #[tokio::test]
    #[ignore]
    async fn f24_r07_diario_jf_de_verdade() {
        let http = crate::cliente("Eng teste").unwrap();
        let hoje = chrono::Local::now().date_naive();
        let l = buscar(
            &http,
            "18.338.178/0001-02",
            hoje - chrono::Duration::days(365),
            hoje,
        )
        .await
        .unwrap();
        assert!(!l.is_empty());
        println!("{} atos; {} {:?}", l.len(), l[0].tipo, l[0].data);
    }
}
