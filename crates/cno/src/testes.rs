//! Testes do CNO (fase 9) com o zip de exemplo e um servidor falso que cai no meio. Dados fictícios.

use super::*;
use crate::exemplo::{gravar, obras_padrao};
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Uma pasta de teste vazia.
fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("eng-cno-teste-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// [F9-R01] o número do CNO: 12 algarismos, os zeros da esquerda voltam, a máscara da Receita.
#[test]
fn f9_r01_numero_do_cno() {
    assert_eq!(numero("90.000.00000/01").as_deref(), Some("900000000001"));
    assert_eq!(numero("1234").as_deref(), Some("000000001234"));
    assert_eq!(numero("1234567890123"), None, "13 algarismos");
    assert_eq!(numero("000"), None);
    assert_eq!(formatar("900000000001"), "90.000.00000/01");
}

/// [F9-R02] [F9-R03] a leitura do zip: latin-1, aspas, filtro barato, a obra inteira e os CNAEs.
#[test]
fn f9_r03_leitura_do_zip() {
    let p = pasta("leitura");
    let zip = p.join("cno.zip");
    gravar(&zip, &obras_padrao()).unwrap();
    let mut achadas = Vec::new();
    let total = ler_obras(
        &zip,
        |l| {
            l.uf().as_deref() == Some("MG")
                && l.municipio_normalizado().as_deref() == Some("juiz de fora")
        },
        |o| {
            achadas.push(o);
            Ok(())
        },
        &|| false,
    )
    .unwrap();
    assert_eq!(total, 5);
    assert_eq!(achadas.len(), 4, "só Juiz de Fora");
    let a = &achadas[0];
    assert_eq!(a.situacao, Situacao::Ativa);
    assert_eq!(a.cnpj_responsavel.as_deref(), Some("11222333000181"));
    assert_eq!(
        a.endereco.as_deref(),
        Some("RUA Exemplo, trecho 2, 100, Lote 1, Centro"),
        "a vírgula entre aspas"
    );
    assert_eq!(a.area, Some(1500.5));
    assert_eq!(a.data_inicio, chrono::NaiveDate::from_ymd_opt(2026, 10, 1));
    assert_eq!(
        achadas[1].nome.as_deref(),
        Some("EDIFICIO EXEMPLO, BLOCO 2")
    );
    assert_eq!(achadas[1].situacao, Situacao::Paralisada);
    assert!(
        achadas[2].cnpj_responsavel.is_none(),
        "pessoa física: sem CPF"
    );
    assert_eq!(
        qualificacao(achadas[2].qualificacao.as_deref().unwrap()),
        "Proprietário do imóvel"
    );
    let cnos: HashSet<String> = achadas.iter().map(|o| o.cno.clone()).collect();
    let cnaes = ler_cnaes(&zip, &cnos).unwrap();
    assert_eq!(cnaes["900000000001"], ["4120400"]);
    assert!(!cnaes.contains_key("900000000004"), "só as obras pedidas");
}

/// [F9-R02] a coluna essencial que falta recusa com mensagem clara; o texto da situação também vale.
#[test]
fn f9_r02_leiaute_mudado() {
    let p = pasta("leiaute");
    let zip = p.join("cno.zip");
    let mut z = zip::ZipWriter::new(std::fs::File::create(&zip).unwrap());
    z.start_file("CNO.CSV", zip::write::SimpleFileOptions::default())
        .unwrap();
    std::io::Write::write_all(&mut z, b"CNO,Nome\r\n900000000001,X\r\n").unwrap();
    z.finish().unwrap();
    let erro = ler_obras(&zip, |_| true, |_| Ok(()), &|| false)
        .unwrap_err()
        .to_string();
    assert!(
        erro.contains("Situação") || erro.contains("situacao"),
        "{erro}"
    );
    assert_eq!(Situacao::do_codigo("PARALISADA"), Situacao::Paralisada);
    assert_eq!(Situacao::do_codigo("02"), Situacao::Ativa);
    assert_eq!(
        ler::data("20261001"),
        chrono::NaiveDate::from_ymd_opt(2026, 10, 1)
    );
    assert_eq!(ler::data("9999-12-31"), None);
}

/// Um servidor HTTP falso: `HEAD` com a versão, `GET` com `Range`; o primeiro `GET` cai no meio.
async fn servidor(corpo: Arc<Vec<u8>>, gets: Arc<AtomicUsize>) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = format!("http://{}/cno.zip", l.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let (mut s, _) = l.accept().await.unwrap();
            let (corpo, gets) = (corpo.clone(), gets.clone());
            tokio::spawn(async move {
                let mut buf = vec![0u8; 4096];
                let n = s.read(&mut buf).await.unwrap_or(0);
                let pedido = String::from_utf8_lossy(&buf[..n]).to_string();
                let inicio: usize = pedido
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("range: bytes=")
                            .map(|r| r.trim_end_matches('-').parse().unwrap_or(0))
                    })
                    .unwrap_or(0);
                let cab = |status: &str, tam: usize| {
                    format!("HTTP/1.1 {status}\r\nContent-Length: {tam}\r\nLast-Modified: Fri, 27 Nov 2026 06:00:00 GMT\r\nConnection: close\r\n\r\n")
                };
                if pedido.starts_with("HEAD") {
                    let _ = s.write_all(cab("200 OK", corpo.len()).as_bytes()).await;
                    return;
                }
                let n_get = gets.fetch_add(1, Ordering::SeqCst);
                let status = if inicio > 0 {
                    "206 Partial Content"
                } else {
                    "200 OK"
                };
                let resto = &corpo[inicio..];
                let _ = s.write_all(cab(status, resto.len()).as_bytes()).await;
                // o primeiro GET manda só a metade e fecha (a conexão "cai")
                let mandar = if n_get == 0 {
                    resto.len() / 2
                } else {
                    resto.len()
                };
                let _ = s.write_all(&resto[..mandar]).await;
            });
        }
    });
    endereco
}

/// [F9-R02] [F9-R03] o download: cai no meio e continua (`Range`); a cópia da mesma versão é reaproveitada.
#[tokio::test]
async fn f9_r03_download_retomado() {
    std::env::set_var("ENG_CNO_ESPERA_MS", "10");
    let p = pasta("download");
    let origem = p.join("origem.zip");
    // um zip com algum tamanho (o corte no meio precisa ter efeito)
    let mut obras = obras_padrao();
    for _ in 0..6 {
        obras.extend(obras_padrao());
    }
    gravar(&origem, &obras).unwrap();
    let corpo = Arc::new(std::fs::read(&origem).unwrap());
    let gets = Arc::new(AtomicUsize::new(0));
    let url = servidor(corpo.clone(), gets.clone()).await;
    let destino = p.join("copia");
    let b = baixar(&url, &destino, &|_, _| {}, &|| false).await.unwrap();
    assert!(!b.reaproveitado);
    assert_eq!(
        std::fs::read(&b.caminho).unwrap(),
        *corpo,
        "o arquivo inteiro, continuado do meio"
    );
    assert_eq!(gets.load(Ordering::SeqCst), 2, "o segundo GET continuou");
    let de_novo = baixar(&url, &destino, &|_, _| {}, &|| false).await.unwrap();
    assert!(de_novo.reaproveitado, "a mesma versão: não baixa de novo");
    assert_eq!(gets.load(Ordering::SeqCst), 2);
}
