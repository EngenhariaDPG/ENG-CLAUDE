//! Teste do servidor de campo (fase 8, etapa E2) com PostgreSQL de verdade (ver `comum`):
//!   [F8-R07] ligado pelos ajustes, a porta abre na rede; sem a chave do pareamento, nada; com a chave,
//!            o celular baixa os equipamentos em obra, manda a foto e a inspeção (uma vez só pelo `uuid`,
//!            com a origem "celular"); desligado, a porta fecha;
//!   [F8-R10] o link do calendário (.ics) com a chave.
//! As chamadas HTTP são escritas à mão (HTTP/1.1, uma por conexão) para não puxar um cliente HTTP.
//! Dados fictícios.

mod comum;

use eng_erp_nucleo::App;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Uma chamada HTTP ao servidor de campo; devolve o status e o corpo.
async fn http(
    porta: u16,
    metodo: &str,
    caminho: &str,
    chave: Option<&str>,
    corpo: Option<Value>,
) -> Option<(u16, String)> {
    let mut s = tokio::net::TcpStream::connect(("127.0.0.1", porta))
        .await
        .ok()?;
    let texto = corpo.map(|c| c.to_string()).unwrap_or_default();
    let auth = chave
        .map(|k| format!("Authorization: Bearer {k}\r\n"))
        .unwrap_or_default();
    let pedido = format!(
        "{metodo} {caminho} HTTP/1.1\r\nHost: campo\r\n{auth}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{texto}",
        texto.len()
    );
    s.write_all(pedido.as_bytes()).await.ok()?;
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).await.ok()?;
    let status = resposta.get(9..12)?.parse().ok()?;
    let corpo = resposta
        .split_once("\r\n\r\n")
        .map(|(_, c)| c.to_string())
        .unwrap_or_default();
    Some((status, corpo))
}

/// Um elevador da locadora numa obra; devolve o id.
async fn elevador_na_obra(app: &App) -> i64 {
    let c = app
        .chamar(
            "parceiro_salvar",
            json!({ "dados": { "nome": "Locadora Exemplo do Campo", "cliente": true } }),
        )
        .await
        .unwrap();
    let tipos = app
        .chamar("equipamento_tipo_listar", json!({}))
        .await
        .unwrap();
    let e = app
        .chamar("equipamento_salvar", json!({ "dados": { "parceiro_id": c["id"], "tipo_id": tipos[0]["id"], "identificacao": "Elevador do campo" } }))
        .await
        .unwrap();
    let o = app
        .chamar(
            "obra_salvar",
            json!({ "dados": { "nome": "Obra do campo" } }),
        )
        .await
        .unwrap();
    let id = e["resumo"]["id"].as_i64().unwrap();
    let hoje = eng_sistema::db::hoje().to_string();
    app.chamar(
        "equipamento_levar",
        json!({ "id": id, "ida": { "obra_id": o["resumo"]["id"], "liberacao_inicial": hoje } }),
    )
    .await
    .unwrap();
    id
}

#[tokio::test]
async fn f8_r07_servidor_de_campo() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let app = Arc::new(app);
    let id = elevador_na_obra(&app).await;
    // uma porta alta que muda a cada execução (testes em paralelo não brigam)
    let porta = 20000 + (std::process::id() % 20000) as u16;
    let mut vigia = eng_erp_campo::Vigia::default();

    let p = app.chamar("campo_ver", json!({})).await.unwrap();
    assert_eq!(p["ligado"], false, "o servidor de campo começa desligado");
    vigia.conferir(&app).await;
    assert!(
        http(porta, "GET", "/campo/dados", None, None)
            .await
            .is_none(),
        "desligado, a porta fica fechada"
    );

    app.chamar("campo_salvar", json!({ "ligado": true, "porta": porta }))
        .await
        .unwrap();
    let chave: String = sqlx::query_scalar("SELECT campo_chave FROM equipamento.ajuste")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(chave.len(), 48, "ligar sorteia a chave");
    vigia.conferir(&app).await;

    let (s, _) = http(porta, "GET", "/campo/dados", None, None)
        .await
        .expect("a porta abriu");
    assert_eq!(s, 401, "sem a chave, nada");
    // o WebView do celular pergunta antes (CORS): o OPTIONS responde sem a chave
    let (s, _) = http(porta, "OPTIONS", "/campo/inspecao", None, None)
        .await
        .unwrap();
    assert_eq!(s, 204, "o OPTIONS do CORS");
    let (s, corpo) = http(porta, "GET", "/campo/dados", Some(&chave), None)
        .await
        .unwrap();
    assert_eq!(s, 200);
    let dados: Value = serde_json::from_str(&corpo).unwrap();
    assert_eq!(dados["equipamentos"][0]["resumo"]["id"].as_i64(), Some(id));
    assert!(
        dados["equipamentos"][0]["checklist"]
            .as_array()
            .unwrap()
            .len()
            >= 2
    );

    inspecao_pelo_celular(porta, &chave, id, &db).await;

    link_do_calendario(porta, &chave).await;

    app.chamar("campo_salvar", json!({ "ligado": false, "porta": porta }))
        .await
        .unwrap();
    vigia.conferir(&app).await;
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    assert!(
        http(porta, "GET", "/campo/dados", Some(&chave), None)
            .await
            .is_none(),
        "desligado, a porta fecha"
    );
    comum::apagar_banco(&cfg).await;
}

/// [F8-R10] o link do calendário (.ics) abre com a chave e recusa a errada.
async fn link_do_calendario(porta: u16, chave: &str) {
    let (s, ics) = http(
        porta,
        "GET",
        &format!("/calendario/inspecoes.ics?chave={chave}"),
        None,
        None,
    )
    .await
    .unwrap();
    assert!(
        s == 200 && ics.starts_with("BEGIN:VCALENDAR"),
        "[F8-R10] o link do calendário"
    );
    assert_eq!(
        http(
            porta,
            "GET",
            "/calendario/inspecoes.ics?chave=errada",
            None,
            None
        )
        .await
        .unwrap()
        .0,
        401
    );
}

/// A foto e a inspeção feitas sem rede chegam ao ERP; a mesma inspeção mandada de novo não duplica.
async fn inspecao_pelo_celular(porta: u16, chave: &str, id: i64, db: &sqlx::PgPool) {
    const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
    let (s, f) = http(
        porta,
        "POST",
        "/campo/foto",
        Some(chave),
        Some(json!({ "nome": "foto.png", "conteudo": PNG })),
    )
    .await
    .unwrap();
    assert_eq!(s, 200, "{f}");
    let foto: Value = serde_json::from_str(&f).unwrap();
    let inspecao = json!({ "uuid": "campo-0001", "equipamento_id": id, "data": eng_sistema::db::hoje().to_string(),
        "itens": [ { "id": "c1", "texto": "Item do campo", "resposta": "nao_conforme", "observacao": "Feito sem rede", "fotos": [foto] } ] });
    let (s, r1) = http(
        porta,
        "POST",
        "/campo/inspecao",
        Some(chave),
        Some(inspecao.clone()),
    )
    .await
    .unwrap();
    assert_eq!(s, 200, "{r1}");
    let (_, r2) = http(
        porta,
        "POST",
        "/campo/inspecao",
        Some(chave),
        Some(inspecao),
    )
    .await
    .unwrap();
    let (a, b): (Value, Value) = (
        serde_json::from_str(&r1).unwrap(),
        serde_json::from_str(&r2).unwrap(),
    );
    assert_eq!(
        a["codigo"], b["codigo"],
        "a sincronia mandou de novo: a mesma inspeção"
    );
    let (n, origem): (i64, String) =
        sqlx::query_as("SELECT count(*), max(origem) FROM equipamento.inspecao")
            .fetch_one(db)
            .await
            .unwrap();
    assert_eq!((n, origem.as_str()), (1, "celular"));
}
