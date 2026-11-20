//! Testes da fase 3 do acabamento (docs/acabamento/fase-3.md) que precisam do banco: o histórico das
//! fichas (F3-R03) e o aviso de cliente repetido (F3-R05). Dados fictícios.

mod comum;

use serde_json::json;

/// [F3-R03] O histórico vem da auditoria, o mais novo primeiro, com frase e "quem fez".
#[tokio::test]
async fn f3_r03_historico_da_ficha() {
    let Some((app, _db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let dados = json!({ "nome": "Condomínio Exemplo", "cliente": true });
    let c = app.chamar("parceiro_salvar", json!({ "dados": dados })).await.unwrap();
    let id = c["id"].as_i64().unwrap();
    let dados = json!({ "nome": "Condomínio Exemplo", "cliente": true, "cidade": "Juiz de Fora", "uf": "MG" });
    app.chamar("parceiro_salvar", json!({ "id": id, "dados": dados })).await.unwrap();
    let h = app
        .chamar("auditoria_de", json!({ "entidade": "parceiro", "id": id }))
        .await
        .unwrap();
    let l = h.as_array().unwrap();
    assert_eq!(l.len(), 2, "{h}");
    assert_eq!(l[1]["frase"], "criado");
    assert_eq!(l[0]["quem"], "você");
    assert!(l[0]["quando"].as_str().unwrap().len() >= 19);
    // só as coisas que têm ficha
    let r = app.chamar("auditoria_de", json!({ "entidade": "sequencia", "id": 1 })).await;
    assert!(r.is_err());
    comum::apagar_banco(&cfg).await;
}

/// [F3-R05] O aviso de repetido acha pelo nome (sem acento nem maiúscula) e pelo CNPJ; só avisa.
#[tokio::test]
async fn f3_r05_cliente_repetido() {
    let Some((app, _db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let dados = json!({ "nome": "Condomínio Exemplo Ltda", "nome_fantasia": "Condomínio Exemplo",
        "documento": "11.222.333/0001-81", "cliente": true, "cidade": "Juiz de Fora" });
    let c = app.chamar("parceiro_salvar", json!({ "dados": dados })).await.unwrap();
    let id = c["id"].as_i64().unwrap();
    let pelo_nome = app
        .chamar("parceiro_parecidos", json!({ "nome": "condominio exemplo" }))
        .await
        .unwrap();
    assert_eq!(pelo_nome[0]["id"].as_i64(), Some(id));
    assert_eq!(pelo_nome[0]["motivo"], "nome");
    let pelo_doc = app
        .chamar("parceiro_parecidos", json!({ "nome": "Outro nome", "documento": "11222333000181" }))
        .await
        .unwrap();
    assert_eq!(pelo_doc[0]["motivo"], "documento");
    let nada = app
        .chamar("parceiro_parecidos", json!({ "nome": "Indústria Fictícia" }))
        .await
        .unwrap();
    assert!(nada.as_array().unwrap().is_empty());
    comum::apagar_banco(&cfg).await;
}
