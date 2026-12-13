//! Teste do filtro de condomínios da campanha (fase 23, F23-R07), com PostgreSQL de verdade (`ENG_TEST_PG`, um banco
//! novo apagado no fim; sem a variável, pula):
//!   [F23-R07] "só condomínios edilícios" acha a natureza jurídica 308-5, dispensa o setor e soma com os outros
//!            filtros; sem ele, a campanha continua pedindo o setor.
//! Dados fictícios.

use eng_core::config::ConfigConexao;
use eng_core::db::{self, Db};
use eng_prospeccao::campanha::filtros::{Filtros, CONDOMINIO_EDILICIO};
use eng_prospeccao::campanha::repositorio::PublicoDaReceita;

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
        banco: format!("eng_teste_f23_{}", std::process::id()),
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

/// Três condomínios (um em outra UF) e uma construtora na base da Receita.
async fn empresas(db: &Db) {
    let l = [
        ("11000111000101", CONDOMINIO_EDILICIO, "MG", 8112500),
        ("11000222000102", CONDOMINIO_EDILICIO, "MG", 6810202),
        ("11000333000103", CONDOMINIO_EDILICIO, "RJ", 8112500),
        ("11000444000104", 2062, "MG", 4120400),
    ];
    for (i, (cnpj, natureza, uf, cnae)) in l.iter().enumerate() {
        let basico: i32 = cnpj[..8].parse().unwrap();
        sqlx::query("INSERT INTO receita_empresa (cnpj_basico, razao_social, natureza_juridica) VALUES ($1, $2, $3)")
            .bind(basico)
            .bind(format!("CONDOMINIO EXEMPLO {i}"))
            .bind(natureza)
            .execute(db)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, cnae_principal, uf, municipio) VALUES ($1, $2, $3, $4, 4733)",
        )
        .bind(cnpj)
        .bind(basico)
        .bind(cnae)
        .bind(uf)
        .execute(db)
        .await
        .unwrap();
    }
}

#[tokio::test]
async fn f23_r07_so_condominios() {
    let Some((db, cfg)) = banco().await else {
        eprintln!("ENG_TEST_PG não definido; teste pulado");
        return;
    };
    empresas(&db).await;
    let base = Filtros {
        ufs: vec!["MG".into()],
        excluir_clientes: false,
        excluir_outras_campanhas: false,
        ..Default::default()
    };
    // sem setor e sem "só condomínios", a campanha pede o setor
    assert!(base.clone().preparar(&db, true).await.is_err());
    // só condomínios: dispensa o setor e acha os dois de MG, com CNAEs diferentes
    let f = Filtros {
        so_condominios: true,
        ..base.clone()
    }
    .preparar(&db, true)
    .await
    .unwrap();
    assert_eq!(PublicoDaReceita::contar(&db, &f).await.unwrap().0, 2);
    // soma com o CNAE: só o condomínio com a atividade de condomínio predial
    let f = Filtros {
        so_condominios: true,
        cnaes: vec![8112500],
        ..base
    }
    .preparar(&db, false)
    .await
    .unwrap();
    assert_eq!(PublicoDaReceita::contar(&db, &f).await.unwrap().0, 1);
    apagar(db, &cfg).await;
}
