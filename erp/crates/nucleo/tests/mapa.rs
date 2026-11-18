//! Teste da 1.3 (mapa dos clientes) com PostgreSQL de verdade (ver `comum`): sem nada procurado, o
//! cliente aparece no centro da cidade; com a posição guardada do endereço, aparece nela; sem cidade,
//! fica na lista dos sem endereço; o filtro de fornecedor. A busca no Nominatim (internet) fica fora:
//! a posição é guardada direto, como a busca guardaria. Dados fictícios.

mod comum;

use serde_json::json;

#[tokio::test]
async fn clientes_no_mapa() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let novo = |nome: &str, cidade: Option<&str>, fornecedor: bool| {
        json!({ "dados": { "nome": nome, "cliente": !fornecedor, "fornecedor": fornecedor, "endereco": "Rua Exemplo, 100",
            "cidade": cidade, "uf": cidade.map(|_| "MG") } })
    };
    let c1 = app
        .chamar(
            "parceiro_salvar",
            novo("Condomínio Exemplo", Some("Juiz de Fora"), false),
        )
        .await
        .unwrap();
    app.chamar(
        "parceiro_salvar",
        novo("Indústria Exemplo", Some("Matias Barbosa"), false),
    )
    .await
    .unwrap();
    app.chamar("parceiro_salvar", novo("Sem Cidade Ltda", None, false))
        .await
        .unwrap();
    app.chamar(
        "parceiro_salvar",
        novo("Laboratório Exemplo", Some("Juiz de Fora"), true),
    )
    .await
    .unwrap();

    let m = app
        .chamar("mapa_clientes", json!({ "papel": "cliente" }))
        .await
        .unwrap();
    assert_eq!(m["marcadores"].as_array().unwrap().len(), 2);
    assert_eq!(m["sem_endereco"], json!(["Sem Cidade Ltda"]));
    assert_eq!(m["a_procurar"], 2);
    assert_eq!(m["marcadores"][0]["precisao"], "cidade");

    // a busca achou a rua do condomínio (guardado como a busca guardaria)
    let chave = eng_geo::chave(&eng_geo::Endereco {
        logradouro: Some("Rua Exemplo, 100"),
        cidade: Some("Juiz de Fora"),
        uf: Some("MG"),
        ..Default::default()
    })
    .unwrap();
    sqlx::query(
        "INSERT INTO cadastro.local (chave, achado, lat, lon) VALUES ($1, true, -21.761, -43.349)",
    )
    .bind(&chave)
    .execute(&db)
    .await
    .unwrap();
    let m = app.chamar("mapa_clientes", json!({})).await.unwrap();
    let jf: Vec<_> = m["marcadores"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["detalhe"].as_str().unwrap().starts_with("Juiz de Fora"))
        .collect();
    assert_eq!(jf.len(), 2, "o cliente e o fornecedor do mesmo endereço");
    assert!(jf
        .iter()
        .all(|x| x["precisao"] == "endereco" && x["lat"] == -21.761));
    assert_eq!(
        m["a_procurar"], 1,
        "falta só a Indústria (o endereço do JF já foi)"
    );
    let f = app
        .chamar("mapa_clientes", json!({ "papel": "fornecedor" }))
        .await
        .unwrap();
    assert_eq!(f["marcadores"][0]["grupo"], "fornecedor");
    projetos_no_mapa(&app, c1["id"].as_i64().unwrap()).await;
    comum::apagar_banco(&cfg).await;
}

/// 1.4: os projetos no ponto do cliente (o condomínio, achado pela rua); dois do mesmo cliente não
/// ficam um em cima do outro; o concluído só aparece com `todos`.
async fn projetos_no_mapa(app: &eng_erp_nucleo::App, cliente: i64) {
    let mut ids = Vec::new();
    for titulo in ["Inspeção da caldeira", "PMOC do bloco B", "Laudo antigo"] {
        let p = app
            .chamar("projeto_salvar", json!({ "dados": { "parceiro_id": cliente, "titulo": titulo,
                "inicio": "2026-11-16", "calendario": "uteis" } }))
            .await
            .unwrap();
        ids.push(p["resumo"]["id"].as_i64().unwrap());
    }
    for s in ["em_andamento", "concluido"] {
        app.chamar("projeto_situacao", json!({ "id": ids[2], "status": s }))
            .await
            .unwrap();
    }
    let m = app.chamar("projeto_mapa", json!({})).await.unwrap();
    let l = m["marcadores"].as_array().unwrap();
    assert_eq!(l.len(), 2, "o concluído fica de fora");
    assert!(l[0]["nome"].as_str().unwrap().ends_with("Inspeção da caldeira"));
    assert_eq!(l[0]["rota"], format!("/projetos/{}", ids[0]));
    assert_eq!(l[0]["grupo"], "planejado");
    assert!(l[0]["detalhe"].as_str().unwrap().contains("Condomínio Exemplo"));
    assert_eq!(l[0]["lat"], -21.761, "no ponto achado do cliente");
    assert_ne!(l[1]["lat"], l[0]["lat"], "o segundo sai um pouco do ponto");
    let todos = app.chamar("projeto_mapa", json!({ "todos": true })).await.unwrap();
    assert_eq!(todos["marcadores"].as_array().unwrap().len(), 3);
}
