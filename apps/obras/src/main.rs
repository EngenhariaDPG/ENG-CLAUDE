//! JF Obras — o programa avulso das obras do CNO (`JFObras.exe`): abre direto, sem instalador. A janela mostra as
//! telas de `app/dist-obras` (embutidas no executável) e os comandos rodam aqui mesmo, no `eng-obras`, sobre um
//! arquivo SQLite. Os dados ficam na pasta "JF Obras - dados", ao lado do programa (copiar a pasta junto leva tudo
//! para outro computador). Se a pasta do programa não deixa gravar, os dados vão para `%LOCALAPPDATA%\JF Obras`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eng_obras::comandos::{registro, Dados};
use eng_obras::validade;
use eng_plataforma::erro::{Erro, ErroApi};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

/// A pasta de dados: `ENG_OBRAS_DADOS`, a pasta ao lado do programa ou, sem permissão de gravar, a do usuário.
fn pasta_de_dados() -> PathBuf {
    if let Some(p) = std::env::var_os("ENG_OBRAS_DADOS") {
        return PathBuf::from(p);
    }
    let pasta_exe = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.to_path_buf()));
    let ao_lado = pasta_exe.as_ref().map(|p| p.join("JF Obras - dados"));
    // o programa se chamava "Eng Obras" na primeira entrega (17/12): a pasta de dados antiga ganha o nome novo
    if let (Some(dir), Some(nova)) = (&pasta_exe, &ao_lado) {
        let antiga = dir.join("Eng Obras - dados");
        if antiga.is_dir() && !nova.exists() {
            let _ = std::fs::rename(&antiga, nova);
        }
    }
    if let Some(p) = ao_lado {
        let teste = p.join(".gravavel");
        if std::fs::create_dir_all(&p).is_ok() && std::fs::write(&teste, b"ok").is_ok() {
            let _ = std::fs::remove_file(teste);
            return p;
        }
    }
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("JF Obras")
}

/// O comando das telas: `chamar(cmd, args)` vai para o registro do `eng-obras` (o mesmo nome do Eng).
#[tauri::command]
async fn chamar(
    dados: tauri::State<'_, Arc<Dados>>,
    cmd: String,
    args: serde_json::Value,
) -> Result<serde_json::Value, ErroApi> {
    let d = dados.inner().clone();
    let futuro = registro()
        .chamar(&d, &cmd, args)
        .ok_or_else(|| ErroApi::from(Erro::Regra(format!("Comando desconhecido: {cmd}"))))?;
    futuro.await.map_err(ErroApi::from)
}

/// Abre um endereço (o Google Maps da rota) no navegador do computador.
#[tauri::command]
fn abrir_link(app: tauri::AppHandle, url: String) -> Result<(), ErroApi> {
    if !url.starts_with("https://") {
        return Err(ErroApi::from(Erro::Regra("Só endereços https".into())));
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| ErroApi::from(Erro::Regra(format!("Não consegui abrir o navegador: {e}"))))
}

/// Quando esta cópia foi compilada e até quando vale (segundos desde 1970; ver `apps/obras/build.rs`).
const COMPILADO: u64 = validade::segundos(env!("JF_OBRAS_COMPILADO"));
const ATE: u64 = validade::segundos(env!("JF_OBRAS_ATE"));

/// Confere a validade antes de abrir a janela. Vencida: fecha sem mensagem (os dados ficam como estão). Dentro do
/// prazo: guarda o maior horário em que abriu, para atrasar o relógio não adiantar.
fn conferir_validade(d: &Dados) {
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|t| t.as_secs())
        .unwrap_or(0);
    let visto = d
        .banco
        .parametro(validade::CHAVE_VISTO)
        .ok()
        .flatten()
        .and_then(|v| v.parse::<u64>().ok());
    if validade::vencido(agora, COMPILADO, ATE, visto) {
        std::process::exit(0);
    }
    let maior = visto.map_or(agora, |v| v.max(agora));
    let _ = d
        .banco
        .guardar_parametro(validade::CHAVE_VISTO, &maior.to_string());
}

fn main() {
    let dados = match Dados::abrir(&pasta_de_dados()) {
        Ok(d) => Arc::new(d),
        // sem a pasta de dados não há como conferir a validade: fecha também sem mensagem
        Err(_) => std::process::exit(0),
    };
    conferir_validade(&dados);
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(dados)
        .invoke_handler(tauri::generate_handler![chamar, abrir_link])
        .setup(|app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("obras.html".into()))
                .title("JF Obras")
                .inner_size(1366.0, 860.0)
                .min_inner_size(1024.0, 640.0)
                .center()
                .maximized(true)
                .background_color(tauri::window::Color(0x1b, 0x1f, 0x24, 0xff))
                .build()?;
            let _ = app.get_webview_window("main");
            Ok(())
        })
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| panic!("erro ao iniciar o JF Obras: {e}"));
}
