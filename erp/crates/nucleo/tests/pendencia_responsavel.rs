//! Testes da fase 18 com PostgreSQL de verdade (ver `comum`): de quem é a pendência e o relatório da obra.
//!   [F18-R01] a pendência abre com o responsável da pergunta (o padrão do modelo ou a troca do RT); a fora do
//!            checklist também; na visita seguinte, o RT troca o responsável da que continua; a correção da
//!            inspeção também troca;
//!   [F18-R04] o cadastro da obra guarda "só a parte da obra", e o relatório da obra sai em PDF.
//! Dados fictícios.

mod comum;

use chrono::Days;
use eng_erp_nucleo::App;
use serde_json::{json, Value};

async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// O equipamento numa obra (com "só a parte da obra") desde anteontem. Devolve (equipamento, obra).
async fn preparar(app: &App) -> (i64, i64) {
    let tipo = ok(
        app,
        "equipamento_tipo_salvar",
        json!({ "dados": { "nome": "Elevador da fase 18", "campos": [],
        "checklist": [{ "id": "a", "texto": "Cabo de aço" }, { "id": "b", "texto": "Guarda-corpo do pavimento",
            "responsavel": "obra" }],
        "periodicidade": { "numero": 1, "unidade": "meses" } } }),
    )
    .await;
    let c = ok(
        app,
        "parceiro_salvar",
        json!({ "dados": { "nome": "Locadora Exemplo 18", "cliente": true } }),
    )
    .await;
    let e = ok(
        app,
        "equipamento_salvar",
        json!({ "dados": { "parceiro_id": c["id"], "tipo_id": tipo["id"], "identificacao": "Elevador 18" } }),
    )
    .await;
    let o = ok(
        app,
        "obra_salvar",
        json!({ "dados": { "nome": "Obra Exemplo 18", "relatorio_so_da_obra": true } }),
    )
    .await;
    let id = e["resumo"]["id"].as_i64().unwrap();
    let antes = eng_sistema::db::hoje()
        .checked_sub_days(Days::new(2))
        .unwrap();
    ok(
        app,
        "equipamento_levar",
        json!({ "id": id, "ida": { "obra_id": o["resumo"]["id"], "liberacao_inicial": antes } }),
    )
    .await;
    (id, o["resumo"]["id"].as_i64().unwrap())
}

/// As pendências abertas do equipamento, pelo texto: o responsável de cada uma.
async fn responsaveis(app: &App, equipamento: i64) -> Vec<(String, String)> {
    let e = ok(app, "equipamento_ver", json!({ "id": equipamento })).await;
    let mut l: Vec<(String, String)> = e["pendencias"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["aberta"] == true)
        .map(|p| {
            let quem = p["responsavel"].as_str().unwrap_or("dono").to_string();
            (p["texto"].as_str().unwrap().to_string(), quem)
        })
        .collect();
    l.sort();
    l
}

/// Uma inspeção com as duas perguntas não conformes: o cabo trocado para a obra pelo RT, o guarda-corpo do modelo.
async fn primeira(app: &App, equipamento: i64) -> Value {
    let ontem = eng_sistema::db::hoje()
        .checked_sub_days(Days::new(1))
        .unwrap();
    ok(
        app,
        "inspecao_registrar",
        json!({ "dados": { "uuid": "8f0d4c4e-0000-4000-8000-000000000181", "equipamento_id": equipamento,
        "data": ontem, "pendencias": [],
        "itens": [{ "id": "a", "texto": "Cabo de aço", "resposta": "nao_conforme", "responsavel": "obra" },
                  { "id": "b", "texto": "Guarda-corpo do pavimento", "resposta": "nao_conforme", "responsavel": "obra" }],
        "fora_do_checklist": [{ "texto": "Placa de capacidade", "responsavel": "dono" }] } }),
    )
    .await
}

#[tokio::test]
async fn f18_responsavel_e_relatorio_da_obra() {
    let Some((app, _db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let (equipamento, obra) = preparar(&app).await;
    // [F18-R04] o cadastro da obra guarda a escolha
    let o = ok(&app, "obra_ver", json!({ "id": obra })).await;
    assert_eq!(o["resumo"]["dados"]["relatorio_so_da_obra"], true);
    // [F18-R01] a primeira inspeção abre com o responsável de cada pergunta
    let i = primeira(&app, equipamento).await;
    assert_eq!(
        responsaveis(&app, equipamento).await,
        vec![
            ("Cabo de aço".into(), "obra".into()),
            ("Guarda-corpo do pavimento".into(), "obra".into()),
            ("Placa de capacidade".into(), "dono".into()),
        ]
    );
    // na visita seguinte o RT devolve o cabo ao dono do equipamento (ainda pendente)
    let e = ok(&app, "equipamento_ver", json!({ "id": equipamento })).await;
    let cabo = e["pendencias"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["texto"] == "Cabo de aço")
        .unwrap()["id"]
        .clone();
    ok(
        &app,
        "inspecao_registrar",
        json!({ "dados": { "uuid": "8f0d4c4e-0000-4000-8000-000000000182", "equipamento_id": equipamento,
        "data": eng_sistema::db::hoje(),
        "pendencias": [{ "pendencia_id": cabo, "corrigida": false, "responsavel": "dono" }],
        "itens": [{ "id": "a", "texto": "Cabo de aço", "resposta": "nao_conforme" },
                  { "id": "b", "texto": "Guarda-corpo do pavimento", "resposta": "nao_conforme", "responsavel": "obra" }] } }),
    )
    .await;
    let r = responsaveis(&app, equipamento).await;
    assert!(r.contains(&("Cabo de aço".into(), "dono".into())), "{r:?}");
    // [F18-R04] o relatório da obra da primeira inspeção sai em PDF
    let id = i["resumo"]["id"].as_i64().unwrap();
    let pdf = ok(
        &app,
        "equipamento_inspecao_relatorio_da_obra",
        json!({ "inspecao_id": id }),
    )
    .await;
    assert!(pdf["pdf"]
        .as_str()
        .unwrap()
        .starts_with("data:application/pdf;base64,"));
    assert!(pdf["nome"]
        .as_str()
        .unwrap()
        .starts_with("relatorio-obra-INS-"));
    comum::apagar_banco(&cfg).await;
}
