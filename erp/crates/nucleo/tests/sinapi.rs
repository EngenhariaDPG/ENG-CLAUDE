//! Teste do SINAPI no ERP (fase 10, F10-R07) com PostgreSQL de verdade (ver `comum`): importar a planilha que o
//! Denys baixa no site da Caixa (pelo conteúdo, como no navegador), buscar pelo código e pela descrição com a UF e a
//! desoneração, importar o mesmo mês de novo (troca) e um mês novo (o anterior fica). Dados fictícios.

mod comum;

use base64::Engine;
use eng_erp_nucleo::App;
use serde_json::{json, Value};

async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// A planilha no leiaute da Caixa: o mês no título, a aba ISD (sem desoneração) e a ICD (com).
fn planilha(mes: &str, preco_mg: f64) -> String {
    let mut w = rust_xlsxwriter::Workbook::new();
    for (aba, fator) in [("ISD", 1.0), ("ICD", 0.9)] {
        let a = w.add_worksheet().set_name(aba).unwrap();
        a.write(0, 0, format!("SINAPI - Mês de referência: {mes}"))
            .unwrap();
        for (j, c) in [
            "Código do Insumo",
            "Descrição do Insumo",
            "Unidade",
            "MG",
            "SP",
        ]
        .iter()
        .enumerate()
        {
            a.write(2, j as u16, *c).unwrap();
        }
        a.write(3, 0, 88316.0).unwrap();
        a.write(3, 1, "SERVENTE DE OBRAS").unwrap();
        a.write(3, 2, "H").unwrap();
        a.write(3, 3, preco_mg * fator).unwrap();
        a.write(3, 4, 30.0).unwrap();
        a.write(4, 0, 370.0).unwrap();
        a.write(4, 1, "AREIA MÉDIA - POSTO JAZIDA/FORNECEDOR")
            .unwrap();
        a.write(4, 2, "M3").unwrap();
        a.write(4, 3, 110.0).unwrap();
    }
    base64::engine::general_purpose::STANDARD.encode(w.save_to_buffer().unwrap())
}

/// [F10-R07] importar, buscar e o mês novo.
#[tokio::test]
async fn f10_r07_sinapi_no_catalogo() {
    let Some((app, _db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let vazio = ok(&app, "sinapi_estado", json!({})).await;
    assert_eq!(vazio["itens"], 0);
    let arquivo = |mes: &str, p: f64| json!({ "arquivo": { "nome": "SINAPI_Referência.xlsx", "conteudo": planilha(mes, p) } });
    let e = ok(&app, "sinapi_importar", arquivo("10/2026", 23.5)).await;
    assert_eq!(
        (e["mes"].as_str(), e["itens"].as_i64()),
        (Some("2026-10-01"), Some(4))
    );

    let b = ok(
        &app,
        "sinapi_buscar",
        json!({ "texto": "servente", "uf": "mg" }),
    )
    .await;
    assert_eq!(b["mes"], "2026-10-01");
    assert_eq!(b["itens"][0]["codigo"], "88316");
    assert_eq!(b["itens"][0]["preco"], "23.50");
    let d = ok(
        &app,
        "sinapi_buscar",
        json!({ "texto": "88316", "uf": "MG", "desonerado": true }),
    )
    .await;
    assert_eq!(d["itens"][0]["preco"], "21.15", "com desoneração");
    let areia = ok(
        &app,
        "sinapi_buscar",
        json!({ "texto": "areia media", "uf": "SP" }),
    )
    .await;
    assert!(
        areia["itens"][0]["preco"].is_null(),
        "sem preço em SP: {areia}"
    );
    let errado = app
        .chamar("sinapi_buscar", json!({ "texto": "x", "uf": "XX" }))
        .await;
    assert!(format!("{errado:?}").contains("UF"), "{errado:?}");

    // o mesmo mês de novo troca; o mês novo passa a valer e o anterior fica guardado
    ok(&app, "sinapi_importar", arquivo("10/2026", 24.0)).await;
    let e = ok(&app, "sinapi_importar", arquivo("11/2026", 25.0)).await;
    assert_eq!(e["mes"], "2026-11-01");
    let b = ok(
        &app,
        "sinapi_buscar",
        json!({ "texto": "88316", "uf": "MG" }),
    )
    .await;
    assert_eq!(
        (b["mes"].as_str(), b["itens"][0]["preco"].as_str()),
        (Some("2026-11-01"), Some("25.00"))
    );
    let sql = "SELECT count(DISTINCT mes) FROM catalogo.sinapi_item";
    let meses: i64 = sqlx::query_scalar(sql).fetch_one(&_db).await.unwrap();
    assert_eq!(meses, 2);
    let sql = "SELECT count(*) FROM plataforma.auditoria WHERE entidade = 'sinapi'";
    let auditoria: i64 = sqlx::query_scalar(sql).fetch_one(&_db).await.unwrap();
    assert_eq!(auditoria, 3);
    comum::apagar_banco(&cfg).await;
}
