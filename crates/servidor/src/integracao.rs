//! A porta de integração com o Eng ERP (ADR 0039): um segundo ouvinte HTTP, separado do servidor
//! local (que só escuta neste computador e usa o token do Eng). Abre quando a integração está
//! ligada nas Configurações, na porta escolhida, só neste computador ou na rede; cada pedido traz
//! `Authorization: Bearer <chave>`. As rotas são as do contrato v1 (`eng_crm::integracao`).

use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use eng_core::api::{App, EstadoPorta};
use eng_core::ErroApi;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

async fn autorizado(app: &App, cab: &HeaderMap) -> bool {
    let c = app.integracao_config().await;
    let chave = cab
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    c.ativo && c.chave_confere(chave.trim())
}

fn negado() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(ErroApi::novo(
            "sem_permissao",
            "Chave da integração ausente ou errada (Authorization: Bearer <chave>)",
        )),
    )
        .into_response()
}

fn resposta<T: serde::Serialize>(r: eng_core::Resultado<T>) -> Response {
    match r {
        Ok(v) => Json(v).into_response(),
        Err(e) => (crate::status_do_erro(&e), Json(ErroApi::from(&e))).into_response(),
    }
}

#[derive(Deserialize)]
struct Pagina {
    #[serde(default)]
    depois: i64,
    #[serde(default)]
    depois_id: i64,
    limite: Option<i64>,
    desde: Option<chrono::NaiveDate>,
}

async fn info(State(app): State<Arc<App>>, cab: HeaderMap) -> Response {
    if !autorizado(&app, &cab).await {
        return negado();
    }
    resposta(app.integracao_info().await)
}

async fn eventos(State(app): State<Arc<App>>, cab: HeaderMap, Query(p): Query<Pagina>) -> Response {
    if !autorizado(&app, &cab).await {
        return negado();
    }
    resposta(
        app.integracao_eventos(p.depois, p.limite.unwrap_or(200))
            .await,
    )
}

#[derive(Deserialize)]
struct Confirmar {
    ate: i64,
}

async fn confirmar(
    State(app): State<Arc<App>>,
    cab: HeaderMap,
    Json(c): Json<Confirmar>,
) -> Response {
    if !autorizado(&app, &cab).await {
        return negado();
    }
    resposta(
        app.integracao_confirmar(c.ate)
            .await
            .map(|_| json!({ "ok": true })),
    )
}

async fn clientes(
    State(app): State<Arc<App>>,
    cab: HeaderMap,
    Query(p): Query<Pagina>,
) -> Response {
    if !autorizado(&app, &cab).await {
        return negado();
    }
    resposta(
        app.integracao_clientes(p.depois_id, p.limite.unwrap_or(200))
            .await,
    )
}

async fn servicos(State(app): State<Arc<App>>, cab: HeaderMap) -> Response {
    if !autorizado(&app, &cab).await {
        return negado();
    }
    resposta(app.integracao_servicos().await)
}

async fn vendas(State(app): State<Arc<App>>, cab: HeaderMap, Query(p): Query<Pagina>) -> Response {
    if !autorizado(&app, &cab).await {
        return negado();
    }
    let desde = p
        .desde
        .unwrap_or_else(|| chrono::Local::now().date_naive() - chrono::Duration::days(365));
    resposta(app.integracao_vendas(desde).await)
}

async fn escritorio(State(app): State<Arc<App>>, cab: HeaderMap) -> Response {
    if !autorizado(&app, &cab).await {
        return negado();
    }
    resposta(app.integracao_escritorio().await)
}

async fn legado(State(app): State<Arc<App>>, cab: HeaderMap) -> Response {
    if !autorizado(&app, &cab).await {
        return negado();
    }
    resposta(app.integracao_legado().await)
}

/// Lê o corpo no formato da v2; fora do contrato, 400 com o motivo.
fn corpo_v2<T: serde::de::DeserializeOwned>(v: Value) -> Result<T, Box<Response>> {
    serde_json::from_value(v).map_err(|e| {
        Box::new(
            (
                StatusCode::BAD_REQUEST,
                Json(ErroApi::novo("parametros", format!("Fora do contrato v2: {e}"))),
            )
                .into_response(),
        )
    })
}

/// `PUT /integracao/v2/catalogo` (F5-R02).
async fn catalogo_v2(State(app): State<Arc<App>>, cab: HeaderMap, Json(v): Json<Value>) -> Response {
    if !autorizado(&app, &cab).await {
        return negado();
    }
    match corpo_v2(v) {
        Ok(c) => resposta(app.integracao_v2_catalogo(c).await),
        Err(r) => *r,
    }
}

/// `PUT /integracao/v2/contratos` (F5-R05).
async fn contratos_v2(State(app): State<Arc<App>>, cab: HeaderMap, Json(v): Json<Value>) -> Response {
    if !autorizado(&app, &cab).await {
        return negado();
    }
    match corpo_v2(v) {
        Ok(c) => resposta(app.integracao_v2_contratos(c).await),
        Err(r) => *r,
    }
}

async fn avisos(State(app): State<Arc<App>>, cab: HeaderMap, Json(v): Json<Value>) -> Response {
    if !autorizado(&app, &cab).await {
        return negado();
    }
    // aceita a lista pura ou { "avisos": [...] }
    let lista = v.get("avisos").cloned().unwrap_or(v);
    match serde_json::from_value(lista) {
        Ok(l) => resposta(app.integracao_receber(l).await),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ErroApi::novo(
                "parametros",
                format!("Avisos fora do contrato v1: {e}"),
            )),
        )
            .into_response(),
    }
}

/// As rotas do contrato v1.
pub fn rotas(app: Arc<App>) -> Router {
    Router::new()
        .route("/integracao/v1/info", get(info))
        .route("/integracao/v1/eventos", get(eventos))
        .route("/integracao/v1/confirmar", post(confirmar))
        .route("/integracao/v1/clientes", get(clientes))
        .route("/integracao/v1/servicos", get(servicos))
        .route("/integracao/v1/vendas", get(vendas))
        .route("/integracao/v1/avisos", post(avisos))
        .route("/integracao/v1/legado", get(legado))
        .route("/integracao/v1/escritorio", get(escritorio))
        // 2.44 (fase 5): o ERP dono do catálogo e dos contratos manda a cópia para cá
        .route("/integracao/v2/catalogo", put(catalogo_v2))
        .route("/integracao/v2/contratos", put(contratos_v2))
        .with_state(app)
}

/// Mantém a porta como a configuração pede: abre, fecha ou muda de porta (confere a cada 3 s).
pub fn vigiar(app: Arc<App>) {
    tokio::spawn(async move {
        let mut atual: Option<((bool, u16, bool), tokio::task::JoinHandle<()>)> = None;
        loop {
            let c = app.integracao_config().await;
            let quero = (c.ativo, c.porta, c.na_rede);
            if atual.as_ref().map(|(q, _)| *q) != Some(quero) {
                if let Some((_, t)) = atual.take() {
                    t.abort();
                }
                app.anotar_porta_integracao(EstadoPorta::default());
                if c.ativo {
                    let ip = if c.na_rede { "0.0.0.0" } else { "127.0.0.1" };
                    match tokio::net::TcpListener::bind((ip, c.porta)).await {
                        Ok(o) => {
                            let end = format!("{ip}:{}", c.porta);
                            tracing::info!("porta de integração com o Eng ERP em {end}");
                            app.anotar_porta_integracao(EstadoPorta {
                                ouvindo: Some(end),
                                erro: None,
                            });
                            let r = rotas(app.clone());
                            let t = tokio::spawn(async move {
                                let _ = axum::serve(o, r).await;
                            });
                            atual = Some((quero, t));
                        }
                        Err(e) => {
                            app.anotar_porta_integracao(EstadoPorta {
                                ouvindo: None,
                                erro: Some(format!("Não abriu a porta {}: {e}", c.porta)),
                            });
                            // tenta de novo na próxima volta (a porta pode liberar)
                        }
                    }
                } else {
                    atual = Some((quero, tokio::spawn(async {})));
                }
            }
            tokio::time::sleep(Duration::from_secs(3)).await;
        }
    });
}
