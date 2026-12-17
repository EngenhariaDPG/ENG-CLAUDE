//! Teste da fase 25 no Eng CRM com PostgreSQL de verdade (`ENG_TEST_PG`, um banco novo apagado no fim; sem a
//! variável, pula): os filtros novos da base da Receita (F25-R02), as faixas de capital social e a lista da base
//! com a ordem, a página e o CSV (F25-R03). Dados fictícios.

use eng_core::config::ConfigConexao;
use eng_core::db::{self, Db};
use eng_plataforma::faixas::faixa;
use eng_prospeccao::campanha::{self, lista_base, Filtros};
use eng_prospeccao::comandos::campanhas;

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
        banco: format!("eng_teste_f25_{}", std::process::id()),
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

/// Cinco empresas em Juiz de Fora (MG): a construtora grande tem duas filiais.
async fn receita(db: &Db) {
    // (raiz, razão social, natureza, capital, porte, abertura, bairro, cep, estabelecimentos)
    let empresas = [
        (
            11222333,
            "CONSTRUTORA EXEMPLO LTDA",
            2062,
            5_000_000,
            "05",
            "2001-05-10",
            "Centro",
            "36010000",
            3,
        ),
        (
            22333444,
            "METALURGICA EXEMPLO SA",
            2054,
            800_000,
            "05",
            "2015-03-01",
            "Benfica",
            "36090000",
            1,
        ),
        (
            33444555,
            "JOSE EXEMPLO",
            2135,
            10_000,
            "01",
            "2024-01-15",
            "Centro",
            "36015000",
            1,
        ),
        (
            44555666,
            "CONDOMINIO EDIFICIO EXEMPLO",
            3085,
            0,
            "05",
            "1998-07-01",
            "São Mateus",
            "36025000",
            1,
        ),
        (
            55666777,
            "COOPERATIVA EXEMPLO",
            2143,
            60_000,
            "03",
            "2010-09-09",
            "Benfica",
            "36090500",
            1,
        ),
    ];
    for (raiz, nome, natureza, capital, porte, abertura, bairro, cep, n) in empresas {
        sqlx::query("INSERT INTO receita_empresa (cnpj_basico, razao_social, natureza_juridica, capital_social, porte) VALUES ($1, $2, $3, $4, $5)")
            .bind(raiz).bind(nome).bind(natureza).bind(rust_decimal::Decimal::from(capital)).bind(porte)
            .execute(db).await.unwrap();
        for k in 1..=n {
            let cnpj = format!("{raiz:08}{k:04}00");
            sqlx::query(
                "INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, matriz, data_inicio, cnae_principal, bairro, cep, uf, \
                 municipio, telefone1) VALUES ($1, $2, $3, $4::date, 4120400, $5, $6, 'MG', 4733, '3232150000')",
            )
            .bind(cnpj).bind(raiz).bind(k == 1).bind(abertura).bind(bairro).bind(cep)
            .execute(db).await.unwrap();
        }
    }
}

/// Os filtros com as UFs e o resto padrão (sem setor: a lista da base não exige).
fn mg() -> Filtros {
    Filtros {
        ufs: vec!["MG".into()],
        excluir_clientes: false,
        excluir_outras_campanhas: false,
        ..Default::default()
    }
}

/// Os CNPJs (só a raiz) de uma página.
async fn raizes(db: &Db, f: Filtros, ordem: Option<&str>) -> Vec<String> {
    let l = lista_base::listar(db, f, ordem, 1).await.unwrap();
    l.empresas
        .into_iter()
        .map(|e| e.cnpj[..8].to_string())
        .collect()
}

/// [F25-R02] capital máximo, estabelecimentos, natureza jurídica, bairro e CEP.
async fn f25_r02_filtros(db: &Db) {
    let capital = Filtros {
        capital_min: Some(50_000.into()),
        capital_max: Some(1_000_000.into()),
        ..mg()
    };
    assert_eq!(
        raizes(db, capital, Some("capital_maior")).await,
        ["22333444", "55666777"]
    );
    let filiais = Filtros {
        estabelecimentos_min: Some(2),
        so_matriz: true,
        ..mg()
    };
    assert_eq!(raizes(db, filiais, None).await, ["11222333"]);
    let natureza = Filtros {
        naturezas: vec!["sa".into(), "cooperativa".into()],
        ..mg()
    };
    assert_eq!(
        raizes(db, natureza, Some("nome")).await,
        ["55666777", "22333444"]
    );
    let bairro = Filtros {
        bairros: Some("benfica, são mateus".into()),
        ..mg()
    };
    assert_eq!(raizes(db, bairro, None).await.len(), 3);
    let cep = Filtros {
        cep_prefixo: Some("36-01".into()),
        ..mg()
    };
    assert_eq!(
        raizes(db, cep, Some("mais_antiga")).await,
        ["11222333", "11222333", "11222333", "33444555"]
    );
    // máximo menor que o mínimo é recusado
    let errado = Filtros {
        estabelecimentos_min: Some(5),
        estabelecimentos_max: Some(2),
        ..mg()
    };
    assert!(lista_base::listar(db, errado, None, 1).await.is_err());
    // a campanha (com setor) usa os mesmos filtros na contagem
    let c = campanha::contar(
        db,
        Filtros {
            cnaes: vec![4120400],
            naturezas: vec!["individual".into()],
            ..mg()
        },
    )
    .await
    .unwrap();
    assert_eq!(c.total, 1);
}

/// [F25-R02] as faixas de capital: as padrão, as guardadas e a recusa dos limites fora de ordem.
async fn f25_r02_faixas_de_capital(db: &Db) {
    assert_eq!(
        campanhas::faixas_capital(db).await.unwrap(),
        lista_base::faixas_capital_padrao()
    );
    let novas = vec![faixa("Até 50 mil", Some(50_000.0)), faixa("Acima", None)];
    campanhas::salvar_faixas_capital(db, novas.clone())
        .await
        .unwrap();
    assert_eq!(campanhas::faixas_capital(db).await.unwrap(), novas);
    let erradas = vec![
        faixa("A", Some(10.0)),
        faixa("B", Some(5.0)),
        faixa("C", None),
    ];
    assert!(campanhas::salvar_faixas_capital(db, erradas).await.is_err());
}

/// [F25-R03] a lista: total, ordem, estabelecimentos e o CSV.
async fn f25_r03_lista_e_csv(db: &Db) {
    let l = lista_base::listar(db, mg(), Some("estabelecimentos"), 1)
        .await
        .unwrap();
    assert_eq!((l.total, l.empresas.len(), l.por_pagina), (7, 7, 100));
    assert_eq!(
        (l.empresas[0].estabelecimentos, l.empresas[0].capital),
        (3, Some(5_000_000.0))
    );
    assert!(
        lista_base::listar(db, mg(), None, 2)
            .await
            .unwrap()
            .empresas
            .is_empty(),
        "a página 2 está vazia"
    );
    let (csv, linhas) = lista_base::exportar_csv(db, mg(), Some("nome"))
        .await
        .unwrap();
    let texto = String::from_utf8(csv).unwrap();
    assert_eq!(linhas, 7);
    assert!(
        texto.starts_with('\u{feff}') && texto.contains("CNPJ;Razão social;"),
        "{texto}"
    );
    assert!(
        texto.contains("Construtora Exemplo Ltda") || texto.contains("CONSTRUTORA"),
        "{texto}"
    );
    // sem UF, a lista é recusada
    assert!(lista_base::listar(db, Filtros::default(), None, 1)
        .await
        .is_err());
}

#[tokio::test]
async fn f25_r02_r03_base_da_receita() {
    let Some((db, cfg)) = banco().await else {
        eprintln!("ENG_TEST_PG não definido; teste pulado");
        return;
    };
    receita(&db).await;
    f25_r02_filtros(&db).await;
    f25_r02_faixas_de_capital(&db).await;
    f25_r03_lista_e_csv(&db).await;
    apagar(db, &cfg).await;
}
