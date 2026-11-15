//! # eng-erp-servidor
//!
//! O Eng ERP no navegador: as telas (`app/dist-erp`, embutidas no executável) e a API local
//! `POST /api/<comando>` → [`App::chamar`]. Escuta só em 127.0.0.1 e não pede token: serve para
//! desenvolver as telas e para os testes de ponta a ponta. O programa instalado (`EngERP.exe`) não
//! usa este servidor: a janela chama o núcleo direto (ADR 0040).

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use eng_erp_nucleo::App;
use eng_plataforma::erro::ErroApi;
use rust_embed::Embed;
use serde_json::Value;
use std::sync::Arc;

/// As telas do ERP construídas (`pnpm build:erp`).
#[derive(Embed)]
#[folder = "../../../app/dist-erp/"]
struct Telas;

/// `POST /api/<comando>`: o corpo é o JSON dos argumentos; a resposta, o resultado ou um
/// [`ErroApi`] com o status do tipo de erro.
async fn api(State(app): State<Arc<App>>, Path(cmd): Path<String>, corpo: Bytes) -> Response {
    let args: Value = if corpo.is_empty() {
        Value::Null
    } else {
        match serde_json::from_slice(&corpo) {
            Ok(v) => v,
            Err(x) => {
                let e = ErroApi::novo("parametros", format!("JSON inválido: {x}"));
                return (StatusCode::BAD_REQUEST, Json(e)).into_response();
            }
        }
    };
    match app.chamar(&cmd, args).await {
        Ok(v) => Json(v).into_response(),
        Err(x) => {
            let status =
                StatusCode::from_u16(x.status_http()).unwrap_or(StatusCode::UNPROCESSABLE_ENTITY);
            (status, Json(ErroApi::from(&x))).into_response()
        }
    }
}

/// Os arquivos das telas; caminho desconhecido devolve a página do ERP (o roteador é por `#`).
async fn telas(uri: Uri) -> Response {
    let pedido = uri.path().trim_start_matches('/');
    let nome = if !pedido.is_empty() && Telas::get(pedido).is_some() {
        pedido
    } else {
        "erp.html"
    };
    let Some(arq) = Telas::get(nome) else {
        return (
            StatusCode::NOT_FOUND,
            "Telas não embutidas: rode `pnpm build:erp` em app/ e compile de novo.",
        )
            .into_response();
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

/// As rotas: a API e, no resto, as telas.
pub fn rotas(app: Arc<App>) -> Router {
    Router::new()
        .route("/api/{cmd}", post(api))
        // os documentos (1.1) chegam em base64 no corpo: até 100 MB de arquivo (o padrão era 2 MB)
        .layer(DefaultBodyLimit::max(140 * 1024 * 1024))
        .with_state(app)
        .fallback(telas)
}

/// Liga o núcleo (banco do ERP), as tarefas de fundo e serve em `127.0.0.1:porta` até o Ctrl+C;
/// no fim desliga o banco com calma.
pub async fn servir(porta: u16) -> anyhow::Result<()> {
    let app = Arc::new(App::new());
    App::ligar_tarefas(&app);
    let inicio = {
        let app = app.clone();
        tokio::spawn(async move { app.iniciar().await })
    };
    let endereco = format!("127.0.0.1:{porta}");
    let ouvinte = tokio::net::TcpListener::bind(&endereco)
        .await
        .map_err(|e| anyhow::anyhow!("não consegui abrir {endereco}: {e}"))?;
    println!("Eng ERP em http://{endereco}  (Ctrl+C para sair)");
    axum::serve(ouvinte, rotas(app.clone()))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    if !inicio.is_finished() {
        inicio.abort();
    }
    app.encerrar().await;
    Ok(())
}
