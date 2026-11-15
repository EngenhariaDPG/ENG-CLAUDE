//! EngServidor.exe — o Eng Servidor (ADR 0012). Roda em segundo plano, sem janela:
//! liga o PostgreSQL, faz as tarefas de fundo e atende os programas da suíte.
//! Começa no logon do Windows e, se não estiver no ar, os programas o ligam.
//!
//! `EngServidor --parar` pede ao servidor que está rodando para desligar (instalador e
//! desinstalador usam antes de trocar os arquivos).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Duration;

/// Log em arquivo: %APPDATA%\eng\logs\servidor-AAAAMMDD.log
fn iniciar_log() {
    let pasta = eng_protocolo::pasta_config().join("logs");
    if std::fs::create_dir_all(&pasta).is_err() {
        return;
    }
    let arquivo = pasta.join(format!(
        "servidor-{}.log",
        chrono::Local::now().format("%Y%m%d")
    ));
    if let Ok(f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(arquivo)
    {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::try_from_env("ENG_LOG")
                    .unwrap_or_else(|_| "info,sqlx=warn".into()),
            )
            .with_ansi(false)
            .with_writer(std::sync::Mutex::new(f))
            .try_init();
    }
}

// Pilha maior nas threads do tokio: o despacho de comandos é um futuro grande, e o Prumo e o Eng
// Fluxos chamam comandos de dentro de comandos.
fn main() {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(8 * 1024 * 1024)
        .build()
        .expect("runtime do tokio")
        .block_on(principal());
}

async fn principal() {
    iniciar_log();
    if std::env::args().any(|a| a == "--parar") {
        let ok = eng_protocolo::Cliente::new()
            .parar(Duration::from_secs(60))
            .await;
        std::process::exit(if ok { 0 } else { 1 });
    }
    match eng_servidor::rodar().await {
        Ok(_) => {}
        Err(e) => {
            tracing::error!("Eng Servidor: {e:#}");
            std::process::exit(1);
        }
    }
}
