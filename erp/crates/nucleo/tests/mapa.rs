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
    app.chamar(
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
    comum::apagar_banco(&cfg).await;
}
