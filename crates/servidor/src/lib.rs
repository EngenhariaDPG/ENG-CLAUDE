//! # eng-servidor
//!
//! O núcleo do Eng rodando **uma vez só** (ADR 0012). Dono do PostgreSQL embutido e das tarefas
//! de fundo (backup diário, agenda automática, fila de campanhas, e-mail, vigia do banco).
//! Os programas da suíte falam com ele pela API local descrita em [`eng_protocolo`].

pub mod integracao;

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use eng_core::api::App;
use eng_core::{Erro, ErroApi};
use eng_protocolo::{Endereco, CABECALHO_TOKEN};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::Notify;

#[derive(Clone)]
struct Estado {
    app: Arc<App>,
    /// `None` = sem exigência de token (só o `eng serve`, que abre no navegador).
    token: Option<Arc<String>>,
    parar: Arc<Notify>,
}

fn autorizado(e: &Estado, cab: &HeaderMap) -> bool {
    match &e.token {
        None => true,
        Some(t) => cab
            .get(CABECALHO_TOKEN)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v == t.as_str()),
    }
}

fn negado() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(ErroApi::novo("sem_permissao", "Pedido sem o token do Eng")),
    )
        .into_response()
}

/// Status HTTP de cada tipo de erro do núcleo.
pub fn status_do_erro(e: &Erro) -> StatusCode {
    StatusCode::from_u16(e.status_http()).unwrap_or(StatusCode::UNPROCESSABLE_ENTITY)
}

async fn api(
    State(e): State<Estado>,
    Path(cmd): Path<String>,
    cab: HeaderMap,
    corpo: Bytes,
) -> Response {
    if !autorizado(&e, &cab) {
        return negado();
    }
    let args: Value = if corpo.is_empty() {
        Value::Null
    } else {
        match serde_json::from_slice(&corpo) {
            Ok(v) => v,
            Err(x) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(ErroApi::novo("parametros", format!("JSON inválido: {x}"))),
                )
                    .into_response()
            }
        }
    };
    match e.app.chamar(&cmd, args).await {
        Ok(v) => Json(v).into_response(),
        Err(x) => (status_do_erro(&x), Json(ErroApi::from(&x))).into_response(),
    }
}

async fn saude(State(e): State<Estado>, cab: HeaderMap) -> Response {
    if !autorizado(&e, &cab) {
        return negado();
    }
    Json(json!({ "eng": eng_core::VERSAO })).into_response()
}

async fn parar(State(e): State<Estado>, cab: HeaderMap) -> Response {
    if !autorizado(&e, &cab) {
        return negado();
    }
    e.parar.notify_one();
    Json(json!({ "ok": true })).into_response()
}

/// Rotas da API. Com `token`, todo pedido precisa do cabeçalho [`CABECALHO_TOKEN`].
pub fn rotas(app: Arc<App>, token: Option<String>, parar_aviso: Arc<Notify>) -> Router {
    Router::new()
        .route("/api/{cmd}", post(api))
        .route("/saude", get(saude))
        .route("/parar", post(parar))
        .with_state(Estado {
            app,
            token: token.map(Arc::new),
            parar: parar_aviso,
        })
}

/// Liga o servidor: abre a porta, grava `servidor.toml`, liga o núcleo (banco e tarefas de
/// fundo) e atende até alguém chamar `/parar` (ou Ctrl+C). No fim desliga o banco com calma.
/// Se já houver um servidor nosso no ar, não faz nada e devolve `Ok(false)`.
pub async fn rodar() -> anyhow::Result<bool> {
    let cliente = eng_protocolo::Cliente::new();
    if cliente.no_ar().await {
        tracing::info!("Eng Servidor já está rodando");
        return Ok(false);
    }
    // token: o mesmo de antes (programas abertos continuam valendo); senão, um novo
    let token = eng_protocolo::ler_endereco()
        .map(|e| e.token)
        .filter(|t| t.len() >= 32)
        .unwrap_or_else(eng_protocolo::gerar_token);
    let porta_pedida = eng_protocolo::ler_endereco()
        .map(|e| e.porta)
        .unwrap_or(eng_protocolo::identidade::atual().porta_servidor);
    let ouvinte = match tokio::net::TcpListener::bind(("127.0.0.1", porta_pedida)).await {
        Ok(o) => o,
        // porta ocupada por outro programa: o sistema escolhe uma livre
        Err(_) => tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?,
    };
    let porta = ouvinte.local_addr()?.port();
    eng_protocolo::gravar_endereco(&Endereco {
        porta,
        token: token.clone(),
    })?;
    tracing::info!("Eng Servidor {} em 127.0.0.1:{porta}", eng_core::VERSAO);

    let app = Arc::new(App::new());
    // tarefas de fundo: só aqui, uma vez para toda a suíte (elas esperam o banco ficar pronto)
    App::ligar_tarefas(&app);
    // a porta de integração com o Eng ERP (abre quando ligada nas Configurações, ADR 0039)
    integracao::vigiar(app.clone());
    let inicio = {
        let app = app.clone();
        tokio::spawn(async move { app.iniciar().await })
    };
    let aviso = Arc::new(Notify::new());
    let parar_aviso = aviso.clone();
    axum::serve(ouvinte, rotas(app.clone(), Some(token), aviso))
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = parar_aviso.notified() => tracing::info!("pedido para parar"),
                _ = tokio::signal::ctrl_c() => tracing::info!("Ctrl+C"),
            }
        })
        .await?;
    // parada no meio da inicialização (ex.: o instalador chega logo depois do login): cancela o
    // que falta — importação e preparo do banco são refeitos na próxima vez — e desliga o banco
    // mesmo que ele ainda não tenha sido entregue a esta instância
    if !inicio.is_finished() {
        tracing::info!("parando durante a inicialização");
        inicio.abort();
        let _ = inicio.await;
    }
    app.encerrar().await;
    app.desligar_bancos_sem_dono().await;
    tracing::info!("Eng Servidor parado");
    Ok(true)
}

#[cfg(test)]
mod testes {
    use super::*;

    async fn servir(token: Option<String>) -> (u16, Arc<Notify>) {
        let app = Arc::new(App::new());
        let aviso = Arc::new(Notify::new());
        let ouvinte = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        let r = rotas(app, token, aviso.clone());
        tokio::spawn(async move { axum::serve(ouvinte, r).await.unwrap() });
        (porta, aviso)
    }

    async fn post(porta: u16, caminho: &str, token: Option<&str>) -> (u16, String) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let mut s = tokio::net::TcpStream::connect(("127.0.0.1", porta))
            .await
            .unwrap();
        let cab = token
            .map(|t| format!("{CABECALHO_TOKEN}: {t}\r\n"))
            .unwrap_or_default();
        let req = format!(
            "POST {caminho} HTTP/1.1\r\nHost: x\r\n{cab}content-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{{}}"
        );
        s.write_all(req.as_bytes()).await.unwrap();
        let mut r = String::new();
        s.read_to_string(&mut r).await.unwrap();
        let status: u16 = r[9..12].parse().unwrap();
        (status, r.split("\r\n\r\n").nth(1).unwrap_or("").to_string())
    }

    #[tokio::test]
    async fn exige_o_token() {
        let (porta, _) = servir(Some("segredo".into())).await;
        assert_eq!(post(porta, "/api/sistema_status", None).await.0, 401);
        assert_eq!(
            post(porta, "/api/sistema_status", Some("errado")).await.0,
            401
        );
        let (st, corpo) = post(porta, "/api/sistema_status", Some("segredo")).await;
        assert_eq!(st, 200, "{corpo}");
        assert!(corpo.contains("\"versao\""));
    }

    #[tokio::test]
    async fn erro_do_nucleo_vira_erro_api() {
        // sem banco configurado: o núcleo responde "sem conexão" no formato de sempre
        let (porta, _) = servir(Some("t".into())).await;
        let (st, corpo) = post(porta, "/api/empresa_listar", Some("t")).await;
        assert_eq!(st, 503, "{corpo}");
        let e: ErroApi = serde_json::from_str(&corpo).unwrap();
        assert_eq!(e.tipo, "sem_conexao");
    }

    #[tokio::test]
    async fn parar_avisa_o_servidor() {
        let (porta, aviso) = servir(Some("t".into())).await;
        let esperando = tokio::spawn(async move { aviso.notified().await });
        assert_eq!(post(porta, "/parar", Some("t")).await.0, 200);
        tokio::time::timeout(std::time::Duration::from_secs(2), esperando)
            .await
            .expect("o aviso de parar chegou")
            .unwrap();
    }
}
