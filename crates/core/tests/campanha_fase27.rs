//! Teste da fase 27 no Eng CRM com PostgreSQL de verdade (`ENG_TEST_PG`, um banco novo apagado no fim; sem a
//! variável, pula): as bases importadas na fila das campanhas (o Raio-X do lead cruza o CNPJ com a PGFN e o SIF,
//! F27-R01), o público pelas bases (está e não está na base, F27-R06) e o erro da última importação (F27-R05).
//! Dados fictícios.

use eng_core::config::{Config, ConfigConexao};
use eng_core::db::{self, Db};
use eng_prospeccao::campanha::{lista_base, Filtros};
use eng_prospeccao::dossie::bases::{self, repositorio::Bases};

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
        banco: format!("eng_teste_f27_{}", std::process::id()),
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

/// Três empresas de MG: a construtora (na PGFN e no SIF), a metalúrgica (com licença da Semad) e a padaria (em
/// nenhuma base). Uma campanha com a construtora como lead.
async fn dados(db: &Db) -> i64 {
    sql(db, &[
        "INSERT INTO receita_importacao (uf, mes, estabelecimentos) VALUES ('MG', '2026-11', 3)",
        "INSERT INTO receita_empresa (cnpj_basico, razao_social, natureza_juridica, capital_social, porte) VALUES \
         (11222333, 'CONSTRUTORA EXEMPLO LTDA', 2062, 500000, '05'), \
         (22333444, 'METALURGICA EXEMPLO LTDA', 2062, 90000, '03'), \
         (33444555, 'PADARIA EXEMPLO LTDA', 2062, 10000, '01')",
        "INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, matriz, cnae_principal, uf, municipio) VALUES \
         ('11222333000181', 11222333, true, 4120400, 'MG', 4733), \
         ('22333444000172', 22333444, true, 2511000, 'MG', 4733), \
         ('33444555000163', 33444555, true, 1091101, 'MG', 4733)",
        "INSERT INTO pgfn_divida (cnpj, sistema, inscricoes, valor, ajuizadas) VALUES ('11222333000181', 'fgts', 2, 85000, 1)",
        "INSERT INTO sif_estabelecimento (numero_sif, cnpj, razao_social, uf) VALUES (4321, '11222333000181', 'CONSTRUTORA EXEMPLO', 'MG')",
        "INSERT INTO semad_licenca (solicitacao, codigo_atividade, cnpj_prefixo, nome, municipio) \
         VALUES ('S-1', 'B-05-01-0', '22333444000172', 'METALURGICA EXEMPLO', 'JUIZ DE FORA')",
        "INSERT INTO base_publica (fonte, referencia, registros) VALUES ('pgfn', 'teste', 1), ('sif', 'teste', 1), ('semad', 'teste', 1)",
        "INSERT INTO campanha (codigo, nome, status, filtros, canais) VALUES ('CP-TESTE', 'Teste', 'ativa', '{}', '[]')",
        "INSERT INTO campanha_lead (campanha_id, cnpj, razao_social, etapa, cnae, cidade, uf) \
         SELECT id, '11222333000181', 'CONSTRUTORA EXEMPLO LTDA', 'novo', 4120400, 'Juiz de Fora', 'MG' FROM campanha",
    ])
    .await;
    sqlx::query_scalar("SELECT id FROM campanha_lead").fetch_one(db).await.unwrap()
}

/// [F27-R01] O Raio-X do lead (o da fila) traz a dívida da PGFN e o SIF, com as consultas gravadas.
async fn f27_r01_raio_x_do_lead(db: &Db, lead: i64) {
    let rx = eng_prospeccao::raio_x::gerar_lead(db, &Config::default(), &eng_sistema::ia::Ia::new(), lead, None, false)
        .await
        .unwrap();
    let fontes: Vec<&str> = rx.evidencias.iter().map(|e| e.fonte.as_str()).collect();
    assert!(fontes.contains(&"pgfn"), "sem a PGFN: {fontes:?}");
    assert!(fontes.contains(&"sif"), "sem o SIF: {fontes:?}");
    let consulta = |f: &str| rx.consultas.iter().find(|c| c.fonte == f).map(|c| c.situacao.clone());
    assert_eq!(consulta("pgfn").as_deref(), Some("ok"));
    assert_eq!(consulta("semad").as_deref(), Some("nada"));
    // gravado: o relatório de funcionamento passa a ver o uso das bases na fila
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM raio_x r, jsonb_array_elements(r.dados->'consultas') c WHERE r.lead_id = $1",
    )
    .bind(lead)
    .fetch_one(db)
    .await
    .unwrap();
    assert!(n >= 10, "as consultas das bases ficam gravadas no Raio-X do lead: {n}");
}

/// Os CNPJs da lista da Base da Receita com os filtros (o mesmo SQL do público da campanha).
async fn lista(db: &Db, bases: &[&str], fora: &[&str]) -> Vec<String> {
    let f = Filtros {
        ufs: vec!["MG".into()],
        bases: bases.iter().map(|b| b.to_string()).collect(),
        fora_das_bases: fora.iter().map(|b| b.to_string()).collect(),
        excluir_clientes: false,
        excluir_outras_campanhas: false,
        manter_punidas: true,
        ..Default::default()
    };
    let mut v: Vec<String> = lista_base::listar(db, f, None, 1)
        .await
        .unwrap()
        .empresas
        .into_iter()
        .map(|e| e.cnpj)
        .collect();
    v.sort();
    v
}

/// [F27-R06] Está na base (qualquer uma) e não está na base (nenhuma).
async fn f27_r06_publico_pelas_bases(db: &Db) {
    assert_eq!(lista(db, &["pgfn"], &[]).await, ["11222333000181"]);
    assert_eq!(lista(db, &["semad"], &[]).await, ["22333444000172"]);
    assert_eq!(lista(db, &["pgfn", "semad"], &[]).await, ["11222333000181", "22333444000172"]);
    assert_eq!(lista(db, &[], &["pgfn"]).await, ["22333444000172", "33444555000163"]);
    assert_eq!(lista(db, &["semad"], &["pgfn"]).await, ["22333444000172"]);
    // a mesma base nos dois lados é recusada
    let f = Filtros {
        ufs: vec!["MG".into()],
        bases: vec!["pgfn".into()],
        fora_das_bases: vec!["pgfn".into()],
        ..Default::default()
    };
    assert!(lista_base::listar(db, f, None, 1).await.is_err());
}

/// [F27-R05] A falha da importação fica anotada; a importação que dá certo apaga a falha.
async fn f27_r05_falha_da_importacao(db: &Db) {
    Bases::anotar_falha(db, "cat", "O portal do INSS respondeu 503").await.unwrap();
    let s = bases::situacao(db).await.unwrap();
    let cat = s.iter().find(|b| b.fonte == "cat").unwrap();
    assert_eq!(cat.falha.as_deref(), Some("O portal do INSS respondeu 503"));
    assert!(cat.importado_em.is_none());
    let (itens, _) = eng_core::relatorio::bases::itens_das_bases(db).await.unwrap();
    let item = itens.iter().find(|i| i.nome.starts_with("Acidentes de trabalho")).unwrap();
    assert_eq!(item.estado, "falha");
    assert!(item.detalhe.contains("respondeu 503"), "{}", item.detalhe);
    Bases::apagar_falha(db, "cat").await.unwrap();
    assert!(bases::situacao(db).await.unwrap().iter().all(|b| b.falha.is_none()));
}

#[tokio::test]
async fn f27_bases_nas_campanhas() {
    let Some((db, cfg)) = banco().await else {
        eprintln!("ENG_TEST_PG não definido; teste pulado");
        return;
    };
    let lead = dados(&db).await;
    f27_r01_raio_x_do_lead(&db, lead).await;
    f27_r06_publico_pelas_bases(&db).await;
    f27_r05_falha_da_importacao(&db).await;
    apagar(db, &cfg).await;
}
