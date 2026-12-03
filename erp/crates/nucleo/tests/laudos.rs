//! Testes do laudo técnico da fase 12 com PostgreSQL de verdade (ver `comum`):
//!   [F12-R03] a inspeção com uma pendência aberta sugere "apto com restrição", com a pendência como recomendação;
//!   [F12-R01] o laudo emitido tem o número LAU, o PDF nos documentos do cliente (tipo laudo) e a auditoria; emitir
//!             de novo mantém o número e cria a revisão 2 do mesmo documento; o "inapto" sem explicação é recusado;
//!   [F12-R02] o PDF sai pelo laudo padrão, com o número no título e a conclusão; a prévia abre sem gravar;
//!   [F12-R04] o equipamento lista o laudo da inspeção.
//! Dados fictícios.

mod comum;

use base64::Engine;
use chrono::Days;
use eng_erp_nucleo::App;
use serde_json::{json, Value};

async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// Um equipamento numa obra e uma inspeção com uma pergunta não conforme; devolve a inspeção.
async fn inspecao_com_pendencia(app: &App) -> Value {
    let tipo = ok(
        app,
        "equipamento_tipo_salvar",
        json!({ "dados": { "nome": "Betoneira do teste", "campos": [],
            "checklist": [{ "id": "a", "texto": "Proteção da correia" }, { "id": "b", "texto": "Aterramento" }],
            "periodicidade": { "numero": 1, "unidade": "meses" } } }),
    )
    .await;
    let c = ok(
        app,
        "parceiro_salvar",
        json!({ "dados": { "nome": "Locadora Exemplo do Laudo", "cliente": true } }),
    )
    .await;
    let e = ok(
        app,
        "equipamento_salvar",
        json!({ "dados": { "parceiro_id": c["id"], "tipo_id": tipo["id"], "identificacao": "Betoneira 12" } }),
    )
    .await;
    let o = ok(
        app,
        "obra_salvar",
        json!({ "dados": { "nome": "Obra Exemplo 12" } }),
    )
    .await;
    let id = e["resumo"]["id"].as_i64().unwrap();
    let ontem = eng_sistema::db::hoje()
        .checked_sub_days(Days::new(1))
        .unwrap();
    ok(
        app,
        "equipamento_levar",
        json!({ "id": id, "ida": { "obra_id": o["resumo"]["id"], "liberacao_inicial": ontem } }),
    )
    .await;
    ok(
        app,
        "inspecao_registrar",
        json!({ "dados": { "uuid": "8f0d4c4e-0000-4000-8000-000000000012", "equipamento_id": id,
            "data": eng_sistema::db::hoje(), "pendencias": [],
            "itens": [{ "id": "a", "texto": "Proteção da correia", "resposta": "nao_conforme", "observacao": "Sem a tampa" },
                      { "id": "b", "texto": "Aterramento", "resposta": "conforme" }] } }),
    )
    .await
}

/// O texto do PDF de uma revisão do documento.
async fn texto(app: &App, documento_id: &Value, revisao: usize) -> (String, usize) {
    let d = ok(app, "documento_ver", json!({ "id": documento_id })).await;
    let revisoes = d["revisoes"].as_array().unwrap();
    let r = revisoes
        .iter()
        .find(|r| r["revisao"] == revisao)
        .unwrap_or(&revisoes[0]);
    let c = ok(app, "documento_conteudo", json!({ "revisao_id": r["id"] })).await;
    let pdf = base64::engine::general_purpose::STANDARD
        .decode(c["conteudo"].as_str().unwrap())
        .unwrap();
    let doc = lopdf::Document::load_mem(&pdf).unwrap();
    let paginas: Vec<u32> = doc.get_pages().keys().copied().collect();
    (doc.extract_text(&paginas).unwrap(), revisoes.len())
}

/// [F12-R01] a primeira emissão (o número, o documento do cliente, o PDF) e a segunda (o mesmo número, a revisão 2
/// do mesmo documento, com a conclusão nova). Devolve o laudo da primeira.
async fn emissoes(app: &App, iid: &Value, sugestao: &Value) -> Value {
    // [F12-R01] a primeira emissão
    let l = ok(
        app,
        "equipamento_laudo_emitir",
        json!({ "inspecao_id": iid, "dados": sugestao }),
    )
    .await;
    let ano = chrono::Datelike::year(&eng_sistema::db::hoje());
    assert_eq!(l["codigo"], format!("LAU-{ano}-0001"));
    assert_eq!(l["emissoes"], 1);
    let doc = ok(app, "documento_ver", json!({ "id": l["documento_id"] })).await;
    assert_eq!(doc["resumo"]["dados"]["tipo"], "laudo");
    let (t, _) = texto(app, &l["documento_id"], 1).await;
    for esperado in [
        format!("Laudo técnico LAU-{ano}-0001"),
        "APTO COM RESTRIÇÃO".into(),
        "1. Corrigir: Proteção da correia".into(),
        "Betoneira 12".into(),
    ] {
        assert!(t.contains(&esperado), "falta \"{esperado}\" no laudo: {t}");
    }
    // [F12-R01] emitir de novo: o mesmo número, a revisão 2 do mesmo documento
    let inapto = json!({ "conclusao": "inapto", "parecer": "A correia exposta impede a operação.", "recomendacoes": [] });
    let l2 = ok(
        app,
        "equipamento_laudo_emitir",
        json!({ "inspecao_id": iid, "dados": inapto }),
    )
    .await;
    assert_eq!(
        (
            l2["codigo"].clone(),
            l2["emissoes"].clone(),
            l2["documento_id"].clone()
        ),
        (l["codigo"].clone(), json!(2), l["documento_id"].clone())
    );
    let (t2, revisoes) = texto(app, &l["documento_id"], 2).await;
    assert_eq!(revisoes, 2, "nada é apagado: as duas revisões ficam");
    assert!(
        t2.contains("INAPTO") && t2.contains("A correia exposta"),
        "{t2}"
    );
    l
}

#[tokio::test]
async fn f12_laudo_tecnico() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let i = inspecao_com_pendencia(&app).await;
    let iid = i["resumo"]["id"].clone();
    // [F12-R03] a sugestão
    let tela = ok(
        &app,
        "equipamento_laudo_da_inspecao",
        json!({ "inspecao_id": iid }),
    )
    .await;
    assert!(tela["laudo"].is_null());
    assert_eq!(tela["sugestao"]["conclusao"], "apto_com_restricao");
    assert_eq!(
        tela["sugestao"]["recomendacoes"],
        json!(["Corrigir: Proteção da correia"])
    );
    // [F12-R02] a prévia abre e não grava
    let previa = ok(
        &app,
        "equipamento_laudo_previa",
        json!({ "inspecao_id": iid, "dados": tela["sugestao"] }),
    )
    .await;
    assert!(previa
        .as_str()
        .unwrap()
        .starts_with("data:application/pdf;base64,"));
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM equipamento.laudo")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(n, 0, "a prévia não grava");
    // [F12-R01] o inapto sem explicação é recusado
    let vazio = json!({ "conclusao": "inapto", "parecer": " ", "recomendacoes": ["  "] });
    assert!(app
        .chamar(
            "equipamento_laudo_emitir",
            json!({ "inspecao_id": iid, "dados": vazio })
        )
        .await
        .is_err());
    let l = emissoes(&app, &iid, &tela["sugestao"]).await;
    // [F12-R04] a lista do equipamento
    let lista = ok(
        &app,
        "equipamento_laudo_listar",
        json!({ "equipamento_id": i["resumo"]["equipamento_id"] }),
    )
    .await;
    assert_eq!(lista.as_array().unwrap().len(), 1);
    assert_eq!(lista[0]["dados"]["conclusao"], "inapto");
    let tela = ok(
        &app,
        "equipamento_laudo_da_inspecao",
        json!({ "inspecao_id": iid }),
    )
    .await;
    assert_eq!(tela["laudo"]["codigo"], l["codigo"]);
    // a auditoria das duas emissões
    let a: i64 = sqlx::query_scalar("SELECT count(*) FROM auditoria WHERE entidade = 'laudo'")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(a, 2);
    comum::apagar_banco(&cfg).await;
}
