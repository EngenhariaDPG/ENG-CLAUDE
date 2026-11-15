//! `eng serve`: o app no navegador. Serve o frontend embutido e expõe
//! POST /api/<comando> → `App::chamar`. Escuta só em 127.0.0.1.
//! Não use junto com o Eng Servidor: os dois rodariam as tarefas de fundo.

use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use eng_core::api::App;
use rust_embed::Embed;
use std::sync::Arc;

#[derive(Embed)]
#[folder = "../../app/dist/"]
struct Frontend;

async fn estatico(uri: Uri) -> Response {
    let caminho = uri.path().trim_start_matches('/');
    let caminho = if caminho.is_empty() {
        "index.html"
    } else {
        caminho
    };
    match Frontend::get(caminho).or_else(|| Frontend::get("index.html")) {
        Some(arq) => {
            let nome = if Frontend::get(caminho).is_some() {
                caminho
            } else {
                "index.html"
            };
            let mime = mime_guess::from_path(nome).first_or_octet_stream();
            let cache = if nome.starts_with("assets/") {
                "public, max-age=31536000, immutable"
            } else {
                "no-cache"
            };
            (
                [
                    (header::CONTENT_TYPE, mime.as_ref().to_string()),
                    (header::CACHE_CONTROL, cache.to_string()),
                ],
                arq.data.into_owned(),
            )
                .into_response()
        }
        None => (
            StatusCode::NOT_FOUND,
            "Frontend não embutido: rode `pnpm build` em app/ e recompile.",
        )
            .into_response(),
    }
}

/// `eng serve`: o Eng no navegador (API local e as telas)
pub async fn servir(app: Arc<App>, porta: u16, abrir: bool) -> anyhow::Result<()> {
    // as tarefas de fundo (fila, correio, radar, supervisor, vigia do banco) também rodam no `eng serve`
    eng_core::api::App::ligar_tarefas(&app);
    eng_servidor::integracao::vigiar(app.clone());
    // mesma API do Eng Servidor, sem token (só o navegador desta máquina, em 127.0.0.1)
    let rotas =
        eng_servidor::rotas(app, None, Arc::new(tokio::sync::Notify::new())).fallback(estatico);
    let endereco = format!("127.0.0.1:{porta}");
    let ouvinte = tokio::net::TcpListener::bind(&endereco)
        .await
        .map_err(|e| anyhow::anyhow!("não consegui abrir {endereco}: {e}"))?;
    let url = format!("http://{endereco}");
    println!("Eng rodando em {url}  (Ctrl+C para sair)");
    if abrir {
        abrir_navegador(&url);
    }
    axum::serve(ouvinte, rotas)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
            println!("encerrando…");
        })
        .await?;
    Ok(())
}

fn abrir_navegador(url: &str) {
    #[cfg(windows)]
    let r = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(url).spawn();
    if let Err(e) = r {
        eprintln!("abra no navegador: {url} ({e})");
    }
}
