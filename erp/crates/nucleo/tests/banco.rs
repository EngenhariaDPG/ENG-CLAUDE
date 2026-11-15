//! Testes da fundação do Eng ERP com PostgreSQL de verdade (ver `comum`).

mod comum;

use eng_erp_nucleo::App;
use serde_json::json;

#[tokio::test]
async fn migracoes_e_dados_da_empresa_com_auditoria() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    // conectar de novo não refaz as migrações
    eng_erp_nucleo::banco::conectar(&cfg)
        .await
        .expect("reconectar")
        .close()
        .await;

    // a linha da empresa já existe, vazia
    let e = app.chamar("empresa_ver", json!({})).await.unwrap();
    assert_eq!(e["razao_social"], "");
    assert_eq!(e["regime_tributario"], "simples");

    // dado inválido não grava nada
    let erro = app
        .chamar(
            "empresa_salvar",
            json!({ "dados": { "razao_social": "X", "aliquota_iss": "7" } }),
        )
        .await
        .unwrap_err();
    assert!(erro.to_string().contains("ISS"), "{erro}");

    let salvo = app
        .chamar(
            "empresa_salvar",
            json!({ "dados": {
                "razao_social": "Engenharia Exemplo Ltda",
                "cnpj": "11.222.333/0001-81",
                "regime_tributario": "simples",
                "anexo_simples": "iii",
                "aliquota_iss": "3.00",
                "uf": "mg"
            } }),
        )
        .await
        .unwrap();
    assert_eq!(salvo["cnpj"], "11222333000181");
    assert_eq!(salvo["anexo_simples"], "III");
    assert_eq!(salvo["uf"], "MG");

    // a gravação foi auditada na mesma transação, com o antes e o depois
    let (acao, antes, depois): (String, serde_json::Value, serde_json::Value) = sqlx::query_as(
        "SELECT acao, valor_antigo, valor_novo FROM auditoria WHERE entidade='empresa' ORDER BY id",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(acao, "editar");
    assert_eq!(antes["razao_social"], "");
    assert_eq!(depois["razao_social"], "Engenharia Exemplo Ltda");

    // comando que não existe
    assert!(app.chamar("contrato_criar", json!({})).await.is_err());

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

#[tokio::test]
async fn sem_banco_responde_sem_conexao() {
    eng_erp_nucleo::usar_identidade_do_erp();
    let app = App::new();
    let erro = app.chamar("empresa_ver", json!({})).await.unwrap_err();
    assert!(matches!(erro, eng_erp_nucleo::Erro::SemConexao), "{erro:?}");
    let s = app.chamar("sistema_status", json!({})).await.unwrap();
    assert_eq!(s["conectado"], false);
}
