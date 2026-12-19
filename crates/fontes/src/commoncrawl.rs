//! O site da empresa pelo arquivo do Common Crawl (F24-R05), quando o site não responde (fora do ar, bloqueia robôs
//! ou demora): o Common Crawl guarda cópias públicas de bilhões de páginas, a cada um ou dois meses.
//!
//! Três passos, todos públicos e sem chave:
//! 1. a lista dos índices (`https://index.commoncrawl.org/collinfo.json`): o primeiro é o mais novo;
//! 2. o índice do domínio (`{cdx-api}?url=dominio/*&output=json`): uma linha JSON por página guardada, com o arquivo
//!    (`filename`), o começo (`offset`) e o tamanho (`length`) do registro;
//! 3. o registro (`https://data.commoncrawl.org/{filename}`, pedido com `Range`): um WARC compactado em gzip, com o
//!    cabeçalho do WARC, o cabeçalho HTTP e o HTML.
//!
//! Devolve o HTML; quem chama tira o texto (o mesmo leitor das páginas do site).

use eng_plataforma::erro::{Erro, Resultado};
use serde_json::Value;
use std::io::Read;

const COLECOES: &str = "https://index.commoncrawl.org/collinfo.json";
const DADOS: &str = "https://data.commoncrawl.org/";
/// O maior registro que vale a pena baixar (uma página com 2 MB compactados já é rara).
const MAX_REGISTRO: u64 = 2_000_000;

/// Uma página guardada no índice.
#[derive(Debug, Clone, PartialEq)]
pub struct Registro {
    /// O endereço da página.
    pub url: String,
    /// Quando foi guardada ("20251103120000").
    pub quando: String,
    /// O arquivo WARC.
    pub arquivo: String,
    /// Onde começa no arquivo.
    pub inicio: u64,
    /// O tamanho compactado.
    pub tamanho: u64,
}

/// Uma página arquivada, já baixada.
#[derive(Debug, Clone, PartialEq)]
pub struct PaginaArquivada {
    /// O endereço da página.
    pub url: String,
    /// O dia em que o Common Crawl guardou ("AAAA-MM-DD").
    pub data: String,
    /// O HTML.
    pub html: String,
}

/// O endereço do índice mais novo (`cdx-api` da primeira coleção).
pub fn ler_colecoes(v: &Value) -> Option<String> {
    v.get(0)?.get("cdx-api")?.as_str().map(String::from)
}

/// Lê as linhas do índice (uma por página), só as HTML com resposta 200; a página inicial primeiro.
pub fn ler_indice(texto: &str) -> Vec<Registro> {
    let mut l: Vec<Registro> = texto
        .lines()
        .filter_map(|linha| serde_json::from_str::<Value>(linha).ok())
        .filter(|v| {
            v["status"].as_str() == Some("200")
                && v["mime"].as_str().is_some_and(|m| m.contains("html"))
        })
        .filter_map(|v| {
            Some(Registro {
                url: v["url"].as_str()?.to_string(),
                quando: v["timestamp"].as_str().unwrap_or("").to_string(),
                arquivo: v["filename"].as_str()?.to_string(),
                inicio: v["offset"].as_str()?.parse().ok()?,
                tamanho: v["length"]
                    .as_str()?
                    .parse()
                    .ok()
                    .filter(|t| *t <= MAX_REGISTRO)?,
            })
        })
        .collect();
    // a página inicial (o caminho mais curto) primeiro; depois a cópia mais nova
    l.sort_by(|a, b| a.url.len().cmp(&b.url.len()).then(b.quando.cmp(&a.quando)));
    l.dedup_by(|a, b| a.url == b.url);
    l
}

/// Tira o HTML de um registro WARC já descompactado: depois do cabeçalho do WARC e do cabeçalho HTTP.
pub fn html_do_warc(warc: &[u8]) -> Option<String> {
    let texto = String::from_utf8_lossy(warc);
    let depois_warc = texto.find("\r\n\r\n").map(|i| i + 4)?;
    let resto = &texto[depois_warc..];
    let depois_http = resto.find("\r\n\r\n").map(|i| i + 4)?;
    Some(resto[depois_http..].to_string())
}

/// Descompacta um membro gzip.
pub fn descompactar(gz: &[u8]) -> Resultado<Vec<u8>> {
    let mut saida = Vec::new();
    flate2::read::GzDecoder::new(gz)
        .read_to_end(&mut saida)
        .map_err(|e| Erro::Regra(format!("Common Crawl: registro corrompido: {e}")))?;
    Ok(saida)
}

/// "20251103120000" → "2025-11-03".
fn dia(quando: &str) -> String {
    match (quando.get(0..4), quando.get(4..6), quando.get(6..8)) {
        (Some(a), Some(m), Some(d)) => format!("{a}-{m}-{d}"),
        _ => String::new(),
    }
}

/// Um GET que devolve texto, com o erro em português.
async fn texto(http: &reqwest::Client, url: &str) -> Resultado<String> {
    let r = http
        .get(url)
        .send()
        .await
        .map_err(|e| Erro::Regra(format!("Common Crawl: sem acesso: {}", crate::explicar_erro(&e))))?;
    if !r.status().is_success() {
        return Err(Erro::Regra(format!(
            "Common Crawl respondeu {}",
            r.status()
        )));
    }
    r.text()
        .await
        .map_err(|e| Erro::Regra(format!("Common Crawl: {e}")))
}

/// Até `max` páginas do domínio no índice mais novo, já baixadas (a inicial primeiro).
pub async fn paginas(
    http: &reqwest::Client,
    dominio: &str,
    max: usize,
) -> Resultado<Vec<PaginaArquivada>> {
    let colecoes: Value = serde_json::from_str(&texto(http, COLECOES).await?).map_err(|e| {
        Erro::Regra(format!(
            "Common Crawl: lista dos índices fora do esperado: {e}"
        ))
    })?;
    let Some(api) = ler_colecoes(&colecoes) else {
        return Ok(vec![]);
    };
    let dominio = dominio.trim().trim_start_matches("www.");
    let indice = match texto(http, &format!("{api}?url={dominio}/*&output=json&limit=40")).await {
        Ok(t) => t,
        // o índice responde 404 quando o domínio não tem nenhuma página guardada
        Err(e) if e.to_string().contains("404") => return Ok(vec![]),
        Err(e) => return Err(e),
    };
    let mut l = Vec::new();
    for r in ler_indice(&indice).into_iter().take(max) {
        let fim = r.inicio + r.tamanho - 1;
        let resp = http
            .get(format!("{DADOS}{}", r.arquivo))
            .header("Range", format!("bytes={}-{fim}", r.inicio))
            .send()
            .await
            .map_err(|e| Erro::Regra(format!("Common Crawl: sem acesso: {}", crate::explicar_erro(&e))))?;
        let gz = resp
            .bytes()
            .await
            .map_err(|e| Erro::Regra(format!("Common Crawl: {e}")))?;
        if let Some(html) = html_do_warc(&descompactar(&gz)?) {
            l.push(PaginaArquivada {
                url: r.url,
                data: dia(&r.quando),
                html,
            });
        }
    }
    Ok(l)
}

#[cfg(test)]
mod testes {
    use super::*;
    use flate2::write::GzEncoder;
    use std::io::Write;

    #[test]
    fn f24_r05_indice_e_colecoes() {
        let v = serde_json::json!([{"id": "CC-MAIN-2025-47", "cdx-api": "https://index.commoncrawl.org/CC-MAIN-2025-47-index"}]);
        assert_eq!(
            ler_colecoes(&v).as_deref(),
            Some("https://index.commoncrawl.org/CC-MAIN-2025-47-index")
        );
        // o formato das linhas do índice (CDX em JSON), com dados de exemplo
        let indice = r#"{"urlkey": "br,com,exemplo)/contato", "timestamp": "20251101000000", "url": "https://exemplo.com.br/contato", "mime": "text/html", "status": "200", "length": "900", "offset": "10", "filename": "crawl-data/a.warc.gz"}
{"urlkey": "br,com,exemplo)/", "timestamp": "20251102000000", "url": "https://exemplo.com.br/", "mime": "text/html", "status": "200", "length": "1200", "offset": "20", "filename": "crawl-data/b.warc.gz"}
{"urlkey": "br,com,exemplo)/logo.png", "timestamp": "20251102000000", "url": "https://exemplo.com.br/logo.png", "mime": "image/png", "status": "200", "length": "5", "offset": "1", "filename": "x"}
{"urlkey": "br,com,exemplo)/velho", "timestamp": "20251102000000", "url": "https://exemplo.com.br/velho", "mime": "text/html", "status": "301", "length": "5", "offset": "1", "filename": "x"}
linha quebrada"#;
        let l = ler_indice(indice);
        assert_eq!(
            l.iter().map(|r| r.url.as_str()).collect::<Vec<_>>(),
            ["https://exemplo.com.br/", "https://exemplo.com.br/contato"]
        );
        assert_eq!((l[0].inicio, l[0].tamanho), (20, 1200));
        assert_eq!(dia(&l[0].quando), "2025-11-02");
    }

    #[test]
    fn f24_r05_html_do_registro_compactado() {
        let warc = "WARC/1.0\r\nWARC-Type: response\r\nContent-Length: 100\r\n\r\nHTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n<html><title>Exemplo</title><p>Caldeiras</p></html>";
        let mut gz = GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(warc.as_bytes()).unwrap();
        let html = html_do_warc(&descompactar(&gz.finish().unwrap()).unwrap()).unwrap();
        assert_eq!(html, "<html><title>Exemplo</title><p>Caldeiras</p></html>");
        assert!(descompactar(b"isto nao e gzip").is_err());
    }
}
