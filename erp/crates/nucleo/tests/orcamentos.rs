//! Testes da 0.3 (orçamento, proposta, envio, revisão, aceite e recusa) com PostgreSQL de verdade
//! (ver `comum`). Dados fictícios.

mod comum;

use eng_erp_nucleo::App;
use serde_json::{json, Value};

/// Empresa com 6 % de impostos, o custo da hora do engenheiro (110,00), um laudo no catálogo
/// (6 h + 40 km a 1,35 + ART de 99,64, preço base 1.500) e um cliente com uma contato.
/// Devolve (id do custo da hora, id do serviço, id do cliente, id do contato).
async fn preparar(app: &App) -> (i64, i64, i64, i64) {
    app.chamar("empresa_salvar", json!({ "dados": {
        "razao_social": "Engenharia Exemplo Ltda", "responsavel_tecnico": "Eng. Exemplo", "impostos_percentual": "6" } }))
        .await
        .unwrap();
    let h = app
        .chamar("custo_hora_salvar", json!({ "dados": {
            "nome": "Engenheiro", "tipo": "proprio", "custo_mensal": "11000", "horas_mes": "100" } }))
        .await
        .unwrap();
    let hora = h["id"].as_i64().unwrap();
    let s = app
        .chamar("servico_salvar", json!({ "dados": {
            "nome": "Laudo técnico", "preco_base": "1500", "exige_art": true,
            "documentos": [ { "nome": "Laudo", "tipo": "gera" } ],
            "composicao": [
                { "tipo": "hora", "descricao": "Horas", "quantidade": "6", "custo_hora_id": hora },
                { "tipo": "deslocamento", "descricao": "Km", "quantidade": "40", "custo_unitario": "1.35" },
                { "tipo": "art", "descricao": "ART", "quantidade": "1", "custo_unitario": "99.64" } ] } }))
        .await
        .unwrap();
    let c = app
        .chamar(
            "parceiro_salvar",
            json!({ "dados": {
            "nome": "Condomínio Exemplo", "cliente": true, "telefone": "(32) 99999-0000",
            "contatos": [ { "nome": "Ana", "cargo": "Síndica", "email": "ana@exemplo.com" } ] } }),
        )
        .await
        .unwrap();
    let contato = c["dados"]["contatos"][0]["id"].as_i64().unwrap();
    (
        hora,
        s["id"].as_i64().unwrap(),
        c["id"].as_i64().unwrap(),
        contato,
    )
}

/// Um orçamento novo com o laudo do catálogo (2 unidades) para o cliente.
async fn rascunho(app: &App, servico: i64, cliente: i64, contato: i64) -> Value {
    let mut d = app.chamar("orcamento_novo", json!({})).await.unwrap();
    assert_eq!(
        d["impostos_percentual"], "6.00",
        "imposto sugerido pela empresa"
    );
    let mut item = app
        .chamar(
            "orcamento_item_do_catalogo",
            json!({ "servico_id": servico }),
        )
        .await
        .unwrap();
    assert_eq!(
        item["composicao"][0]["custo_unitario"], "110.00",
        "hora congelada"
    );
    assert_eq!(item["preco_unitario"], "1500.00", "começa no preço base");
    item["quantidade"] = json!("2");
    d["parceiro_id"] = json!(cliente);
    d["contato_id"] = json!(contato);
    d["titulo"] = json!("Laudos dos dois blocos");
    d["condicoes_pagamento"] = json!("50% no aceite e 50% na entrega");
    d["opcoes"][0]["itens"] = json!([item]);
    app.chamar("orcamento_salvar", json!({ "dados": d }))
        .await
        .unwrap()
}

#[tokio::test]
async fn rascunho_com_a_hora_congelada() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let (hora, servico, cliente, contato) = preparar(&app).await;
    let o = rascunho(&app, servico, cliente, contato).await;
    let id = o["id"].as_i64().unwrap();
    assert!(o["codigo"].as_str().unwrap().starts_with("ORC-"));
    assert_eq!(
        (o["revisao"].as_i64(), o["status"].as_str()),
        (Some(1), Some("rascunho"))
    );
    // custo 6 × 110 + 54 + 99,64 = 813,64 por laudo; 2 × 1.500 = 3.000; imposto 180; lucro 1.192,72
    let t = &o["totais"][0];
    assert_eq!(
        (t["custo"].as_str(), t["preco"].as_str()),
        (Some("1627.28"), Some("3000.00"))
    );
    assert_eq!(
        (t["impostos"].as_str(), t["lucro"].as_str()),
        (Some("180.00"), Some("1192.72"))
    );

    // mudar o custo da hora não mexe no orçamento já feito
    app.chamar(
        "custo_hora_salvar",
        json!({ "id": hora, "dados": {
        "nome": "Engenheiro", "tipo": "proprio", "custo_mensal": "20000", "horas_mes": "100" } }),
    )
    .await
    .unwrap();
    let v = app
        .chamar("orcamento_ver", json!({ "id": id }))
        .await
        .unwrap();
    assert_eq!(v["totais"][0]["custo"], "1627.28");

    // contato de outro cliente é recusado
    let outro = app
        .chamar(
            "parceiro_salvar",
            json!({ "dados": { "nome": "Outro", "cliente": true } }),
        )
        .await
        .unwrap();
    let mut d = v["dados"].clone();
    d["parceiro_id"] = outro["id"].clone();
    assert!(app
        .chamar("orcamento_salvar", json!({ "id": id, "dados": d }))
        .await
        .is_err());

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

#[tokio::test]
async fn enviar_e_abrir_revisao() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let (_, servico, cliente, contato) = preparar(&app).await;
    let o = rascunho(&app, servico, cliente, contato).await;
    let id = o["id"].as_i64().unwrap();
    // enviar: mensagem pronta para a Ana, e o enviado não se edita mais
    let e = app
        .chamar("orcamento_enviar", json!({ "id": id }))
        .await
        .unwrap();
    let msg = e["mensagem"].as_str().unwrap();
    assert!(
        msg.contains("Olá, Ana!") && msg.contains("R$ 3.000,00") && msg.contains("Eng. Exemplo"),
        "{msg}"
    );
    assert_eq!(e["email"], "ana@exemplo.com");
    assert_eq!(e["telefone"], "(32) 99999-0000");
    let erro = app
        .chamar("orcamento_salvar", json!({ "id": id, "dados": o["dados"] }))
        .await
        .unwrap_err();
    assert!(erro.to_string().contains("nova revisão"), "{erro}");

    // a revisão 2 nasce rascunho e a 1 fica substituída (some da lista)
    let r2 = app
        .chamar("orcamento_revisar", json!({ "id": id }))
        .await
        .unwrap();
    assert_eq!(
        (r2["revisao"].as_i64(), r2["status"].as_str()),
        (Some(2), Some("rascunho"))
    );
    assert_eq!(r2["codigo"], o["codigo"]);
    assert_eq!(r2["revisoes"].as_array().unwrap().len(), 2);
    let lista = app.chamar("orcamento_listar", json!({})).await.unwrap();
    assert_eq!(lista.as_array().unwrap().len(), 1);
    assert_eq!(lista[0]["revisao"], 2);

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

#[tokio::test]
async fn opcoes_aceite_e_documento() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let (_, servico, cliente, contato) = preparar(&app).await;
    // duas opções: a "Completa" com um laudo a mais
    let o = rascunho(&app, servico, cliente, contato).await;
    let id = o["id"].as_i64().unwrap();
    let mut d = o["dados"].clone();
    let mut completa = d["opcoes"][0].clone();
    completa["nome"] = json!("Completa");
    completa["recomendada"] = json!(true);
    completa["itens"][0]["quantidade"] = json!("3");
    d["opcoes"][0]["nome"] = json!("Básica");
    d["opcoes"] = json!([d["opcoes"][0].clone(), completa]);
    let o = app
        .chamar("orcamento_salvar", json!({ "id": id, "dados": d }))
        .await
        .unwrap();
    assert_eq!(o["totais"][1]["preco"], "4500.00");

    // aceite sem quem aceitou é recusado; com tudo certo, grava o valor da opção
    assert!(app
        .chamar(
            "orcamento_aceitar",
            json!({ "id": id, "aceite": { "opcao": 1 } })
        )
        .await
        .is_err());
    let a = app
        .chamar(
            "orcamento_aceitar",
            json!({ "id": id, "aceite": { "opcao": 1, "por": "Ana", "canal": "whatsapp" } }),
        )
        .await
        .unwrap();
    assert_eq!(a["status"], "aceito");
    assert_eq!(a["aceite"]["valor"], "4500.00");
    assert!(
        app.chamar("orcamento_revisar", json!({ "id": id }))
            .await
            .is_err(),
        "aceito não se revisa"
    );

    // a proposta mostra os preços e o aceite, nunca o custo
    let h = app
        .chamar("orcamento_documento", json!({ "id": id }))
        .await
        .unwrap();
    let h = h.as_str().unwrap();
    assert!(
        h.contains("Completa") && h.contains("4.500,00") && h.contains("Aceita (opção Completa)")
    );
    assert!(
        !h.contains("813,64") && !h.contains("1.627,28"),
        "custo não sai"
    );

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

#[tokio::test]
async fn recusa_descarte_lista_e_auditoria() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let (_, servico, cliente, contato) = preparar(&app).await;
    let aceito = rascunho(&app, servico, cliente, contato).await;
    app.chamar(
        "orcamento_aceitar",
        json!({ "id": aceito["id"], "aceite": { "opcao": 0, "por": "Ana" } }),
    )
    .await
    .unwrap();
    let r = rascunho(&app, servico, cliente, contato).await;
    let recusado = app
        .chamar(
            "orcamento_recusar",
            json!({ "id": r["id"], "recusa": { "motivo": "preco", "obs": "achou caro" } }),
        )
        .await
        .unwrap();
    assert_eq!(recusado["status"], "recusado");
    let t = rascunho(&app, servico, cliente, contato).await;
    app.chamar("orcamento_arquivar", json!({ "id": t["id"] }))
        .await
        .unwrap();
    let lista = app.chamar("orcamento_listar", json!({})).await.unwrap();
    assert_eq!(
        lista.as_array().unwrap().len(),
        2,
        "o descartado sai da lista"
    );
    let aceitos = app
        .chamar("orcamento_listar", json!({ "status": "aceito" }))
        .await
        .unwrap();
    assert_eq!(aceitos[0]["valor"], "3000.00");
    let acoes: Vec<String> =
        sqlx::query_scalar("SELECT acao FROM auditoria WHERE entidade='orcamento' ORDER BY id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(
        acoes,
        ["criar", "aceitar", "criar", "recusar", "criar", "arquivar"]
    );

    db.close().await;
    comum::apagar_banco(&cfg).await;
}
