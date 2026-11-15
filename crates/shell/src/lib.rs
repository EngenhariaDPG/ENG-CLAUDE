//! # eng-shell
//!
//! A janela do Eng (desde a 2.22, ADR 0025, só o Eng Comercial: o `Eng.exe` que o atalho abre, com o
//! painel do dia na primeira tela). Usa o frontend `app/dist`; o programa diz quais telas aparecem
//! (`app/src/lib/programas.ts`). Não carrega o núcleo: o comando `chamar` vai para o
//! Eng Servidor ([`eng_protocolo::Cliente`]), que é ligado aqui se ainda não estiver no ar.
//! Abrir de novo traz a janela já aberta para a frente (com a rota pedida, `eng:rota`).

use eng_protocolo::{Cliente, ErroApi};
use serde_json::Value;
use std::time::Duration;
use tauri::{Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

struct Estado {
    cliente: Cliente,
}

/// Porta única do frontend para o núcleo: `invoke('chamar', { cmd, args })`.
#[tauri::command]
async fn chamar(estado: State<'_, Estado>, cmd: String, args: Value) -> Result<Value, ErroApi> {
    estado.cliente.chamar(&cmd, &args).await
}

/// Escolher arquivos no computador (anexos dos documentos). Devolve os caminhos; o Eng
/// Servidor copia para o cofre (mesmo computador). Vazio = cancelou.
#[tauri::command]
async fn escolher_arquivos(janela: tauri::WebviewWindow) -> Result<Vec<String>, ErroApi> {
    use tauri_plugin_dialog::DialogExt;
    let app = janela.app_handle().clone();
    let escolhidos = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title("Escolha os arquivos")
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

/// Abre um arquivo (cópia do anexo preparada pelo servidor) no programa padrão do Windows.
#[tauri::command]
fn abrir_arquivo(app: tauri::AppHandle, caminho: String) -> Result<(), ErroApi> {
    use tauri_plugin_opener::OpenerExt;
    let ext = std::path::Path::new(&caminho)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    // o servidor já recusa guardar programas; aqui é a segunda trava
    if matches!(
        ext.as_str(),
        "exe" | "bat" | "cmd" | "com" | "msi" | "ps1" | "vbs" | "js" | "scr" | "lnk" | "hta"
    ) {
        return Err(ErroApi::novo(
            "validacao",
            "Este tipo de arquivo não é aberto pelo Eng",
        ));
    }
    app.opener()
        .open_path(&caminho, None::<&str>)
        .map_err(|e| ErroApi::novo("arquivo", format!("Não consegui abrir {caminho}: {e}")))
}

fn trazer_para_frente(app: &tauri::AppHandle) {
    if let Some(j) = app.get_webview_window("main") {
        let _ = j.unminimize();
        let _ = j.show();
        let _ = j.set_focus();
    }
}

/// Roda o programa `id` (um de [`eng_protocolo::PROGRAMAS`]).
pub fn rodar(id: &'static str, contexto: tauri::Context<tauri::Wry>) {
    let programa = eng_protocolo::programa(id).expect("programa registrado em eng-protocolo");
    let rota = eng_protocolo::rota_dos_argumentos(std::env::args());
    let script = format!(
        "window.__ENG_PROGRAMA__ = {}; window.__ENG_ROTA__ = {};",
        Value::from(id),
        rota.as_deref().map(Value::from).unwrap_or(Value::Null)
    );
    let cliente = Cliente::new();
    tauri::Builder::default()
        // um de cada programa: abrir de novo traz o que já está aberto (e leva a rota pedida)
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(r) = eng_protocolo::rota_dos_argumentos(&args) {
                let _ = app.emit_to("main", "eng:rota", r);
            }
            trazer_para_frente(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Estado {
            cliente: cliente.clone(),
        })
        .invoke_handler(tauri::generate_handler![
            chamar,
            escolher_arquivos,
            abrir_arquivo
        ])
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title(programa.nome)
                .inner_size(1366.0, 860.0)
                .min_inner_size(1024.0, 640.0)
                .center()
                .maximized(true)
                // 2.5: grafite já na abertura da janela (sem clarão branco antes da tela de abertura)
                .background_color(tauri::window::Color(0x1b, 0x1f, 0x24, 0xff))
                .initialization_script(&script)
                .build()?;
            // liga o servidor já, enquanto a janela carrega
            tauri::async_runtime::spawn(async move {
                if let Err(e) = cliente.garantir_servidor(Duration::from_secs(60)).await {
                    eprintln!("{e}");
                }
            });
            Ok(())
        })
        .run(contexto)
        .unwrap_or_else(|e| panic!("erro ao iniciar o {}: {e}", programa.nome));
}
