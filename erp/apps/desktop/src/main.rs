//! EngERP.exe — o **Eng ERP** (ADR 0040): a janela com as telas (`app/dist-erp`) e o núcleo do ERP
//! no mesmo processo. Ao abrir, liga o PostgreSQL embutido do ERP; ao fechar, desliga com calma.
//!
//! Diferente do Eng Comercial, não há servidor à parte: as telas chamam o comando Tauri `chamar`,
//! que vai direto para [`eng_erp_nucleo::App::chamar`]. Abrir de novo traz a janela aberta para a
//! frente (um ERP por computador, porque o banco é um só).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eng_erp_nucleo::App;
use eng_protocolo::ErroApi;
use serde_json::Value;
use std::sync::Arc;
use tauri::{Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder};

/// A porta única das telas para o núcleo: `invoke('chamar', { cmd, args })`.
#[tauri::command]
async fn chamar(app: State<'_, Arc<App>>, cmd: String, args: Value) -> Result<Value, ErroApi> {
    app.chamar(&cmd, args).await.map_err(|e| ErroApi::from(&e))
}

/// Escolher arquivos no computador (1.2.1): a janela do Windows para anexar documentos (ART, laudo,
/// DWG…). Devolve os caminhos; o núcleo, no mesmo processo, copia o arquivo para o cofre. Vazio =
/// cancelou. É o mesmo comando do Eng CRM (`eng-shell`), que faltava registrar no ERP: sem ele o
/// botão "Escolher arquivo…" não fazia nada.
#[tauri::command]
async fn escolher_arquivos(janela: tauri::WebviewWindow) -> Result<Vec<String>, ErroApi> {
    use tauri_plugin_dialog::DialogExt;
    let app = janela.app_handle().clone();
    let escolhidos = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title("Escolha o arquivo")
            .set_parent(&janela)
            .blocking_pick_files()
    })
    .await
    .map_err(|e| ErroApi::novo("arquivo", e.to_string()))?;
    Ok(escolhidos
        .unwrap_or_default()
        .into_iter()
        .filter_map(|f| f.into_path().ok())
        .map(|p| p.display().to_string())
        .collect())
}

/// Log em arquivo: `%APPDATA%\eng-erp\logs\erp-AAAAMMDD.log`.
fn iniciar_log() {
    let pasta = eng_protocolo::pasta_config().join("logs");
    if std::fs::create_dir_all(&pasta).is_err() {
        return;
    }
    let nome = format!("erp-{}.log", chrono::Local::now().format("%Y%m%d"));
    if let Ok(f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(pasta.join(nome))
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

fn trazer_para_frente(app: &tauri::AppHandle) {
    if let Some(j) = app.get_webview_window("main") {
        let _ = j.unminimize();
        let _ = j.show();
        let _ = j.set_focus();
    }
}

fn main() {
    // antes de tudo: as pastas, as portas e o banco do ERP (não os do Comercial)
    eng_erp_nucleo::usar_identidade_do_erp();
    if std::env::args().any(|a| a == "--version") {
        println!("Eng ERP {}", eng_erp_nucleo::VERSAO);
        return;
    }
    iniciar_log();
    // o runtime do Tauri com pilha maior (comandos chamam comandos)
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(8 * 1024 * 1024)
        .build()
        .expect("runtime do tokio");
    tauri::async_runtime::set(rt.handle().clone());

    let nucleo = Arc::new(App::new());
    let partida = nucleo.clone();
    let tauri_app = tauri::Builder::default()
        // um só aberto: abrir de novo traz o que já está aberto, com a rota pedida (1.6, F5-R07:
        // o "Abrir no Eng ERP" do Eng CRM manda `--rota=/clientes/do-crm/12`)
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(r) = eng_protocolo::rota_dos_argumentos(&args) {
                let _ = app.emit_to("main", "eng:rota", r);
            }
            trazer_para_frente(app)
        }))
        .plugin(tauri_plugin_opener::init())
        // a janela de escolher arquivos (anexar documentos)
        .plugin(tauri_plugin_dialog::init())
        .manage(nucleo.clone())
        .invoke_handler(tauri::generate_handler![chamar, escolher_arquivos])
        .setup(move |app| {
            // a rota pedida na linha de comando abre direto (o atalho do Eng CRM)
            let rota = eng_protocolo::rota_dos_argumentos(std::env::args());
            let script = format!(
                "window.__ENG_ROTA__ = {};",
                rota.as_deref().map(Value::from).unwrap_or(Value::Null)
            );
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("erp.html".into()))
                .initialization_script(&script)
                .title("Eng ERP")
                .inner_size(1366.0, 860.0)
                .min_inner_size(1024.0, 640.0)
                .center()
                .maximized(true)
                // o grafite do ERP já na abertura (sem clarão branco)
                .background_color(tauri::window::Color(0x1a, 0x1c, 0x25, 0xff))
                .build()?;
            // liga o banco enquanto a janela carrega; as telas mostram a abertura até ficar pronto
            tauri::async_runtime::spawn(async move {
                App::ligar_tarefas(&partida);
                partida.iniciar().await;
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .unwrap_or_else(|e| panic!("erro ao iniciar o Eng ERP: {e}"));
    tauri_app.run(move |_, evento| {
        if let RunEvent::Exit = evento {
            // fecha o banco com calma antes de sair
            tauri::async_runtime::block_on(nucleo.encerrar());
        }
    });
}
