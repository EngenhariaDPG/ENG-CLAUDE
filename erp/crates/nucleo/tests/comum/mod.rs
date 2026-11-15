//! O que os testes com PostgreSQL do ERP dividem: um banco novo por teste, apagado no fim.
//!
//! Usam a conexão de `ENG_TEST_PG` (ex.: `postgres:senha@127.0.0.1:5432`), como os do Comercial;
//! sem a variável, os testes pulam.

#![allow(dead_code)]

use eng_erp_nucleo::App;
use eng_sistema::config::ConfigConexao;
use sqlx::{ConnectOptions, Executor};
use std::sync::atomic::{AtomicU32, Ordering};

static CONTADOR: AtomicU32 = AtomicU32::new(0);

/// A conexão de teste com um banco novo (ou `None` sem `ENG_TEST_PG`).
pub fn conexao_de_teste() -> Option<ConfigConexao> {
    let url = std::env::var("ENG_TEST_PG").ok()?;
    let (cred, host) = url.split_once('@')?;
    let (usuario, senha) = cred.split_once(':').unwrap_or((cred, ""));
    let (host, porta) = host.split_once(':').unwrap_or((host, "5432"));
    let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
    Some(ConfigConexao {
        host: host.into(),
        porta: porta.parse().ok()?,
        usuario: usuario.into(),
        senha: senha.into(),
        banco: format!("eng_erp_teste_{}_{n}", std::process::id()),
    })
}

/// Apaga o banco de teste.
pub async fn apagar_banco(cfg: &ConfigConexao) {
    if let Ok(opts) = cfg
        .url_manutencao()
        .parse::<sqlx::postgres::PgConnectOptions>()
    {
        if let Ok(mut c) = opts.connect().await {
            let sql = format!("DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)", cfg.banco);
            c.execute(sql.as_str()).await.ok();
        }
    }
}

/// Um banco novo com as migrações do ERP e o `App` sobre ele (ou `None` sem `ENG_TEST_PG`).
pub async fn app_de_teste() -> Option<(App, eng_sistema::db::Db, ConfigConexao)> {
    eng_erp_nucleo::usar_identidade_do_erp();
    // o Eng CRM "deste computador" não entra nos testes (o ERP ligaria sozinho a ele)
    if std::env::var_os("ENG_CRM_CONFIG").is_none() {
        std::env::set_var("ENG_CRM_CONFIG", "/nao/existe/eng.toml");
    }
    let Some(cfg) = conexao_de_teste() else {
        eprintln!("ENG_TEST_PG não definido; teste pulado");
        return None;
    };
    let db = eng_erp_nucleo::banco::conectar(&cfg)
        .await
        .expect("conectar");
    Some((App::com_db(db.clone()).await, db, cfg))
}
