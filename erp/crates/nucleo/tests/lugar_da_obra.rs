//! Testes da fase 22 com PostgreSQL de verdade (ver `comum`), sem internet: o lugar da obra e o Raio-X da obra.
//!   [F22-R01] o ponto do GPS aparece; o clique no mapa grava o ponto novo com auditoria; ponto fora do mapa não;
//!   [F22-R03] o satélite padrão é o Esri sem chave; a chave do Mapbox fica guardada e não volta para a tela;
//!   [F22-R04] a versão antiga do Esri vira a camada do mapa;
//!   [F22-R06] o Raio-X sem a IA sai por regras, com as evidências, fica guardado e auditado; pedido com a IA
//!            desligada, sai por regras com o aviso.
//! Dados fictícios.

mod comum;

use eng_erp_nucleo::App;
use serde_json::{json, Value};

async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// Quantas linhas de auditoria da obra têm a ação.
async fn auditorias(db: &eng_sistema::db::Db, obra: i64, acao: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM auditoria WHERE entidade='obra' AND entidade_id=$1 AND acao=$2",
    )
    .bind(obra)
    .bind(acao)
    .fetch_one(db)
    .await
    .unwrap()
}

/// A obra de exemplo com o ponto do GPS; devolve o id.
async fn preparar(app: &App) -> i64 {
    let o = ok(
        &app,
        "obra_salvar",
        json!({ "dados": { "nome": "Obra Exemplo 22", "cidade": "Cidade Exemplo", "uf": "MG",
        "latitude": -21.7613, "longitude": -43.35 } }),
    )
    .await;
    let obra = o["resumo"]["id"].as_i64().unwrap();

    obra
}

/// [F22-R01] o ponto: o do GPS, o clique no mapa (com auditoria) e o ponto fora do mapa.
async fn ponto(app: &App, db: &eng_sistema::db::Db, obra: i64) {
    // [F22-R01] o ponto do GPS, sem nada consultado ainda
    let l = ok(app, "obra_lugar", json!({ "obra_id": obra })).await;
    assert_eq!(l["ponto"], json!([-21.7613, -43.35]));
    assert!(l["foto"].is_null() && l["consultado_em"].is_null());
    // o clique no mapa grava o ponto, com auditoria; fora do mapa, não
    let editadas = auditorias(db, obra, "editar").await;
    let l = ok(
        app,
        "obra_lugar_ponto",
        json!({ "obra_id": obra, "lat": -21.70001234567, "lon": -43.4 }),
    )
    .await;
    assert_eq!(l["ponto"], json!([-21.700012, -43.4]), "seis casas");
    assert_eq!(auditorias(db, obra, "editar").await, editadas + 1);
    assert!(app
        .chamar(
            "obra_lugar_ponto",
            json!({ "obra_id": obra, "lat": 95.0, "lon": 0.0 })
        )
        .await
        .is_err());
}

/// [F22-R03] e [F22-R04]: o fornecedor padrão, a versão antiga e a chave do Mapbox.
async fn satelite(app: &App) {
    // [F22-R03] o padrão é o Esri sem chave; [F22-R04] a versão antiga
    let c = ok(app, "obra_satelite", json!({ "fornecedor": "esri" })).await;
    assert!(
        c["url"]
            .as_str()
            .unwrap()
            .contains("World_Imagery/MapServer/tile/{z}/{y}/{x}"),
        "{c}"
    );
    let c = ok(app, "obra_satelite", json!({ "versao": 6036 })).await;
    assert!(c["url"].as_str().unwrap().contains("/tile/6036/"), "{c}");
    let antes = ok(app, "obra_satelite_config", json!({})).await;
    let t = ok(
        app,
        "obra_satelite_config_salvar",
        json!({ "fornecedor": "mapbox", "mapbox": "pk.exemplo-22" }),
    )
    .await;
    assert_eq!(t["fornecedor"], "mapbox");
    assert!(
        !t.to_string().contains("pk.exemplo-22"),
        "a chave não volta para a tela"
    );
    let c = ok(app, "obra_satelite", json!({})).await;
    assert!(
        c["url"]
            .as_str()
            .unwrap()
            .ends_with("access_token=pk.exemplo-22"),
        "{c}"
    );
    assert!(app
        .chamar(
            "obra_satelite_config_salvar",
            json!({ "fornecedor": "bing" })
        )
        .await
        .is_err());
    // volta como estava (o arquivo de configuração dos testes é comum)
    ok(
        app,
        "obra_satelite_config_salvar",
        json!({ "fornecedor": antes["fornecedor"], "mapbox": "" }),
    )
    .await;
}

/// [F22-R06] o Raio-X por regras e com a IA desligada.
async fn raio_x(app: &App, db: &eng_sistema::db::Db, obra: i64) {
    // [F22-R06] o Raio-X sem a IA: por regras, com as evidências, guardado e auditado
    assert!(ok(app, "obra_raio_x", json!({ "obra_id": obra }))
        .await
        .is_null());
    let r = ok(
        app,
        "obra_raio_x_gerar",
        json!({ "obra_id": obra, "ia": false }),
    )
    .await;
    assert_eq!(r["origem"], "regras");
    assert!(r["dados"]["resumo"]
        .as_str()
        .unwrap()
        .contains("Obra Exemplo 22"));
    let ev = r["dados"]["evidencias"].as_array().unwrap();
    assert!(
        ev.iter().any(|e| e["fonte"] == "cno"),
        "a obra sem CNO vira evidência"
    );
    assert!(r["dados"]["perguntas"].to_string().contains("CNO"));
    assert_eq!(
        ok(app, "obra_raio_x", json!({ "obra_id": obra })).await["id"],
        r["id"]
    );
    assert_eq!(auditorias(db, obra, "gerar_raio_x").await, 1);
    // pedido com a IA, mas ela não está pronta nos testes: sai por regras e diz por quê
    let r = ok(
        app,
        "obra_raio_x_gerar",
        json!({ "obra_id": obra, "ia": true }),
    )
    .await;
    assert_eq!(r["origem"], "regras");
    assert!(r["dados"]["aviso"].is_string(), "{r}");
}

#[tokio::test]
async fn f22_lugar_satelite_e_raio_x() {
    let Some((app, db, _cfg)) = comum::app_de_teste().await else {
        return;
    };
    let obra = preparar(&app).await;
    ponto(&app, &db, obra).await;
    satelite(&app).await;
    raio_x(&app, &db, obra).await;
}
