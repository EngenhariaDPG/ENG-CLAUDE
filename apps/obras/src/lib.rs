//! JF Obras — o programa avulso das obras do CNO (`JFObras.exe` no Windows, `JFObras.apk` no Android). A janela
//! mostra as telas de `app/dist-obras` (embutidas no programa) e os comandos rodam aqui mesmo, no `eng-obras`, sobre
//! um arquivo SQLite.
//!
//! - Windows: os dados ficam na pasta "JF Obras - dados", ao lado do programa (copiar a pasta junto leva tudo para
//!   outro computador). Se a pasta do programa não deixa gravar, os dados vão para `%LOCALAPPDATA%\JF Obras`.
//! - Android (17/12, pedido do Denys): os dados e a cópia do `cno.zip` ficam na pasta do aplicativo (apagar o
//!   aplicativo apaga os dados). O Google Maps da rota abre no aplicativo do Google Maps.
//!
//! A biblioteca é o que o Android carrega (`run`, pelo `mobile_entry_point`); o `main.rs` só chama `run` no Windows.

use eng_obras::comandos::{registro, Dados};
use eng_obras::validade;
use eng_plataforma::erro::{Erro, ErroApi};
#[cfg(desktop)]
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

/// A pasta de dados no computador: `ENG_OBRAS_DADOS`, a pasta ao lado do programa ou, sem permissão de gravar, a do
/// usuário. (No Android, a pasta vem do Tauri: ver `abrir_no_android`.)
#[cfg(desktop)]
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

/// Abre um endereço (o Google Maps da rota) no navegador do computador ou, no Android, no aplicativo que atende o
/// endereço (o Google Maps, quando está instalado).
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

/// Abre os dados no Android: a pasta do aplicativo (o Tauri sabe qual é) guarda o banco e, em `cno`, a cópia do
/// arquivo da Receita (o `eng-cno` procura a pasta em `ENG_CNO_DIR`; no Android não há `%LOCALAPPDATA%`).
#[cfg(mobile)]
fn abrir_no_android(app: &tauri::App) -> Option<Arc<Dados>> {
    let pasta = app.path().app_data_dir().ok()?;
    std::env::set_var("ENG_CNO_DIR", pasta.join("cno"));
    Dados::abrir(&pasta.join("dados")).ok().map(Arc::new)
}

/// Abre a janela das telas. No computador, maximizada; no Android, a tela inteira (o tamanho é o do celular).
fn abrir_janela(app: &tauri::App) -> tauri::Result<()> {
    let janela = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("obras.html".into()));
    #[cfg(desktop)]
    let janela = janela
        .title("JF Obras")
        .inner_size(1366.0, 860.0)
        .min_inner_size(1024.0, 640.0)
        .center()
        .maximized(true)
        .background_color(tauri::window::Color(0x1b, 0x1f, 0x24, 0xff));
    janela.build()?;
    let _ = app.get_webview_window("main");
    Ok(())
}

/// Liga o JF Obras: abre os dados, confere a validade (vencida: fecha sem mensagem) e abre a janela.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // no computador, os dados abrem antes da janela; sem a pasta de dados não há como conferir a validade: fecha
    // também sem mensagem
    #[cfg(desktop)]
    let dados = match Dados::abrir(&pasta_de_dados()) {
        Ok(d) => Arc::new(d),
        Err(_) => std::process::exit(0),
    };
    #[cfg(desktop)]
    conferir_validade(&dados);
    let construtor = tauri::Builder::default().plugin(tauri_plugin_opener::init());
    #[cfg(desktop)]
    let construtor = construtor.manage(dados);
    construtor
        .invoke_handler(tauri::generate_handler![chamar, abrir_link])
        .setup(|app| {
            // no Android, a pasta de dados só existe depois que o Tauri sobe: o mesmo caminho, aqui dentro
            #[cfg(mobile)]
            {
                let Some(dados) = abrir_no_android(app) else {
                    std::process::exit(0)
                };
                conferir_validade(&dados);
                app.manage(dados);
            }
            abrir_janela(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| panic!("erro ao iniciar o JF Obras: {e}"));
}
