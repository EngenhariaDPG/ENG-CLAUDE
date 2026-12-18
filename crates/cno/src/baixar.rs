//! O download do `cno.zip` (fase 9, cerca de 300 MB) da pasta pública da Receita.
//!
//! O servidor fica atrás de um WAF (F5): recusa o `PROPFIND` e o User-Agent "cru", e alterna 200/404 sem motivo.
//! Por isso: só `HEAD` e `GET`, com cabeçalhos de navegador, várias tentativas com espera e o download retomado
//! de onde parou (`Range`), num arquivo `.parte` que só vira `cno.zip` quando chega inteiro e abre como zip.
//!
//! Uma cópia só por computador (ver [`crate::pasta_compartilhada`]): ao lado do zip fica `cno.json` com o
//! `Last-Modified` e o tamanho. Se a Receita não mudou o arquivo, o Eng usa a cópia sem baixar de novo.

use eng_plataforma::erro::{Erro, Resultado};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::io::AsyncWriteExt;

/// O zip baixado (ou a cópia que já estava no computador).
#[derive(Debug, Clone, PartialEq)]
pub struct Baixado {
    /// O caminho do `cno.zip`.
    pub caminho: PathBuf,
    /// O `Last-Modified` da Receita (a data da versão do cadastro).
    pub versao: Option<String>,
    /// O tamanho em bytes.
    pub tamanho: u64,
    /// `true` = a cópia do computador já era a mais nova (não baixou).
    pub reaproveitado: bool,
}

/// O que fica ao lado do zip.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct Registro {
    versao: Option<String>,
    tamanho: u64,
}

/// Quantas vezes tentar (o servidor da Receita cai e responde 404 de vez em quando).
const TENTATIVAS: u64 = 6;

/// O cliente HTTP com cabeçalhos de navegador (o WAF da Receita recusa o User-Agent de programa).
fn cliente() -> Resultado<reqwest::Client> {
    let mut h = reqwest::header::HeaderMap::new();
    h.insert(reqwest::header::ACCEPT, "*/*".parse().expect("cabeçalho"));
    h.insert(
        reqwest::header::ACCEPT_LANGUAGE,
        "pt-BR,pt;q=0.9,en;q=0.8".parse().expect("cabeçalho"),
    );
    reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36")
        .default_headers(h)
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| Erro::Regra(format!("HTTP: {e}")))
}

/// A espera antes da tentativa `n` (a primeira não espera). `ENG_CNO_ESPERA_MS` encurta nos testes.
fn espera(n: u64) -> Duration {
    let base = std::env::var("ENG_CNO_ESPERA_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4000u64);
    Duration::from_millis(base * n)
}

/// O `HEAD`: a versão (`Last-Modified`) e o tamanho, com tentativas.
async fn cabecalho(http: &reqwest::Client, url: &str) -> Resultado<(Option<String>, u64)> {
    let mut ultimo = String::new();
    for n in 0..TENTATIVAS {
        tokio::time::sleep(espera(n)).await;
        match http.head(url).send().await {
            Ok(r) if r.status().is_success() => {
                let versao = r
                    .headers()
                    .get(reqwest::header::LAST_MODIFIED)
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_string);
                let tamanho = r.content_length().unwrap_or(0);
                return Ok((versao, tamanho));
            }
            Ok(r) => ultimo = format!("a Receita respondeu {}", r.status()),
            Err(e) => ultimo = format!("sem conexão com a Receita ({e})"),
        }
    }
    Err(Erro::Regra(format!(
        "Não deu para baixar o Cadastro Nacional de Obras: {ultimo}. O servidor da Receita fica instável; tente de novo mais tarde"
    )))
}

/// [F26-R06] Pergunta à Receita a versão e o tamanho do `cno.zip`, sem baixar (o relatório de funcionamento).
pub async fn sondar(url: &str) -> Resultado<(Option<String>, u64)> {
    cabecalho(&cliente()?, url).await
}

/// Lê o registro ao lado do zip.
fn registro(pasta: &Path) -> Option<Registro> {
    serde_json::from_slice(&std::fs::read(pasta.join("cno.json")).ok()?).ok()
}

/// Baixa o `cno.zip` para `pasta` (ou usa a cópia, se a versão é a mesma). `progresso(feito, total)` é
/// chamado durante o download; `parar()` interrompe (o `.parte` fica para continuar depois).
pub async fn baixar(
    url: &str,
    pasta: &Path,
    progresso: &(dyn Fn(u64, u64) + Send + Sync),
    parar: &(dyn Fn() -> bool + Send + Sync),
) -> Resultado<Baixado> {
    std::fs::create_dir_all(pasta)?;
    let http = cliente()?;
    let (versao, tamanho) = cabecalho(&http, url).await?;
    let destino = pasta.join("cno.zip");
    let atual = registro(pasta);
    let mesmo = atual.as_ref().is_some_and(|r| {
        r.versao == versao && versao.is_some() && (tamanho == 0 || r.tamanho == tamanho)
    });
    if mesmo && destino.metadata().map(|m| m.len()).ok() == atual.as_ref().map(|r| r.tamanho) {
        return Ok(Baixado {
            caminho: destino,
            versao,
            tamanho: atual.map(|r| r.tamanho).unwrap_or(0),
            reaproveitado: true,
        });
    }
    let parte = pasta.join("cno.zip.parte");
    // o `.parte` de outra versão não serve
    if registro_da_parte(pasta) != versao {
        let _ = std::fs::remove_file(&parte);
    }
    std::fs::write(
        pasta.join("cno.parte.json"),
        serde_json::to_vec(&versao).unwrap_or_default(),
    )?;
    receber(&http, url, &parte, tamanho, progresso, parar).await?;
    let total = std::fs::metadata(&parte)?.len();
    if zip::ZipArchive::new(std::fs::File::open(&parte)?).is_err() {
        let _ = std::fs::remove_file(&parte);
        return Err(Erro::Regra(
            "O arquivo do CNO chegou estragado: tente de novo".into(),
        ));
    }
    std::fs::rename(&parte, &destino)?;
    let _ = std::fs::remove_file(pasta.join("cno.parte.json"));
    std::fs::write(
        pasta.join("cno.json"),
        serde_json::to_vec(&Registro {
            versao: versao.clone(),
            tamanho: total,
        })
        .unwrap_or_default(),
    )?;
    Ok(Baixado {
        caminho: destino,
        versao,
        tamanho: total,
        reaproveitado: false,
    })
}

/// A versão do `.parte` que está na pasta.
fn registro_da_parte(pasta: &Path) -> Option<String> {
    serde_json::from_slice::<Option<String>>(&std::fs::read(pasta.join("cno.parte.json")).ok()?)
        .ok()
        .flatten()
}

/// O `GET`, continuando do tamanho do `.parte` (`Range`), com tentativas, até chegar o tamanho do `HEAD`.
async fn receber(
    http: &reqwest::Client,
    url: &str,
    parte: &Path,
    tamanho: u64,
    progresso: &(dyn Fn(u64, u64) + Send + Sync),
    parar: &(dyn Fn() -> bool + Send + Sync),
) -> Resultado<()> {
    let mut ultimo = String::new();
    for n in 0..TENTATIVAS {
        tokio::time::sleep(espera(n)).await;
        let ja = std::fs::metadata(parte).map(|m| m.len()).unwrap_or(0);
        if tamanho > 0 && ja >= tamanho {
            return Ok(());
        }
        let mut pedido = http.get(url);
        if ja > 0 {
            pedido = pedido.header(reqwest::header::RANGE, format!("bytes={ja}-"));
        }
        let r = match pedido.send().await {
            Ok(r) if r.status().is_success() => r,
            Ok(r) => {
                ultimo = format!("a Receita respondeu {}", r.status());
                continue;
            }
            Err(e) => {
                ultimo = format!("sem conexão com a Receita ({e})");
                continue;
            }
        };
        // sem o 206, o servidor mandou o arquivo do começo: começa o `.parte` de novo
        let continuar = ja > 0 && r.status() == reqwest::StatusCode::PARTIAL_CONTENT;
        let mut f = tokio::fs::OpenOptions::new()
            .create(true)
            .append(continuar)
            .write(true)
            .truncate(!continuar)
            .open(parte)
            .await?;
        let mut feito = if continuar { ja } else { 0 };
        let mut corpo = r.bytes_stream();
        let mut caiu = false;
        while let Some(pedaco) = corpo.next().await {
            if parar() {
                f.flush().await?;
                return Err(Erro::Regra("Parado".into()));
            }
            match pedaco {
                Ok(b) => {
                    f.write_all(&b).await?;
                    feito += b.len() as u64;
                    progresso(feito, tamanho);
                }
                Err(e) => {
                    ultimo = format!("a conexão caiu no meio ({e})");
                    caiu = true;
                    break;
                }
            }
        }
        f.flush().await?;
        if !caiu && (tamanho == 0 || feito >= tamanho) {
            return Ok(());
        }
    }
    Err(Erro::Regra(format!(
        "O Cadastro Nacional de Obras não terminou de baixar: {ultimo}. Tente de novo: o Eng continua de onde parou"
    )))
}
