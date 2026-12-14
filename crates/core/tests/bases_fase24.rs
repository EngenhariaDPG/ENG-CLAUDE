//! Teste das bases públicas da fase 24 no Eng CRM, com PostgreSQL de verdade (`ENG_TEST_PG`, um banco novo apagado no
//! fim; sem a variável, pula) e um servidor falso no lugar dos portais (IBAMA, INEP, INSS):
//!   [F24-R02] o CTF do IBAMA separado por UF: só o arquivo de MG; a atividade vira evidência no Raio-X;
//!   [F24-R03] o Censo Escolar: só a escola privada em atividade; a da mantenedora também aparece;
//!   [F24-R06] as CAT dos meses mais novos e os empregos (RAIS e Caged) no painel dos setores da cidade.
//! O FTP da RAIS e do Caged tem o próprio teste (`eng-prospeccao`, `emprego`); aqui os empregos entram direto no
//! banco. Dados fictícios.

use eng_core::config::ConfigConexao;
use eng_core::db::{self, Db};
use eng_plataforma::tarefa::Trabalho;
use eng_prospeccao::dossie::bases::fase24_repositorio::{SetorEmprego, Setores};
use eng_prospeccao::dossie::{bases, Alvo, Extras};
use std::io::Write;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// A indústria (no CTF, mantenedora do colégio) e o colégio.
const INDUSTRIA: &str = "11222333000181";
const COLEGIO: &str = "44555666000150";

/// Juiz de Fora, com 6 algarismos (como nos microdados).
const JUIZ_DE_FORA: i32 = 313670;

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
        banco: format!("eng_teste_f24_{}", std::process::id()),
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

/// Texto em latin1 (como os órgãos publicam).
fn latin1(t: &str) -> Vec<u8> {
    encoding_rs::WINDOWS_1252.encode(t).0.into_owned()
}

/// A resposta do `package_show` com os arquivos (nome e caminho).
fn ckan(base: &str, recursos: &[(&str, &str, &str)]) -> Vec<u8> {
    let r: Vec<serde_json::Value> = recursos
        .iter()
        .map(|(nome, caminho, formato)| {
            serde_json::json!({"name": nome, "format": formato, "url": format!("{base}{caminho}"),
                               "last_modified": "2026-11-30T10:00:00"})
        })
        .collect();
    serde_json::json!({"success": true, "result": {"resources": r}})
        .to_string()
        .into_bytes()
}

/// O CTF de uma UF.
fn ctf(uf: &str, cnpj: &str) -> Vec<u8> {
    latin1(&format!(
        "CNPJ;Razão Social;Código da Categoria;Categoria;Atividade;Situação Cadastral;Município;UF\n\
         {cnpj};INDUSTRIA EXEMPLO LTDA;15;Indústria Química;Fabricação de resinas;Ativa;Juiz de Fora;{uf}\n"
    ))
}

/// O Censo Escolar: o colégio, a escola da mantenedora, uma estadual e uma fechada.
fn censo() -> Vec<u8> {
    let csv = latin1(&format!(
        "SG_UF;NO_MUNICIPIO;NO_ENTIDADE;CO_ENTIDADE;TP_DEPENDENCIA;TP_SITUACAO_FUNCIONAMENTO;NU_CNPJ_ESCOLA_PRIVADA;\
         NU_CNPJ_MANTENEDORA;QT_MAT_BAS;QT_SALAS_UTILIZA_CLIMATIZADAS;IN_ACESSIBILIDADE_ELEVADOR\n\
         MG;Juiz de Fora;COLÉGIO EXEMPLO;31000001;4;1;{COLEGIO};{INDUSTRIA};820;24;1\n\
         MG;Juiz de Fora;ESCOLA ESTADUAL EXEMPLO;31000002;2;1;;;300;0;0\n\
         MG;Juiz de Fora;COLÉGIO FECHADO;31000003;4;2;55666777000199;;0;0;0\n"
    ));
    zip_de(
        "microdados_censo_escolar/dados/microdados_ed_basica.csv",
        &csv,
    )
}

/// Um mês das CAT: dois acidentes na construção (um com morte) e um num restaurante, e um em São Paulo.
fn cat(dia: &str) -> Vec<u8> {
    let csv = latin1(&format!(
        "Data Acidente;CNAE2.0 Empregador;CNAE2.0 Empregador;Indica Óbito Acidente;Munic Empr;Tipo do Acidente;\
         CNPJ/CEI Empregador\n\
         {dia}/09/2026;4120;Construcao de Edific;Não;313670-Juiz de Fora;Típico;{INDUSTRIA}\n\
         {dia}/09/2026;4120;Construcao de Edific;Sim;313670-Juiz de Fora;Típico;66777888000177\n\
         {dia}/09/2026;5611;Restaurantes;Não;313670-Juiz de Fora;Trajeto;77888999000166\n\
         {dia}/09/2026;4120;Construcao de Edific;Não;355030-Sao Paulo;Típico;88999000000155\n"
    ));
    zip_de("D.SDA.PDA.005.CAT.csv", &csv)
}

/// O que o servidor falso responde a cada caminho.
fn resposta(caminho: &str, base: &str) -> Option<Vec<u8>> {
    match caminho {
        "/ibama/api/3/action/package_show?id=pessoas-juridicas-inscritas-no-ctf-app" => Some(ckan(
            base,
            &[
                (
                    "Pessoas Jurídicas - MG",
                    "/ibama/dados/CTF/APP/MG/pessoasJuridicas.csv",
                    "CSV",
                ),
                (
                    "Pessoas Jurídicas - SP",
                    "/ibama/dados/CTF/APP/SP/pessoasJuridicas.csv",
                    "CSV",
                ),
            ],
        )),
        "/ibama/dados/CTF/APP/MG/pessoasJuridicas.csv" => Some(ctf("MG", INDUSTRIA)),
        "/ibama/dados/CTF/APP/SP/pessoasJuridicas.csv" => Some(ctf("SP", "22333444000105")),
        c if c.starts_with("/inep/microdados_censo_escolar_") => Some(censo()),
        c if c.starts_with("/inss/api/3/action/package_show") => Some(ckan(
            base,
            &[
                (
                    "CAT - Setembro 2026",
                    "/inss/D.SDA.PDA.005.CAT.202609.ZIP",
                    "ZIP",
                ),
                (
                    "CAT - Outubro 2026",
                    "/inss/D.SDA.PDA.005.CAT.202610.ZIP",
                    "CSV",
                ),
            ],
        )),
        "/inss/D.SDA.PDA.005.CAT.202609.ZIP" => Some(cat("10")),
        "/inss/D.SDA.PDA.005.CAT.202610.ZIP" => Some(cat("20")),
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
    std::env::set_var("ENG_BASE_IBAMA_CTF", format!("{base}/ibama"));
    std::env::set_var("ENG_BASE_INEP_ESCOLAS", format!("{base}/inep"));
    std::env::set_var("ENG_BASE_CAT", format!("{base}/inss"));
}

/// O que o Raio-X acha de uma empresa no CTF e no censo (fonte, fato e tema).
async fn raio_x(db: &Db, cnpj: &str) -> Vec<(String, String, Option<String>)> {
    let alvo = Alvo {
        cnpj: Some(cnpj.into()),
        ..Default::default()
    };
    let mut x = Extras::default();
    bases::ibama::coletar(db, &alvo, &mut x).await;
    bases::escolas::coletar(db, &alvo, &mut x).await;
    x.evidencias
        .into_iter()
        .map(|e| (e.fonte, e.fato, e.tema))
        .collect()
}

/// [F24-R02] e [F24-R03]: o Raio-X da indústria (CTF e o colégio que ela mantém) e o do colégio.
async fn conferir_raio_x(db: &Db) {
    let i = raio_x(db, INDUSTRIA).await;
    assert_eq!(i.len(), 2, "{i:?}");
    assert_eq!(
        i[0],
        (
            "ibama_ctf".into(),
            "Indústria Química: Fabricação de resinas no Cadastro Técnico Federal do IBAMA, situação ativa".into(),
            Some("inflamaveis".into())
        )
    );
    assert!(
        i[1].1
            .starts_with("Escola da mesma mantenedora: COLÉGIO EXEMPLO"),
        "{i:?}"
    );
    let c = raio_x(db, COLEGIO).await;
    assert_eq!(c.len(), 1, "{c:?}");
    assert!(
        c[0].1
            .starts_with("Escola privada COLÉGIO EXEMPLO no Censo Escolar ")
            && c[0].1.ends_with(
                "(INEP) em Juiz de Fora/MG: 820 matrículas, 24 salas com ar-condicionado, elevador"
            ),
        "{c:?}"
    );
    assert_eq!(c[0].2.as_deref(), Some("climatizacao"));
}

/// [F24-R06] o painel de Juiz de Fora: empregos e acidentes por setor, com o nome do CNAE.
async fn conferir_painel(db: &Db) {
    let empregos = vec![
        SetorEmprego {
            municipio: JUIZ_DE_FORA,
            cnae: "4120".into(),
            estabelecimentos: 120,
            vinculos: 2000,
            saldo_12_meses: 50,
        },
        SetorEmprego {
            municipio: JUIZ_DE_FORA,
            cnae: "5611".into(),
            estabelecimentos: 300,
            vinculos: 3000,
            saldo_12_meses: -20,
        },
    ];
    Setores::substituir_empregos(db, &empregos, "RAIS 2025, Caged 10/2025 a 09/2026")
        .await
        .unwrap();
    let p = bases::painel::painel(db, Some(JUIZ_DE_FORA)).await.unwrap();
    let cidades: Vec<String> = p
        .cidades
        .iter()
        .map(|c| format!("{}/{}", c.nome, c.uf))
        .collect();
    assert!(
        cidades.iter().any(|c| c.starts_with("Juiz de Fora/MG")),
        "{cidades:?}"
    );
    assert_eq!(
        p.cidades.len(),
        1,
        "a CAT de São Paulo ficou de fora: {cidades:?}"
    );
    assert_eq!(p.municipio, Some(JUIZ_DE_FORA));
    let linhas: Vec<(&str, i32, i32, i32)> = p
        .setores
        .iter()
        .map(|s| (s.cnae.as_str(), s.vinculos, s.acidentes, s.obitos))
        .collect();
    assert_eq!(linhas, vec![("5611", 3000, 2, 0), ("4120", 2000, 4, 2)]);
    assert!(
        p.setores[1]
            .descricao
            .as_deref()
            .unwrap_or("")
            .to_uppercase()
            .contains("EDIF"),
        "{:?}",
        p.setores[1]
    );
    assert_eq!(
        p.referencia_emprego.as_deref(),
        Some("RAIS 2025, Caged 10/2025 a 09/2026")
    );
    assert_eq!(
        p.referencia_cat.as_deref(),
        Some("INSS, CAT de 09/2026 a 10/2026")
    );
    // a cidade que não tem dado volta para a primeira da lista
    assert_eq!(
        bases::painel::painel(db, Some(1)).await.unwrap().municipio,
        Some(JUIZ_DE_FORA)
    );
}

#[tokio::test]
async fn f24_r02_r03_r06_bases_publicas() {
    let Some((db, cfg)) = banco().await else {
        eprintln!("ENG_TEST_PG não definido; teste pulado");
        return;
    };
    ligar_portais().await;
    let fontes: Vec<String> = ["ibama_ctf", "inep_escolas", "cat"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let r = bases::importar(&db, &fontes, &["MG".into()], false, &Trabalho::default())
        .await
        .unwrap();
    assert!(
        r.contains("Atividades poluidoras (CTF do IBAMA): 1 registros"),
        "{r}"
    );
    assert!(
        r.contains("Escolas privadas (Censo Escolar): 1 registros"),
        "{r}"
    );
    assert!(
        r.contains("Acidentes de trabalho (CAT do INSS): 6 registros"),
        "{r}"
    );
    conferir_raio_x(&db).await;
    conferir_painel(&db).await;
    apagar(db, &cfg).await;
}
