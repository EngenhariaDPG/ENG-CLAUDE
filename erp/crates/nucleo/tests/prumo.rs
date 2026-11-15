//! O Prumo no Eng ERP (0.8) com PostgreSQL (`ENG_TEST_PG`): sem a IA instalada ele responde com o
//! manual do ERP; as ações viram os comandos do ERP de verdade (cadastrar, procurar, editar só o
//! que foi dito, abrir a tela, arquivar), com a auditoria das telas. Dados fictícios.

mod comum;

use eng_assistente::assistente::{Acao, Mensagem};
use serde_json::{json, Value};

fn acao(f: &str, args: Value) -> Value {
    serde_json::to_value(Acao {
        ferramenta: f.into(),
        args: args.as_object().cloned().unwrap_or_default(),
    })
    .unwrap()
}

#[tokio::test]
async fn prumo_no_erp() {
    // configuração só deste teste: sem IA, qualquer que seja a da máquina
    let config =
        std::env::temp_dir().join(format!("eng-erp-teste-prumo-{}.toml", std::process::id()));
    std::fs::remove_file(&config).ok();
    std::env::set_var("ENG_CONFIG", &config);
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    // sem IA: explica como instalar e responde pelo manual do ERP
    let h = vec![Mensagem {
        papel: "usuario".into(),
        texto: "como faço um contrato recorrente?".into(),
    }];
    let p = app
        .chamar("assistente_passo", json!({ "historico": h }))
        .await
        .unwrap();
    let t = p["texto"].as_str().unwrap_or_default();
    assert!(
        t.contains("Eng ERP") && t.to_lowercase().contains("contrato"),
        "{t}"
    );

    // cadastrar, procurar, editar só o telefone, abrir a ficha, arquivar
    let exec = |a: Value| app.chamar("assistente_executar", json!({ "acao": a }));
    let r = exec(acao(
        "cadastrar_cliente",
        json!({ "nome": "Condomínio Exemplo", "cidade": "Juiz de Fora", "uf": "mg" }),
    ))
    .await
    .unwrap();
    let id = r["valor"]["id"].as_i64().unwrap();
    let r = exec(acao("buscar_clientes", json!({ "busca": "condominio" })))
        .await
        .unwrap();
    assert!(
        r["texto"].as_str().unwrap().contains("Condomínio Exemplo"),
        "{r}"
    );
    exec(acao(
        "editar_cliente",
        json!({ "id": id, "telefone": "32 99999-0000" }),
    ))
    .await
    .unwrap();
    let p = app
        .chamar("parceiro_ver", json!({ "id": id }))
        .await
        .unwrap();
    assert_eq!(
        (p["dados"]["telefone"].as_str(), p["dados"]["uf"].as_str()),
        (Some("32 99999-0000"), Some("MG")),
        "só o telefone mudou"
    );
    let r = exec(acao("abrir_tela", json!({ "tela": "cliente", "id": id })))
        .await
        .unwrap();
    assert_eq!(r["tela"].as_str(), Some(format!("/clientes/{id}").as_str()));
    let r = exec(acao("resumo_os", json!({}))).await.unwrap();
    assert!(r["texto"].as_str().is_some());
    documentos_pelo_prumo(&app).await;
    exec(acao("arquivar_cliente", json!({ "id": id })))
        .await
        .unwrap();
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM auditoria WHERE entidade='parceiro' AND entidade_id=$1",
    )
    .bind(id)
    .fetch_one(&db)
    .await
    .unwrap();
    assert!(n >= 3, "criar, editar e arquivar auditados: {n}");
    assert!(
        exec(acao("cadastrar_empresa", json!({ "razao_social": "X" })))
            .await
            .is_err()
    );
    comum::apagar_banco(&cfg).await;
}

/// Documentos (1.1): "quais licenças vencem este mês?", o painel e a tela.
async fn documentos_pelo_prumo(app: &eng_erp_nucleo::App) {
    let exec = |a: Value| app.chamar("assistente_executar", json!({ "acao": a }));
    let vence = eng_sistema::db::hoje() + chrono::Days::new(12);
    app.chamar(
        "documento_salvar",
        json!({ "dados": { "tipo": "licenca", "titulo": "Certidão do CREA",
        "alvo": "empresa", "validade": vence } }),
    )
    .await
    .unwrap();
    let r = exec(acao(
        "listar_documentos",
        json!({ "tipo": "licenca", "situacao": "vencendo" }),
    ))
    .await
    .unwrap();
    assert!(
        r["texto"].as_str().unwrap().contains("Certidão do CREA"),
        "{r}"
    );
    let r = exec(acao("documentos_vencendo", json!({}))).await.unwrap();
    assert!(
        r["texto"].as_str().unwrap().contains("Certidão do CREA"),
        "{r}"
    );
    let r = exec(acao("abrir_tela", json!({ "tela": "documentos" })))
        .await
        .unwrap();
    assert_eq!(r["tela"].as_str(), Some("/documentos"));
}
