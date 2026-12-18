//! Teste da fase 26 no Eng CRM com PostgreSQL de verdade (`ENG_TEST_PG`, um banco novo apagado no fim; sem a
//! variável, pula): o relatório de funcionamento num banco vazio (falhas e atenções), num banco que cruza e num que
//! não cruza (F26-R03, F26-R04), o uso das fontes gravado nos Raio-X (F26-R05) e a sondagem das bases contra um
//! portal falso e um endereço fechado (F26-R06). Dados fictícios.

use eng_core::config::ConfigConexao;
use eng_core::db::{self, Db};
use eng_core::relatorio::{self, bases, programa, uso, ItemRelatorio};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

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
        banco: format!("eng_teste_f26_{}", std::process::id()),
    };
    Some((db::conectar(&cfg).await.expect("conectar no PostgreSQL de teste"), cfg))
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

/// Roda os comandos SQL do teste.
async fn sql(db: &Db, comandos: &[&str]) {
    for c in comandos {
        sqlx::query(c).execute(db).await.unwrap_or_else(|e| panic!("{c}: {e}"));
    }
}

/// O item pelo começo do nome.
fn achar<'a>(itens: &'a [ItemRelatorio], nome: &str) -> &'a ItemRelatorio {
    itens
        .iter()
        .find(|i| i.nome.starts_with(nome))
        .unwrap_or_else(|| panic!("sem o item {nome}: {itens:#?}"))
}

/// [F26-R03] O banco vazio: a Receita falha, as bases nunca importadas ficam em atenção, as obras também.
async fn f26_r03_banco_vazio(db: &Db) {
    let (itens, _) = bases::itens_das_bases(db).await.unwrap();
    assert_eq!(achar(&itens, "Base da Receita").estado, "falha");
    assert_eq!(achar(&itens, "Dívida ativa da União").valor, "nunca importada");
    assert_eq!(achar(&itens, "Obras do CNO").estado, "atencao");
    assert_eq!(achar(&itens, "Tabela de municípios").estado, "ok");
}

/// A Receita de MG (duas empresas em Juiz de Fora), a PGFN que cruza, o SIF que não cruza, uma obra e um Raio-X.
async fn dados(db: &Db) {
    sql(db, &[
        "INSERT INTO receita_importacao (uf, mes, estabelecimentos) VALUES ('MG', '2026-11', 2)",
        "INSERT INTO receita_empresa (cnpj_basico, razao_social, natureza_juridica, capital_social, porte) \
         VALUES (11222333, 'CONSTRUTORA EXEMPLO LTDA', 2062, 100000, '05'), (22333444, 'METALURGICA EXEMPLO SA', 2054, 9000, '05')",
        "INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, matriz, cnae_principal, uf, municipio, telefone1) VALUES \
         ('11222333000181', 11222333, true, 4120400, 'MG', 4733, '3232150000'), \
         ('22333444000172', 22333444, true, 2511000, 'MG', 4733, NULL)",
        "INSERT INTO pgfn_divida (cnpj, sistema, inscricoes, valor, ajuizadas) VALUES \
         ('11222333000181', 'fgts', 1, 1000, 0), ('99888777000166', 'fgts', 1, 500, 0)",
        "INSERT INTO sif_estabelecimento (numero_sif, cnpj, razao_social, uf) VALUES (1234, '55666777000190', 'FRIGORIFICO EXEMPLO', 'MG')",
        "INSERT INTO base_publica (fonte, referencia, registros, importado_em) VALUES \
         ('pgfn', 'PGFN 2026-3', 2, now()), ('sif', 'MAPA', 0, now() - interval '200 days')",
        "INSERT INTO obra_cno (cno, nome, situacao, cnpj_responsavel, municipio, uf, area, unidade, encontrada_em) \
         VALUES ('900000000251', 'OBRA', 'ativa', '11222333000181', 'JUIZ DE FORA', 'MG', 300, 'm2', now())",
        "INSERT INTO empresa (codigo, razao_social, cnpj, cidade, uf) VALUES ('E-TESTE', 'CLIENTE EXEMPLO', '11222333000181', 'Juiz de Fora', 'MG')",
    ]).await;
    let consultas = serde_json::json!({"consultas": [
        {"fonte": "bndes", "situacao": "falhou", "detalhe": "BNDES respondeu 503 para 11.222.333/0001-81"},
        {"fonte": "bndes", "situacao": "falhou", "detalhe": "BNDES respondeu 503 para 11.222.333/0001-81"},
        {"fonte": "licitacoes", "situacao": "ok", "detalhe": "3 itens ganhos"},
        {"fonte": "redes", "situacao": "pulado", "detalhe": "desligado"}
    ]});
    sqlx::query(
        "INSERT INTO raio_x (empresa_id, origem, dados, fontes, gerado_em) \
         SELECT id, 'empresa', $1, '[{\"tipo\":\"site\"},{\"tipo\":\"busca\"}]'::jsonb, now() FROM empresa LIMIT 1",
    )
    .bind(consultas)
    .execute(db)
    .await
    .unwrap();
}

/// [F26-R03, F26-R04] Com dados: a Receita em dia, o SIF vazio e velho, a PGFN e a obra cruzam, o SIF não cruza.
async fn f26_r04_cruzamentos(db: &Db) {
    let (itens, c) = bases::itens_das_bases(db).await.unwrap();
    assert_eq!(achar(&itens, "Base da Receita — MG").estado, "ok");
    assert_eq!(achar(&itens, "Inspeção federal").estado, "falha", "zero registros gravados");
    assert_eq!(achar(&itens, "Dívida ativa da União").estado, "ok");
    let x = bases::itens_dos_cruzamentos(db, &c).await.unwrap();
    assert_eq!(achar(&x, "Municípios da Receita com código do IBGE").estado, "ok");
    assert_eq!(achar(&x, "Obras do CNO com o CNPJ").valor, "1 de 1 (100,0%)");
    assert_eq!(achar(&x, "Empresas do CRM com o CNPJ").estado, "info", "cruzar uma parte é normal (F27-R04)");
    assert_eq!(achar(&x, "Dívida ativa da União (PGFN) × base").valor, "1 de 2 (50,0%)");
    assert_eq!(achar(&x, "Inspeção federal de alimentos (SIF/MAPA) × base").estado, "falha");
    assert_eq!(achar(&x, "Municípios da RAIS").estado, "info", "nada para cruzar");
}

/// [F26-R05] O uso das fontes: o BNDES falhou sempre (falha, sem o CNPJ na mensagem), as licitações ok.
async fn f26_r05_uso(db: &Db) {
    let itens = uso::itens_do_uso(db, 1).await.unwrap();
    let bndes = achar(&itens, "BNDES");
    assert_eq!(bndes.estado, "falha");
    assert!(bndes.detalhe.contains("BNDES respondeu 503 para #"), "{}", bndes.detalhe);
    assert_eq!(achar(&itens, "licitações ganhas").estado, "ok");
    assert_eq!(achar(&itens, "redes sociais").estado, "info");
    assert!(achar(&itens, "Páginas lidas").valor.contains("site: 1"));
}

/// [F26-R01, F26-R02] O relatório inteiro, sem o teste ao vivo: sem dado de cliente no arquivo.
async fn f26_r01_relatorio_sem_dado_de_cliente(db: &Db) {
    let dados = programa::DadosDoPrograma {
        versao: "2.54.0".into(),
        supervisor: vec![("Banco".into(), true, "ligado".into())],
        ..Default::default()
    };
    let p = programa::itens_do_programa(db, &dados).await.unwrap();
    assert!(achar(&p, "Banco (versão e tamanho)").valor.starts_with("PostgreSQL"));
    let (b, c) = bases::itens_das_bases(db).await.unwrap();
    let secoes = vec![
        relatorio::secao("Programa", "", p),
        relatorio::secao("Bases", "", b),
        relatorio::secao("Cruzamentos", "", bases::itens_dos_cruzamentos(db, &c).await.unwrap()),
        relatorio::secao("Uso", "", uso::itens_do_uso(db, 1).await.unwrap()),
    ];
    let md = relatorio::markdown(&relatorio::juntar("2.54.0", false, 1.0, secoes));
    for dado in ["EXEMPLO", "11222333", "11.222.333", "3232150000"] {
        assert!(!md.contains(dado), "o relatório mostrou {dado}");
    }
    assert!(md.contains("## O que precisa de atenção"));
}

/// Um portal CKAN falso com o conjunto do RNTRC.
async fn portal_falso() -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            tokio::spawn(async move {
                let mut buf = vec![0u8; 4096];
                let n = s.read(&mut buf).await.unwrap_or(0);
                let pedido = String::from_utf8_lossy(&buf[..n]).to_string();
                let corpo = if pedido.contains("package_show?id=rntrc") {
                    r#"{"result":{"resources":[{"format":"CSV","url":"http://x/rntrc.csv","name":"RNTRC 2026-11","last_modified":"2026-11-30"}]}}"#
                } else {
                    ""
                };
                let cab = if corpo.is_empty() { "404 Not Found" } else { "200 OK" };
                let resposta = format!("HTTP/1.1 {cab}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}", corpo.len());
                let _ = s.write_all(resposta.as_bytes()).await;
            });
        }
    });
    base
}

/// [F26-R06] A sondagem: o portal falso responde o arquivo mais novo; o endereço fechado vira erro, sem travar.
async fn f26_r06_sondagem() {
    let base = portal_falso().await;
    std::env::set_var("ENG_BASE_RNTRC", &base);
    let r = eng_prospeccao::dossie::bases::sondagem::sondar("rntrc", &[]).await.unwrap();
    assert_eq!(r, "arquivo mais novo: RNTRC 2026-11");
    std::env::set_var("ENG_BASE_CADASTUR", "http://127.0.0.1:9");
    let e = eng_prospeccao::dossie::bases::sondagem::sondar("cadastur", &[]).await.unwrap_err();
    assert!(e.to_string().contains("Cadastur"), "{e}");
}

#[tokio::test]
async fn f26_relatorio_de_funcionamento() {
    let Some((db, cfg)) = banco().await else {
        eprintln!("ENG_TEST_PG não definido; teste pulado");
        return;
    };
    f26_r03_banco_vazio(&db).await;
    dados(&db).await;
    f26_r04_cruzamentos(&db).await;
    f26_r05_uso(&db).await;
    f26_r01_relatorio_sem_dado_de_cliente(&db).await;
    f26_r06_sondagem().await;
    apagar(db, &cfg).await;
}
