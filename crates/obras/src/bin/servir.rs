//! O JF Obras no navegador, para o ponta a ponta (`tools/ponta_a_ponta/obras.py`): serve as telas de
//! `app/dist-obras` e responde `POST /api/<comando>` com o mesmo registro do programa. Não vai no `.exe`.
//!
//! Uso: `cargo run -p eng-obras --features servir --bin eng-obras-servir -- <porta> <pasta de dados> <dist-obras>`

use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use eng_obras::comandos::{registro, Dados};
use eng_plataforma::erro::{Erro, ErroApi};
use std::path::PathBuf;
use std::sync::Arc;

/// O estado do servidor: os dados e a pasta das telas.
struct Servidor {
    dados: Dados,
    telas: PathBuf,
}

/// Um comando da tela.
async fn comando(
    State(s): State<Arc<Servidor>>,
    Path(cmd): Path<String>,
    Json(args): Json<serde_json::Value>,
) -> Response {
    let Some(f) = registro().chamar(&s.dados, &cmd, args) else {
        let e = ErroApi::from(Erro::Regra(format!("Comando desconhecido: {cmd}")));
        return (StatusCode::BAD_REQUEST, Json(e)).into_response();
    };
    match f.await {
        Ok(v) => Json(v).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(ErroApi::from(e))).into_response(),
    }
}

/// Um arquivo das telas (a raiz é o `obras.html`).
async fn arquivo(State(s): State<Arc<Servidor>>, caminho: Option<Path<String>>) -> Response {
    let nome = caminho
        .map(|Path(c)| c)
        .unwrap_or_else(|| "obras.html".into());
    if nome.contains("..") {
        return StatusCode::NOT_FOUND.into_response();
    }
    let tipo = match nome.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        _ => "application/octet-stream",
    };
    match std::fs::read(s.telas.join(&nome)) {
        Ok(b) => ([(header::CONTENT_TYPE, tipo)], b).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let porta = a.get(1).and_then(|p| p.parse().ok()).unwrap_or(8797u16);
    let pasta = PathBuf::from(
        a.get(2)
            .cloned()
            .unwrap_or_else(|| "/tmp/eng-obras-dados".into()),
    );
    let telas = PathBuf::from(a.get(3).cloned().unwrap_or_else(|| "app/dist-obras".into()));
    let s = Arc::new(Servidor {
        dados: Dados::abrir(&pasta).expect("pasta de dados"),
        telas,
    });
    let app = Router::new()
        .route("/api/{cmd}", post(comando))
        .route("/", get(arquivo))
        .route("/{*caminho}", get(arquivo))
        .with_state(s);
    let l = tokio::net::TcpListener::bind(("127.0.0.1", porta))
        .await
        .expect("porta");
    println!("JF Obras em http://127.0.0.1:{porta}/");
    axum::serve(l, app).await.expect("servidor");
}
