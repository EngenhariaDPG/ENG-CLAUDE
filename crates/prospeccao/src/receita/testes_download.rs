//! Download contra um servidor falso que cai no meio, pede para esperar e manda zip corrompido.

use super::*;
use std::collections::HashMap;
use std::sync::Mutex as M;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn arquivos_do_mes(pasta: &Path, completo: bool) -> Vec<(String, Vec<u8>)> {
    let mut nomes: Vec<String> = vec!["Cnaes.zip".into(), "Municipios.zip".into()];
    for p in ["Estabelecimentos", "Empresas", "Socios"] {
        for i in 0..10 {
            if !completo && p == "Socios" && i == 9 {
                continue;
            }
            nomes.push(format!("{p}{i}.zip"));
        }
    }
    nomes
        .into_iter()
        .map(|n| {
            let c = pasta.join(&n);
            // conteúdo diferente e com algum tamanho para o corte no meio ter efeito
            let linhas: Vec<Vec<String>> = (0..400)
                .map(|i| vec![format!("{n}-{i}"), "x".repeat(40)])
                .collect();
            gerar_teste::zip(&c, "dados.csv", &linhas);
            (n, std::fs::read(&c).unwrap())
        })
        .collect()
}

fn propfind(base: &str, itens: &[(String, u64)]) -> String {
    let mut x = String::from(r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:">"#);
    x.push_str(&format!("<d:response><d:href>{base}</d:href></d:response>"));
    for (n, t) in itens {
        x.push_str(&format!(
            "<d:response><d:href>{base}{n}</d:href><d:propstat><d:prop><d:getcontentlength>{t}</d:getcontentlength></d:prop></d:propstat></d:response>"
        ));
    }
    x.push_str("</d:multistatus>");
    x
}

type Dados = std::sync::Arc<HashMap<String, Vec<u8>>>;
type Pedidos = std::sync::Arc<M<HashMap<String, u32>>>;

/// Liga o servidor falso numa porta livre e devolve a porta.
async fn servidor_falso(dados: Dados, pedidos: Pedidos) -> u16 {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = l.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((s, _)) = l.accept().await {
            tokio::spawn(atender(s, dados.clone(), pedidos.clone()));
        }
    });
    porta
}

fn resposta(cod: &str, extra: &str, corpo: &[u8]) -> Vec<u8> {
    let mut v = format!(
        "HTTP/1.1 {cod}\r\nContent-Length: {}\r\n{extra}Connection: close\r\n\r\n",
        corpo.len()
    )
    .into_bytes();
    v.extend_from_slice(corpo);
    v
}

/// Método, caminho e o começo do `Range` (se veio).
fn ler_pedido(req: &str) -> (String, String, Option<u64>) {
    let mut partes = req.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("").to_string();
    let range = req.lines().find_map(|l| {
        l.to_lowercase()
            .strip_prefix("range: bytes=")
            .and_then(|r| {
                r.trim_end_matches('-')
                    .trim()
                    .trim_end_matches('-')
                    .parse()
                    .ok()
            })
    });
    (metodo, caminho, range)
}

/// Lista dos meses e dos arquivos; o mês novo (2026-10) ainda está sendo publicado (falta um arquivo de sócios).
fn resposta_propfind(caminho: &str, dados: &HashMap<String, Vec<u8>>) -> Vec<u8> {
    let itens = |sem: &str| -> Vec<(String, u64)> {
        dados
            .iter()
            .filter(|(n, _)| n.as_str() != sem)
            .map(|(n, d)| (n.clone(), d.len() as u64))
            .collect()
    };
    let x = if caminho.ends_with("/CNPJ/") {
        propfind(
            "/webdav/CNPJ/",
            &[("2026-09/".into(), 0), ("2026-10/".into(), 0)],
        )
    } else if caminho.contains("2026-10") {
        propfind("/webdav/CNPJ/2026-10/", &itens("Socios9.zip"))
    } else {
        propfind("/webdav/CNPJ/2026-09/", &itens(""))
    };
    resposta("207 Multi-Status", "", x.as_bytes())
}

/// Na primeira vez de certos arquivos o servidor falha de propósito.
fn falha_de_proposito(nome: &str, vez: u32, d: &[u8]) -> Option<Vec<u8>> {
    match (nome, vez) {
        // cai no meio: anuncia o tamanho inteiro, manda metade e fecha
        ("Estabelecimentos0.zip", 1) => {
            let mut v = resposta("200 OK", "", d);
            let cabecalho = v.len() - d.len();
            v.truncate(cabecalho + d.len() / 2);
            Some(v)
        }
        // servidor ocupado
        ("Socios3.zip", 1) => Some(resposta(
            "503 Service Unavailable",
            "Retry-After: 1\r\n",
            b"",
        )),
        // zip corrompido (tamanho certo, conteúdo lixo)
        ("Empresas1.zip", 1) => Some(resposta("200 OK", "", &vec![7u8; d.len()])),
        _ => None,
    }
}

/// O arquivo inteiro ou a partir do `Range` pedido.
fn resposta_arquivo(range: Option<u64>, d: &[u8]) -> Vec<u8> {
    match range {
        Some(ini) if (ini as usize) < d.len() => {
            let extra = format!("Content-Range: bytes {ini}-{}/{}\r\n", d.len() - 1, d.len());
            resposta("206 Partial Content", &extra, &d[ini as usize..])
        }
        Some(_) => resposta("416 Range Not Satisfiable", "", b""),
        None => resposta("200 OK", "", d),
    }
}

async fn atender(mut s: tokio::net::TcpStream, dados: Dados, pedidos: Pedidos) {
    let mut buf = vec![0u8; 8192];
    let n = s.read(&mut buf).await.unwrap_or(0);
    let (metodo, caminho, range) = ler_pedido(&String::from_utf8_lossy(&buf[..n]));
    let saida = if metodo == "PROPFIND" {
        resposta_propfind(&caminho, &dados)
    } else {
        let nome = caminho.rsplit('/').next().unwrap_or("").to_string();
        match dados.get(&nome) {
            None => resposta("404 Not Found", "", b""),
            Some(d) => {
                let vez = {
                    let mut g = pedidos.lock().unwrap();
                    let c = g.entry(nome.clone()).or_insert(0);
                    *c += 1;
                    *c
                };
                falha_de_proposito(&nome, vez, d).unwrap_or_else(|| resposta_arquivo(range, d))
            }
        }
    };
    let _ = s.write_all(&saida).await;
}

#[tokio::test]
async fn baixa_retomando_e_conferindo() {
    let tmp = std::env::temp_dir().join(format!("eng-dl-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let origem = tmp.join("origem");
    std::fs::create_dir_all(&origem).unwrap();
    let set09 = arquivos_do_mes(&origem, true);
    let dados: Dados = std::sync::Arc::new(set09.iter().cloned().collect());
    let pedidos: Pedidos = Default::default();
    let porta = servidor_falso(dados.clone(), pedidos.clone()).await;

    let cfg = ConfigReceita {
        url: format!("http://127.0.0.1:{porta}/webdav/CNPJ"),
        url_download: format!("http://127.0.0.1:{porta}/dav/{{mes}}/{{arquivo}}"),
        ..Default::default()
    };
    let remoto = Remoto::new(&cfg).unwrap();
    // 2026-10 está incompleto: usa 2026-09
    let (mes, arquivos) = remoto.mes_atual().await.unwrap();
    assert_eq!(mes, "2026-09");
    assert_eq!(arquivos.len(), 32);

    let destino = tmp.join("destino");
    std::fs::create_dir_all(&destino).unwrap();
    // um arquivo já inteiro no disco e outro pela metade (sessão anterior interrompida)
    std::fs::write(destino.join("Cnaes.zip"), &dados["Cnaes.zip"]).unwrap();
    let m = &dados["Municipios.zip"];
    std::fs::write(destino.join("Municipios.parcial"), &m[..m.len() / 3]).unwrap();

    let t = Trabalho::default();
    assert!(t.comecar("teste"));
    let total: u64 = arquivos.iter().map(|a| a.tamanho).sum();
    baixar_todos(&remoto, &mes, &arquivos, &destino, 3, &t)
        .await
        .unwrap();
    for a in &arquivos {
        assert_eq!(
            std::fs::read(destino.join(&a.nome)).unwrap(),
            dados[&a.nome],
            "{} igual ao do servidor",
            a.nome
        );
        assert!(!destino.join(&a.nome).with_extension("parcial").exists());
    }
    let p = t.ver();
    assert_eq!(
        (p.feito, p.total),
        (total, total),
        "progresso nunca passa de 100%"
    );
    let g = pedidos.lock().unwrap().clone();
    assert!(
        !g.contains_key("Cnaes.zip"),
        "arquivo inteiro não é baixado de novo"
    );
    assert_eq!(g["Estabelecimentos0.zip"], 2, "retomou depois da queda");
    assert_eq!(g["Socios3.zip"], 2, "esperou o servidor ocupado");
    assert_eq!(g["Empresas1.zip"], 2, "baixou de novo o zip corrompido");
    assert_eq!(g["Municipios.zip"], 1, "continuou de onde parou");
    assert_eq!(faltando_baixar(&destino, &arquivos), 0);

    erros_claros(&remoto, &cfg, &mes, &destino, &t).await;
    let _ = std::fs::remove_dir_all(&tmp);
}

/// Arquivo que sumiu e mês fixo incompleto dão erro definitivo, dizendo o que houve.
async fn erros_claros(
    remoto: &Remoto,
    cfg: &ConfigReceita,
    mes: &str,
    destino: &Path,
    t: &Trabalho,
) {
    let nao = ArquivoRemoto {
        nome: "Nao.zip".into(),
        tamanho: 10,
    };
    let r = remoto
        .baixar(mes, &nao, &destino.join("Nao.zip"), t, &Placar::new(t))
        .await;
    assert!(r.unwrap_err().to_string().contains("não existe mais"));

    let fixo = Remoto::new(&ConfigReceita {
        mes: Some("2026-10".into()),
        ..cfg.clone()
    })
    .unwrap();
    let e = fixo.mes_atual().await.unwrap_err().to_string();
    assert!(
        e.contains("Socios (9 de 10)") && e.contains("mês está fixo"),
        "{e}"
    );
}

#[test]
fn velocidade_em_texto() {
    assert_eq!(
        texto_velocidade(2.0 * 1024.0 * 1024.0, 0),
        "2,0 MB/s · faltam menos de 2 min"
    );
    assert!(texto_velocidade(1024.0 * 1024.0, 30 * 60 * 1024 * 1024).contains("~30 min"));
    assert!(texto_velocidade(500.0 * 1024.0, 0).starts_with("500 KB/s"));
}
