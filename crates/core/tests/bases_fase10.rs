//! Teste das bases públicas da fase 10 no Eng CRM, com PostgreSQL de verdade (`ENG_TEST_PG`, um banco novo apagado no
//! fim; sem a variável, pula) e um servidor falso no lugar dos portais (CGU, ANTT, Turismo, DATASUS):
//!   [F10-R01] o CEIS e o CNEP: o arquivo do dia que ainda não saiu é pulado; a sanção em vigor vira aviso e risco.
//!   [F10-R02] o RNTRC pelo recurso mais novo do portal CKAN; [F10-R03] o Cadastur em xlsx;
//!   [F10-R04] os equipamentos do CNES só da UF da base da Receita;
//!   [F10-R05] o filtro "Está na base" da campanha e as empresas punidas fora;
//!   [F10-R08] as obras do CNO no Raio-X.
//! Dados fictícios.

use eng_core::config::ConfigConexao;
use eng_core::db::{self, Db};
use eng_plataforma::tarefa::Trabalho;
use eng_prospeccao::campanha::filtros::Filtros;
use eng_prospeccao::campanha::repositorio::PublicoDaReceita;
use eng_prospeccao::dossie::{bases, Alvo, Extras};
use std::io::Write;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// As empresas do teste: a construtora punida (com obra no CNO), a transportadora, o hotel e o hospital.
const CONSTRUTORA: &str = "11222333000181";
const TRANSPORTADORA: &str = "22333444000105";
const HOTEL: &str = "33444555000110";
const HOSPITAL: &str = "44555666000150";

/// Um banco novo, só deste teste; `None` sem `ENG_TEST_PG`.
async fn banco() -> Option<(Db, ConfigConexao)> {
    eng_core::reacoes::instalar();
    let url = std::env::var("ENG_TEST_PG").ok()?;
    let (cred, host) = url.split_once('@')?;
    let (usuario, senha) = cred.split_once(':').unwrap_or((cred, ""));
    let (host, porta) = host.split_once(':').unwrap_or((host, "5432"));
    let cfg = ConfigConexao {
        host: host.into(),
        porta: porta.parse().ok()?,
        usuario: usuario.into(),
        senha: senha.into(),
        banco: format!("eng_teste_f10_{}", std::process::id()),
    };
    Some((
        db::conectar(&cfg)
            .await
            .expect("conectar no PostgreSQL de teste"),
        cfg,
    ))
}

/// Apaga o banco do teste.
async fn apagar(db: Db, cfg: &ConfigConexao) {
    use sqlx::{ConnectOptions, Executor};
    db.close().await;
    if let Ok(mut c) = cfg
        .url_manutencao()
        .parse::<sqlx::postgres::PgConnectOptions>()
        .unwrap()
        .connect()
        .await
    {
        c.execute(format!("DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)", cfg.banco).as_str())
            .await
            .ok();
    }
}

/// Um zip com um arquivo.
fn zip_de(nome: &str, conteudo: &[u8]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    z.start_file(nome, zip::write::SimpleFileOptions::default())
        .unwrap();
    z.write_all(conteudo).unwrap();
    z.finish().unwrap().into_inner()
}

/// O CSV de um cadastro de sanções (latin-1, como a CGU publica).
fn sancoes_csv(cadastro: &str, linhas: &[(&str, &str, &str, &str)]) -> Vec<u8> {
    let mut t = String::from(
        "\"CADASTRO\";\"TIPO DE PESSOA\";\"CPF OU CNPJ DO SANCIONADO\";\"RAZÃO SOCIAL - CADASTRO RECEITA\";\
         \"CATEGORIA DA SANÇÃO\";\"DATA INÍCIO SANÇÃO\";\"DATA FINAL SANÇÃO\";\"ÓRGÃO SANCIONADOR\";\"UF ÓRGÃO SANCIONADOR\"\r\n",
    );
    for (cnpj, categoria, inicio, fim) in linhas {
        t.push_str(&format!(
            "\"{cadastro}\";\"J\";\"{cnpj}\";\"EMPRESA EXEMPLO\";\"{categoria}\";\"{inicio}\";\"{fim}\";\"Prefeitura Exemplo\";\"MG\"\r\n"
        ));
    }
    encoding_rs::WINDOWS_1252.encode(&t).0.into_owned()
}

/// A planilha do Cadastur, com título em cima do cabeçalho.
fn cadastur_xlsx() -> Vec<u8> {
    let mut w = rust_xlsxwriter::Workbook::new();
    let a = w.add_worksheet();
    a.write(0, 0, "Cadastur - Meios de Hospedagem").unwrap();
    let cab = [
        "CNPJ",
        "Nome Fantasia",
        "Tipo de Atividade",
        "Situação",
        "Município",
        "UF",
        "Telefone Comercial",
    ];
    for (i, c) in cab.iter().enumerate() {
        a.write(2, i as u16, *c).unwrap();
    }
    let linha = [
        "33.444.555/0001-10",
        "Hotel Exemplo",
        "Hotel",
        "Em Operação",
        "Juiz de Fora",
        "MG",
        "(32) 3215-0000",
    ];
    for (i, c) in linha.iter().enumerate() {
        a.write(3, i as u16, *c).unwrap();
    }
    w.save_to_buffer().unwrap()
}

/// Os arquivos de cada endereço do servidor falso (`None` = 404).
fn resposta(caminho: &str, base: &str) -> Option<Vec<u8>> {
    let hoje = db::hoje().format("%Y%m%d").to_string();
    let ontem = (db::hoje() - chrono::Days::new(1))
        .format("%Y%m%d")
        .to_string();
    let ckan = |url: &str, formato: &str| {
        format!(
            r#"{{"result":{{"resources":[{{"url":"{base}{url}","name":"Out26","format":"{formato}","last_modified":"2026-11-01T00:00:00"}},
            {{"url":"{base}/velho","name":"Jan20","format":"{formato}","last_modified":"2020-01-01T00:00:00"}}]}}}}"#
        )
        .into_bytes()
    };
    match caminho {
        c if c == format!("/download-de-dados/ceis/{hoje}") => Some(zip_de(
            "ceis.csv",
            &sancoes_csv(
                "CEIS",
                &[
                    (CONSTRUTORA, "Impedimento de licitar e contratar", "01/02/2026", "01/02/2028"),
                    (TRANSPORTADORA, "Suspensão", "01/01/2019", "01/01/2020"),
                ],
            ),
        )),
        // o CNEP de hoje ainda não saiu: vale o de ontem
        c if c == format!("/download-de-dados/cnep/{ontem}") => {
            Some(zip_de("cnep.csv", &sancoes_csv("CNEP", &[("55666777000199", "Multa", "01/03/2026", "")])))
        }
        "/api/3/action/package_show?id=rntrc" => Some(ckan("/rntrc.csv", "CSV")),
        "/api/3/action/package_show?id=meios-de-hospedagem" => Some(ckan("/cadastur.xlsx", "XLSX")),
        "/rntrc.csv" => Some(
            format!("nome_transportador;cpfcnpjtransportador;numero_rntrc;situacao_rntrc;municipio;uf;categoria_transportadora\n\
                     TRANSPORTES EXEMPLO LTDA;{TRANSPORTADORA};012345678;ATIVO;JUIZ DE FORA;MG;ETC\n")
            .into_bytes(),
        ),
        "/cadastur.xlsx" => Some(cadastur_xlsx()),
        c if c.starts_with("/cnes/BASE_DE_DADOS_CNES_") => Some(eng_prospeccao::dossie::bases::saude_equip::exemplo()),
        _ => None,
    }
}

/// Põe no ar o servidor falso e aponta as bases para ele.
async fn ligar_portais() {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    let b2 = base.clone();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            let base = b2.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; 8192];
                let n = s.read(&mut buf).await.unwrap_or(0);
                let pedido = String::from_utf8_lossy(&buf[..n]).to_string();
                let mut partes = pedido.split_whitespace();
                let (metodo, caminho) = (partes.next().unwrap_or(""), partes.next().unwrap_or(""));
                let (cab, corpo) = match resposta(caminho, &base) {
                    Some(c) => (
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            c.len()
                        ),
                        c,
                    ),
                    None => (
                        "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            .to_string(),
                        vec![],
                    ),
                };
                let _ = s.write_all(cab.as_bytes()).await;
                if metodo != "HEAD" {
                    let _ = s.write_all(&corpo).await;
                }
            });
        }
    });
    std::env::set_var("ENG_BASE_SANCOES", format!("{base}/download-de-dados"));
    std::env::set_var("ENG_BASE_RNTRC", &base);
    std::env::set_var("ENG_BASE_CADASTUR", &base);
    std::env::set_var("ENG_BASE_CNES", format!("{base}/cnes/"));
}

/// As quatro empresas na base da Receita (MG) e uma obra ativa da construtora no CNO.
async fn empresas_na_receita(db: &Db) {
    for (i, cnpj) in [CONSTRUTORA, TRANSPORTADORA, HOTEL, HOSPITAL]
        .iter()
        .enumerate()
    {
        sqlx::query("INSERT INTO receita_empresa (cnpj_basico, razao_social) VALUES ($1, $2); ")
            .bind(cnpj[..8].parse::<i32>().unwrap())
            .bind(format!("EMPRESA EXEMPLO {i}"))
            .execute(db)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, cnae_principal, uf, municipio) \
             VALUES ($1, $2, 4120400, 'MG', 4733)",
        )
        .bind(cnpj)
        .bind(cnpj[..8].parse::<i32>().unwrap())
        .execute(db)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO crm.obra_cno (cno, nome, situacao, inicio, cnpj_responsavel, area, municipio, uf) \
         VALUES ('900000000001', 'RESIDENCIAL EXEMPLO TORRE A', 'ativa', '2026-10-01', $1, 1500.5, 'JUIZ DE FORA', 'MG')",
    )
    .bind(CONSTRUTORA)
    .execute(db)
    .await
    .unwrap();
}

/// O que o Raio-X acha de uma empresa nas bases (fonte e fato).
async fn raio_x(db: &Db, cnpj: &str) -> Vec<(String, String, bool)> {
    let alvo = Alvo {
        cnpj: Some(cnpj.into()),
        ..Default::default()
    };
    let mut x = Extras::default();
    bases::sancoes::coletar(db, &alvo, &mut x).await;
    bases::rntrc::coletar(db, &alvo, &mut x).await;
    bases::cadastur::coletar(db, &alvo, &mut x).await;
    bases::saude_equip::coletar(db, &alvo, &mut x).await;
    bases::obras::coletar(db, &alvo, &mut x).await;
    x.evidencias
        .into_iter()
        .map(|e| (e.fonte, e.fato, e.risco))
        .collect()
}

/// [F10-R01] a [F10-R04] e [F10-R08]: o que cada empresa mostra no Raio-X.
async fn conferir_raio_x(db: &Db) {
    let c = raio_x(db, CONSTRUTORA).await;
    assert_eq!(c.len(), 2, "{c:?}");
    assert!(
        c[0].0 == "sancoes" && c[0].2 && c[0].1.contains("Impedimento de licitar"),
        "{c:?}"
    );
    assert_eq!(
        c[1].1,
        "Responsável por 1 obra(s) ativa(s) no CNO: RESIDENCIAL EXEMPLO TORRE A (início em 01/10/2026, 1.501 m²)"
    );
    let t = raio_x(db, TRANSPORTADORA).await;
    assert_eq!(t.len(), 1, "a suspensão de 2019 acabou: {t:?}");
    assert!(
        t[0].1
            .starts_with("Transportadora de carga registrada na ANTT"),
        "{t:?}"
    );
    assert!(raio_x(db, HOTEL).await[0]
        .1
        .starts_with("Hotel no Cadastur"));
    let h = raio_x(db, HOSPITAL).await;
    let temas: Vec<&str> = h.iter().map(|e| e.0.as_str()).collect();
    assert_eq!(
        temas,
        ["cnes_equip", "cnes_equip"],
        "ar central e oxigênio; a clínica do RJ ficou de fora: {h:?}"
    );
    let aviso = bases::sancoes::em_vigor_do_cnpj(db, CONSTRUTORA)
        .await
        .unwrap();
    assert_eq!(aviso.len(), 1, "o aviso da ficha");
}

/// [F10-R05] o público da campanha pelas bases (todas no CNAE 4120400 de MG).
async fn conferir_campanha(db: &Db) {
    let contar = |bases: &[&str], manter: bool| {
        let f = Filtros {
            ufs: vec!["MG".into()],
            cnaes: vec![4120400],
            excluir_clientes: false,
            excluir_outras_campanhas: false,
            bases: bases.iter().map(|b| b.to_string()).collect(),
            manter_punidas: manter,
            ..Default::default()
        };
        async move {
            let f = f.preparar(db, false).await.unwrap();
            PublicoDaReceita::contar(db, &f).await.unwrap().0
        }
    };
    assert_eq!(contar(&[], false).await, 3, "a construtora punida sai");
    assert_eq!(contar(&[], true).await, 4);
    assert_eq!(contar(&["rntrc"], false).await, 1);
    assert_eq!(
        contar(&["rntrc", "cadastur"], false).await,
        2,
        "qualquer uma das bases"
    );
    assert_eq!(
        contar(&["cno"], false).await,
        0,
        "a única com obra é a punida"
    );
    assert_eq!(contar(&["cno"], true).await, 1);
    assert_eq!(contar(&["cnes_equip"], false).await, 1, "o hospital");
}

#[tokio::test]
async fn f10_r01_a_r05_e_r08_bases_publicas() {
    let Some((db, cfg)) = banco().await else {
        eprintln!("ENG_TEST_PG não definido; teste pulado");
        return;
    };
    ligar_portais().await;
    empresas_na_receita(&db).await;
    let fontes: Vec<String> = ["sancoes", "rntrc", "cadastur", "cnes_equip"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let r = bases::importar(&db, &fontes, &["MG".into()], false, &Trabalho::default())
        .await
        .unwrap();
    assert!(
        r.contains("Empresas punidas (CEIS e CNEP): 3 registros"),
        "{r}"
    );
    let situacao = bases::situacao(&db).await.unwrap();
    let registros = |f: &str| {
        situacao
            .iter()
            .find(|b| b.fonte == f)
            .map(|b| (b.registros, b.referencia.clone().unwrap_or_default()))
    };
    assert_eq!(
        registros("rntrc").unwrap(),
        (1, "ANTT, Out26".to_string()),
        "o recurso mais novo"
    );
    assert_eq!(registros("cadastur").unwrap().0, 1);
    assert_eq!(
        registros("cnes_equip").unwrap().0,
        2,
        "só MG, só os de engenharia"
    );
    assert!(
        registros("sancoes").unwrap().1.contains("CNEP"),
        "{situacao:?}"
    );
    conferir_raio_x(&db).await;
    conferir_campanha(&db).await;
    apagar(db, &cfg).await;
}
