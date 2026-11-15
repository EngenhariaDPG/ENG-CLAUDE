//! O banco do complemento: a conexão (só o schema `financeiro` no `search_path`) e as migrações
//! próprias, com a tabela de controle `financeiro.migracao` (ADR 0041, item 5). O schema já existe:
//! quem cria é o ERP, com o usuário do complemento como dono.

use crate::repositorio::migracoes::Migracoes;
use eng_plataforma::banco::Db;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::config::ConfigConexao;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{ConnectOptions, Executor};
use std::str::FromStr;
use std::time::Duration;

/// As migrações do complemento, em ordem: (versão, nome, SQL).
pub const MIGRACOES: &[(i32, &str, &str)] = &[
    (
        1,
        "financeiro",
        include_str!("../migrations/0001_financeiro.sql"),
    ),
    (
        2,
        "fiscal_conciliacao",
        include_str!("../migrations/0002_fiscal_conciliacao.sql"),
    ),
    (
        3,
        "projetos",
        include_str!("../migrations/0003_projetos.sql"),
    ),
];

/// Conecta (fuso local, `search_path = financeiro`) e aplica as migrações que faltam.
pub async fn conectar(cfg: &ConfigConexao) -> Resultado<Db> {
    let opts = PgConnectOptions::from_str(&cfg.url())
        .map_err(|e| Erro::Parametros(e.to_string()))?
        .application_name("eng_erp_financeiro")
        .disable_statement_logging();
    let fuso = eng_plataforma::tempo::fuso_local();
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .acquire_timeout(Duration::from_secs(8))
        .after_connect(move |conn, _| {
            let fuso = format!("SET TIME ZONE INTERVAL '{fuso}' HOUR TO MINUTE");
            Box::pin(async move {
                conn.execute(fuso.as_str()).await?;
                conn.execute("SET search_path = financeiro").await?;
                Ok(())
            })
        })
        .connect_with(opts)
        .await
        .map_err(Erro::Banco)?;
    migrar(&pool).await?;
    Ok(pool)
}

/// Aplica as migrações que ainda não estão em `migracao`, cada uma na sua transação.
pub async fn migrar(db: &Db) -> Resultado<()> {
    Migracoes::preparar(db).await?;
    let feitas = Migracoes::feitas(db).await?;
    for (versao, nome, sql) in MIGRACOES {
        if feitas.contains(versao) {
            continue;
        }
        let mut tx = db.begin().await?;
        Migracoes::aplicar(&mut tx, *versao, nome, sql).await?;
        tx.commit().await?;
        tracing::info!("financeiro: migração {versao} ({nome}) aplicada");
    }
    Ok(())
}
