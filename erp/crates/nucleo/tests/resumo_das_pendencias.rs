//! Testes da fase 14 com PostgreSQL de verdade (ver `comum`):
//!   [F14-R01] o PDF da inspeção fecha com o resumo das pendências em aberto; a migração 0018 põe o bloco nos
//!            modelos gravados, antes das assinaturas, uma vez só;
//!   [F14-R02] a pendência fora do checklist abre com a inspeção, com a categoria antes do texto e a auditoria;
//!            na inspeção seguinte ela está entre as abertas e fecha como as outras.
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

/// Um equipamento de duas perguntas numa obra desde ontem; devolve o id.
async fn equipamento_na_obra(app: &App) -> i64 {
    let tipo = ok(
        app,
        "equipamento_tipo_salvar",
        json!({ "dados": { "nome": "Balancim do teste", "campos": [],
            "checklist": [{ "id": "a", "texto": "Cabo de aço" }, { "id": "b", "texto": "Trava-quedas" }],
            "periodicidade": { "numero": 1, "unidade": "meses" } } }),
    )
    .await;
    let c = ok(
        app,
        "parceiro_salvar",
        json!({ "dados": { "nome": "Locadora Exemplo da Fase 14", "cliente": true } }),
    )
    .await;
    let e = ok(
        app,
        "equipamento_salvar",
        json!({ "dados": { "parceiro_id": c["id"], "tipo_id": tipo["id"], "identificacao": "Balancim 14" } }),
    )
    .await;
    let o = ok(
        app,
        "obra_salvar",
        json!({ "dados": { "nome": "Obra Exemplo 14" } }),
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
    id
}

/// O texto de todas as páginas do PDF de um documento.
async fn texto_do_pdf(app: &App, documento_id: &Value) -> String {
    let d = ok(app, "documento_ver", json!({ "id": documento_id })).await;
    let r = &d["revisoes"][0];
    let c = ok(app, "documento_conteudo", json!({ "revisao_id": r["id"] })).await;
    let pdf = base64::engine::general_purpose::STANDARD
        .decode(c["conteudo"].as_str().unwrap())
        .unwrap();
    let doc = lopdf::Document::load_mem(&pdf).unwrap();
    let paginas: Vec<u32> = doc.get_pages().keys().copied().collect();
    doc.extract_text(&paginas).unwrap()
}

/// [F14-R02] [F14-R01] a primeira inspeção: a pergunta "a" não conforme e uma pendência fora do checklist.
async fn primeira(app: &App, id: i64) -> Value {
    let i = ok(
        app,
        "inspecao_registrar",
        json!({ "dados": { "uuid": "8f0d4c4e-0000-4000-8000-000000000141", "equipamento_id": id,
            "data": eng_sistema::db::hoje(), "pendencias": [],
            "itens": [{ "id": "a", "texto": "Cabo de aço", "resposta": "nao_conforme" },
                      { "id": "b", "texto": "Trava-quedas", "resposta": "conforme" }],
            "fora_do_checklist": [{ "texto": "Corrimão solto", "categoria": "Guarda-corpo", "observacao": "Lado da rua" }] } }),
    )
    .await;
    let novas: Vec<&str> = i["pendencias_novas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["texto"].as_str().unwrap())
        .collect();
    assert_eq!(novas, ["Cabo de aço", "Guarda-corpo: Corrimão solto"]);
    // [F14-R01] o PDF fecha com o resumo das duas
    let t = texto_do_pdf(app, &i["resumo"]["documento_id"]).await;
    let resumo = &t[t.rfind("Resumo das pendências").expect(&t)..];
    assert!(
        resumo.contains("1. Cabo de aço") && resumo.contains("2. Guarda-corpo: Corrimão solto"),
        "{resumo}"
    );
    i
}

#[tokio::test]
async fn f14_r02_pendencia_fora_do_checklist_e_resumo() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let id = equipamento_na_obra(&app).await;
    primeira(&app, id).await;
    let auditadas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM auditoria WHERE entidade = 'pendencia' AND acao = 'abrir'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(auditadas, 2);
    // [F14-R02] na inspeção seguinte ela está entre as abertas e fecha como as outras
    let comeco = ok(&app, "inspecao_comecar", json!({ "equipamento_id": id })).await;
    let fora = comeco["pendencias"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["texto"] == "Guarda-corpo: Corrimão solto")
        .unwrap_or_else(|| panic!("{comeco}"));
    let i = ok(
        &app,
        "inspecao_registrar",
        json!({ "dados": { "uuid": "8f0d4c4e-0000-4000-8000-000000000142", "equipamento_id": id,
            "data": eng_sistema::db::hoje(),
            "pendencias": [{ "pendencia_id": fora["id"], "corrigida": true }],
            "itens": [{ "id": "a", "texto": "Cabo de aço", "resposta": "conforme" },
                      { "id": "b", "texto": "Trava-quedas", "resposta": "conforme" }] } }),
    )
    .await;
    assert_eq!(
        i["pendencias_corrigidas"][0]["texto"],
        "Guarda-corpo: Corrimão solto"
    );
    comum::apagar_banco(&cfg).await;
}

/// [F14-R01] a migração 0018 põe o resumo antes das assinaturas nos modelos gravados, uma vez só.
#[tokio::test]
async fn f14_r01_migracao_dos_modelos_gravados() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let m = ok(
        &app,
        "equipamento_modelo_usar_pronto",
        json!({ "chave": "balancim" }),
    )
    .await;
    // o modelo como era gravado antes da 1.16: sem o bloco
    sqlx::query(
        "UPDATE equipamento.modelo_checklist SET dados = jsonb_set(dados, '{relatorio,blocos}', \
         (SELECT jsonb_agg(b) FROM jsonb_array_elements(dados->'relatorio'->'blocos') b \
          WHERE b->>'bloco' <> 'resumo_pendencias')) WHERE id = $1",
    )
    .bind(m["id"].as_i64().unwrap())
    .execute(&db)
    .await
    .unwrap();
    let migracao = include_str!("../../../migrations/0018_resumo_das_pendencias.sql");
    for _ in 0..2 {
        sqlx::raw_sql(migracao).execute(&db).await.unwrap();
    }
    let depois = ok(&app, "equipamento_modelo_ver", json!({ "id": m["id"] })).await;
    let blocos: Vec<&str> = depois["dados"]["relatorio"]["blocos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["bloco"].as_str().unwrap())
        .collect();
    assert_eq!(
        blocos.iter().filter(|b| **b == "resumo_pendencias").count(),
        1,
        "{blocos:?}"
    );
    assert_eq!(
        &blocos[blocos.len() - 2..],
        ["resumo_pendencias", "assinaturas"]
    );
    comum::apagar_banco(&cfg).await;
}
