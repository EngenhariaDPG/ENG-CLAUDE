//! Eng ERP — o servidor de campo (fase 8 do acabamento, F8-R07 e F8-R10).
//!
//! Uma porta HTTP na rede local (8797 por padrão), ligada só quando o RT liga nas Configurações → Eng Campo.
//! O Eng Campo (o celular) usa no Wi-Fi do escritório; toda chamada leva a chave do pareamento
//! (`Authorization: Bearer <chave>`, ou `?chave=` no link do calendário):
//!
//! | Rota | O que faz |
//! | --- | --- |
//! | `GET /campo/dados` | Tudo o que o celular leva para a obra: equipamentos em obra, checklist, pendências, ajustes, RT |
//! | `POST /campo/foto` | Guarda uma foto da inspeção no cofre (antes da inspeção que cita a foto) |
//! | `POST /campo/inspecao` | Registra a inspeção feita sem rede (uma vez por `uuid`, com a auditoria e o PDF) |
//! | `POST /campo/mudancas` | Guarda o que o celular criou ou mudou (F8-R11 a F8-R14) para a importação revisada (F8-R13) |
//! | `POST /campo/arquivo` | Guarda no cofre um arquivo anexado no celular (antes da mudança que o cita) |
//! | `GET /campo/arquivo/{revisao}` | Um arquivo de equipamento (ART, livro, manual) para o celular abrir sem internet |
//! | `GET /calendario/inspecoes.ics` | O calendário das inspeções para o Mitra ou outro calendário assinar |
//!
//! O [`Vigia`] liga, desliga e religa o servidor conforme os ajustes (o núcleo chama a cada poucos segundos).

use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use eng_erp_equipamentos::campo::{self, ConfigCampo};
use eng_erp_equipamentos::inspecao::NovaInspecao;
use eng_erp_equipamentos::mudancas::MudancaRecebida;
use eng_erp_equipamentos::{agenda, campo_dados, inspecoes, mudancas_servico};
use axum::extract::Path;
use eng_plataforma::erro::{Erro, ErroApi};
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use std::sync::Arc;
use tokio::task::JoinHandle;

/// O que as rotas recebem: o programa (o banco) e a chave certa.
struct Estado<C> {
    app: Arc<C>,
    chave: String,
}

/// A resposta de erro no mesmo formato da API das telas.
fn erro(e: Erro) -> Response {
    let status = StatusCode::from_u16(e.status_http()).unwrap_or(StatusCode::UNPROCESSABLE_ENTITY);
    (status, Json(ErroApi::from(&e))).into_response()
}

/// A chave que veio no cabeçalho `Authorization: Bearer …` confere com a do pareamento.
fn autorizado(cabecalhos: &HeaderMap, certa: &str) -> bool {
    let dada = cabecalhos
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    campo::chave_confere(certa, dada)
}

/// Sem a chave certa: 401 sem dizer mais nada.
fn recusado() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        "Celular não pareado: leia o código QR em Configurações → Eng Campo",
    )
        .into_response()
}

async fn rota_dados<C: Contexto>(State(e): State<Arc<Estado<C>>>, h: HeaderMap) -> Response {
    if !autorizado(&h, &e.chave) {
        return recusado();
    }
    match async { campo_dados::montar(&e.app.db().await?).await }.await {
        Ok(d) => Json(d).into_response(),
        Err(x) => erro(x),
    }
}

/// O corpo de `POST /campo/foto`.
#[derive(Deserialize)]
struct FotoNova {
    nome: String,
    conteudo: String,
}

async fn rota_foto<C: Contexto>(
    State(e): State<Arc<Estado<C>>>,
    h: HeaderMap,
    Json(f): Json<FotoNova>,
) -> Response {
    if !autorizado(&h, &e.chave) {
        return recusado();
    }
    match inspecoes::guardar_foto(&f.nome, &f.conteudo).await {
        Ok(r) => Json(r).into_response(),
        Err(x) => erro(x),
    }
}

async fn rota_inspecao<C: Contexto>(
    State(e): State<Arc<Estado<C>>>,
    h: HeaderMap,
    Json(n): Json<NovaInspecao>,
) -> Response {
    if !autorizado(&h, &e.chave) {
        return recusado();
    }
    let r = async {
        let db = e.app.db().await?;
        let id = inspecoes::registrar(&db, n, "celular").await?;
        inspecoes::ver(&db, id).await
    };
    match r.await {
        Ok(i) => Json(i.resumo).into_response(),
        Err(x) => erro(x),
    }
}

/// `POST /campo/mudancas`: o lote do celular. Só guarda (a lista "Vindos do celular"); devolve quantas entraram.
async fn rota_mudancas<C: Contexto>(
    State(e): State<Arc<Estado<C>>>,
    h: HeaderMap,
    Json(lote): Json<Vec<MudancaRecebida>>,
) -> Response {
    if !autorizado(&h, &e.chave) {
        return recusado();
    }
    match async { mudancas_servico::receber(&e.app.db().await?, lote).await }.await {
        Ok(n) => Json(serde_json::json!({ "recebidas": n })).into_response(),
        Err(x) => erro(x),
    }
}

async fn rota_arquivo_novo<C: Contexto>(
    State(e): State<Arc<Estado<C>>>,
    h: HeaderMap,
    Json(f): Json<FotoNova>,
) -> Response {
    if !autorizado(&h, &e.chave) {
        return recusado();
    }
    match mudancas_servico::guardar_arquivo(&f.nome, &f.conteudo).await {
        Ok(r) => Json(r).into_response(),
        Err(x) => erro(x),
    }
}

/// `GET /campo/arquivo/{revisao}`: o arquivo em base64, com o nome e o tipo (o celular guarda e abre).
async fn rota_arquivo<C: Contexto>(
    State(e): State<Arc<Estado<C>>>,
    h: HeaderMap,
    Path(revisao): Path<i64>,
) -> Response {
    if !autorizado(&h, &e.chave) {
        return recusado();
    }
    match async { eng_erp_documentos::servico::conteudo(&e.app.db().await?, revisao).await }.await {
        Ok(c) => Json(c).into_response(),
        Err(x) => erro(x),
    }
}

/// A chave do link do calendário (`?chave=`): o Mitra e outros calendários não mandam cabeçalho.
#[derive(Deserialize)]
struct ChaveNoLink {
    #[serde(default)]
    chave: String,
}

async fn rota_ics<C: Contexto>(
    State(e): State<Arc<Estado<C>>>,
    Query(q): Query<ChaveNoLink>,
) -> Response {
    if !campo::chave_confere(&e.chave, &q.chave) {
        return recusado();
    }
    match async { agenda::ics(&e.app.db().await?).await }.await {
        Ok(t) => ([(header::CONTENT_TYPE, "text/calendar; charset=utf-8")], t).into_response(),
        Err(x) => erro(x),
    }
}

/// CORS: o Eng Campo roda num WebView com outra origem, então toda resposta diz que qualquer origem
/// pode ler, e o `OPTIONS` (a pergunta prévia do navegador) responde na hora. A segurança é a chave.
async fn cors(pedido: axum::extract::Request, proximo: axum::middleware::Next) -> Response {
    let mut r = if pedido.method() == axum::http::Method::OPTIONS {
        StatusCode::NO_CONTENT.into_response()
    } else {
        proximo.run(pedido).await
    };
    let h = r.headers_mut();
    h.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        header::HeaderValue::from_static("*"),
    );
    h.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        header::HeaderValue::from_static("authorization, content-type"),
    );
    h.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        header::HeaderValue::from_static("GET, POST, OPTIONS"),
    );
    r
}

/// As rotas do servidor de campo.
pub fn rotas<C: Contexto>(app: Arc<C>, chave: String) -> Router {
    Router::new()
        .route("/campo/dados", get(rota_dados::<C>))
        .route("/campo/foto", post(rota_foto::<C>))
        .route("/campo/inspecao", post(rota_inspecao::<C>))
        .route("/campo/mudancas", post(rota_mudancas::<C>))
        .route("/campo/arquivo", post(rota_arquivo_novo::<C>))
        .route("/campo/arquivo/{revisao}", get(rota_arquivo::<C>))
        .route("/calendario/inspecoes.ics", get(rota_ics::<C>))
        // a foto e o arquivo do celular chegam em base64 (o arquivo até 30 MB depois de decodificado)
        .layer(axum::extract::DefaultBodyLimit::max(48 * 1024 * 1024))
        .with_state(Arc::new(Estado { app, chave }))
        .layer(axum::middleware::from_fn(cors))
}

/// Liga, desliga e religa o servidor de campo conforme os ajustes.
#[derive(Default)]
pub struct Vigia {
    rodando: Option<(JoinHandle<()>, ConfigCampo)>,
}

impl Vigia {
    /// Confere os ajustes: ligado e diferente do que roda → (re)liga; desligado → para.
    pub async fn conferir<C: Contexto>(&mut self, app: &Arc<C>) {
        let Ok(db) = app.db().await else { return };
        let Ok(c) = campo::config(&db).await else {
            return;
        };
        let atual = self.rodando.as_ref().map(|(_, x)| x);
        if c.ligado && !c.chave.is_empty() && atual != Some(&c) {
            self.parar();
            match tokio::net::TcpListener::bind(("0.0.0.0", c.porta as u16)).await {
                Ok(ouvinte) => {
                    let rotas = rotas(app.clone(), c.chave.clone());
                    tracing::info!("servidor de campo na porta {}", c.porta);
                    let h = tokio::spawn(async move {
                        if let Err(e) = axum::serve(ouvinte, rotas).await {
                            tracing::warn!("servidor de campo: {e}");
                        }
                    });
                    self.rodando = Some((h, c));
                }
                Err(e) => tracing::warn!("servidor de campo: a porta {} não abriu: {e}", c.porta),
            }
        } else if !c.ligado && atual.is_some() {
            self.parar();
        }
    }

    /// Para o servidor (as conexões em andamento caem).
    pub fn parar(&mut self) {
        if let Some((h, _)) = self.rodando.take() {
            h.abort();
        }
    }
}
