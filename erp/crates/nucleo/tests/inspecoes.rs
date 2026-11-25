//! Testes das inspeções da fase 8 com PostgreSQL de verdade (ver `comum`):
//!   [F8-R05] o item não conforme abre uma pendência; ela volta na inspeção seguinte; "ainda pendente"
//!            continua e "corrigido" fecha; a ficha do equipamento mostra as abertas com a data;
//!   [F8-R07] a mesma inspeção (o mesmo `uuid`) entra uma vez só, com a auditoria na mesma transação;
//!   [F8-R04] os itens da inspeção viram o checklist do equipamento; as fotos ficam no cofre;
//!   [F8-R02] a próxima inspeção conta da última feita; a arquivada não conta;
//!   [F8-R08] o PDF de cada inspeção fica nos documentos da locadora;
//!   [F8-R03] o painel do Hoje e o calendário mostram a atrasada.
//! Dados fictícios.

mod comum;

use chrono::{Days, Months, NaiveDate};
use eng_erp_nucleo::App;
use serde_json::{json, Value};

/// Uma foto PNG de 1×1 (fictícia).
const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

fn dia(desvio: i64) -> NaiveDate {
    let h = eng_sistema::db::hoje();
    if desvio >= 0 {
        h.checked_add_days(Days::new(desvio as u64)).unwrap()
    } else {
        h.checked_sub_days(Days::new((-desvio) as u64)).unwrap()
    }
}

/// Um elevador da locadora numa obra, liberado há 40 dias, a cada 1 mês; devolve o id.
async fn elevador_na_obra(app: &App) -> i64 {
    let c = ok(
        app,
        "parceiro_salvar",
        json!({ "dados": { "nome": "Locadora Exemplo da Fase 8", "cliente": true } }),
    )
    .await;
    let tipos = ok(app, "equipamento_tipo_listar", json!({})).await;
    let e = ok(
        app,
        "equipamento_salvar",
        json!({ "dados": { "parceiro_id": c["id"], "tipo_id": tipos[0]["id"],
        "identificacao": "Elevador 1" } }),
    )
    .await;
    let o = ok(
        app,
        "obra_salvar",
        json!({ "dados": { "nome": "Obra Exemplo", "construtora": "Construtora Exemplo" } }),
    )
    .await;
    let id = e["resumo"]["id"].as_i64().unwrap();
    ok(
        app,
        "equipamento_levar",
        json!({ "id": id, "ida": { "obra_id": o["resumo"]["id"], "liberacao_inicial": dia(-40) } }),
    )
    .await;
    id
}

fn item(id: &str, texto: &str, resposta: &str) -> Value {
    json!({ "id": id, "texto": texto, "resposta": resposta })
}

#[tokio::test]
async fn f8_inspecoes_e_pendencias() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let id = elevador_na_obra(&app).await;
    let comeco = ok(&app, "inspecao_comecar", json!({ "equipamento_id": id })).await;
    assert!(
        comeco["checklist"].as_array().unwrap().len() >= 5,
        "a primeira começa pelo modelo do tipo"
    );
    assert_eq!(
        comeco["equipamento"]["situacao"], "atrasada",
        "liberado há 40 dias, a cada mês"
    );

    painel_e_agenda(&app, id).await;
    let foto = foto(&app).await;
    let e = primeira_inspecao(&app, id, foto).await;
    segunda_inspecao(&app, id, &e).await;
    auditoria(&db, id).await;
    comum::apagar_banco(&cfg).await;
}

/// [F8-R04] a foto entra no cofre antes da inspeção; só imagens.
async fn foto(app: &App) -> Value {
    let foto = ok(
        app,
        "inspecao_foto_guardar",
        json!({ "nome": "IMG_1.PNG", "conteudo": format!("data:image/png;base64,{PNG}") }),
    )
    .await;
    assert_eq!(foto["sha256"].as_str().unwrap().len(), 64);
    assert!(ok(app, "inspecao_foto", json!({ "foto": foto }))
        .await
        .as_str()
        .unwrap()
        .starts_with("data:image/png;base64,"));
    assert!(app
        .chamar(
            "inspecao_foto_guardar",
            json!({ "nome": "x.exe", "conteudo": PNG })
        )
        .await
        .is_err());

    foto
}

/// [F8-R05] [F8-R07] [F8-R04] [F8-R02] a primeira inspeção, há 5 dias; devolve a ficha do equipamento.
async fn primeira_inspecao(app: &App, id: i64, foto: Value) -> Value {
    // a primeira inspeção, há 5 dias: dois itens não conformes abrem pendências
    let mut c2 = item("c2", "Cabo de aço da porta", "nao_conforme");
    c2["observacao"] = json!("Fios partidos perto do tambor");
    c2["fotos"] = json!([foto]);
    let primeira = json!({ "uuid": "celular-0001", "equipamento_id": id, "data": dia(-5).to_string(),
        "itens": [item("c1", "Cremalheira lubrificada", "nao_conforme"), c2, item("", "Placa de capacidade", "conforme")] });
    let i1 = ok(app, "inspecao_registrar", json!({ "dados": primeira })).await;
    assert_eq!(i1["pendencias_novas"].as_array().unwrap().len(), 2);
    assert_eq!(
        (
            i1["resumo"]["conformes"].as_i64(),
            i1["resumo"]["nao_conformes"].as_i64()
        ),
        (Some(1), Some(2))
    );

    // [F8-R07] a sincronia manda de novo: não duplica
    let de_novo = ok(app, "inspecao_registrar", json!({ "dados": primeira })).await;
    assert_eq!(de_novo["resumo"]["id"], i1["resumo"]["id"]);
    relatorio_no_documento(app, &i1).await;

    // [F8-R04] [F8-R02] os itens viraram o checklist; a próxima conta da última (há 5 dias + 1 mês)
    let e = ok(app, "equipamento_ver", json!({ "id": id })).await;
    let textos: Vec<_> = e["checklist"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["texto"].as_str().unwrap())
        .collect();
    assert_eq!(
        textos,
        [
            "Cremalheira lubrificada",
            "Cabo de aço da porta",
            "Placa de capacidade"
        ]
    );
    assert_eq!(e["checklist"][2]["id"], "c3", "o item sem id ganhou um");
    let mes = dia(-5)
        .checked_add_months(Months::new(1))
        .unwrap()
        .to_string();
    assert_eq!(e["resumo"]["proxima"], json!(mes));
    let abertas: Vec<_> = e["pendencias"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["aberta"] == true)
        .collect();
    assert_eq!(abertas.len(), 2);
    assert_eq!(abertas[0]["aberta_em"], json!(dia(-5).to_string()));

    e
}

/// [F8-R05] a segunda inspeção: as pendências voltam; uma é corrigida, a outra ainda pendente.
async fn segunda_inspecao(app: &App, id: i64, ficha: &Value) {
    let comeco = ok(app, "inspecao_comecar", json!({ "equipamento_id": id })).await;
    let pend = comeco["pendencias"].as_array().unwrap();
    assert_eq!(
        pend.len(),
        2,
        "as abertas voltam no começo da inspeção seguinte"
    );
    let (lubrificar, cabo) = (pend[0]["id"].clone(), pend[1]["id"].clone());
    let segunda = json!({ "uuid": "celular-0002", "equipamento_id": id, "data": dia(0).to_string(),
        "itens": [item("c1", "Cremalheira lubrificada", "conforme"), item("c2", "Cabo de aço da porta", "nao_conforme"),
                  item("c3", "Placa de capacidade", "conforme")],
        "pendencias": [ { "pendencia_id": lubrificar, "corrigida": true, "observacao": "Lubrificada" },
                        { "pendencia_id": cabo, "corrigida": false, "observacao": "A locadora pediu o cabo" } ] });
    let i2 = ok(app, "inspecao_registrar", json!({ "dados": segunda })).await;
    assert_eq!(i2["pendencias_corrigidas"].as_array().unwrap().len(), 1);
    assert_eq!(
        i2["pendencias_continuam"][0]["texto"],
        "Cabo de aço da porta"
    );
    assert!(
        i2["pendencias_novas"].as_array().unwrap().is_empty(),
        "o cabo não abre outra pendência"
    );

    let e = ok(app, "equipamento_ver", json!({ "id": id })).await;
    let abertas: Vec<_> = e["pendencias"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["aberta"] == true)
        .collect();
    assert_eq!(abertas.len(), 1);
    assert_eq!(
        abertas[0]["historico"].as_array().unwrap().len(),
        2,
        "abriu e continuou"
    );
    assert_eq!(e["inspecoes"].as_array().unwrap().len(), 2);
    assert_ne!(
        e["resumo"]["proxima"], ficha["resumo"]["proxima"],
        "a próxima conta da última"
    );

    // [F8-R02] arquivar a última volta o prazo para a anterior
    ok(
        app,
        "inspecao_arquivar",
        json!({ "id": i2["resumo"]["id"], "arquivar": true }),
    )
    .await;
    let e = ok(app, "equipamento_ver", json!({ "id": id })).await;
    assert_eq!(e["resumo"]["proxima"], ficha["resumo"]["proxima"]);
    // a inspeção fora da obra (antes da entrada) é recusada
    let fora = json!({ "uuid": "celular-0003", "equipamento_id": id, "data": dia(-60).to_string(),
        "itens": [item("c1", "Cremalheira lubrificada", "conforme")] });
    assert!(app
        .chamar("inspecao_registrar", json!({ "dados": fora }))
        .await
        .is_err());
}

/// [F8-R08] o PDF da inspeção ficou nos documentos da locadora, tipo relatório, com o código da inspeção.
async fn relatorio_no_documento(app: &App, i: &Value) {
    let documento = i["resumo"]["documento_id"]
        .as_i64()
        .expect("a inspeção tem o documento");
    let d = ok(app, "documento_ver", json!({ "id": documento })).await;
    assert_eq!(d["resumo"]["dados"]["tipo"], "relatorio");
    assert_eq!(d["resumo"]["dados"]["alvo"], "parceiro");
    assert_eq!(d["resumo"]["dados"]["numero"], i["resumo"]["codigo"]);
    let revisao = d["revisoes"][0]["id"].clone();
    let c = ok(app, "documento_conteudo", json!({ "revisao_id": revisao })).await;
    assert_eq!(c["tipo"], "application/pdf");
    use base64::Engine;
    let pdf = base64::engine::general_purpose::STANDARD
        .decode(c["conteudo"].as_str().unwrap())
        .unwrap();
    assert!(
        pdf.starts_with(b"%PDF-1.5") && pdf.len() > 1000,
        "o PDF de verdade ({} bytes)",
        pdf.len()
    );
}

/// [F8-R03] o painel do Hoje e o calendário: a atrasada aparece hoje, em vermelho.
async fn painel_e_agenda(app: &App, id: i64) {
    let p = ok(app, "inspecao_painel", json!({})).await;
    assert_eq!(p["aviso_dias"], 7);
    assert_eq!(p["atrasadas"][0]["id"].as_i64(), Some(id));
    let ev = ok(
        app,
        "inspecao_agenda",
        json!({ "de": dia(-3).to_string(), "ate": dia(3).to_string() }),
    )
    .await;
    let hoje = &ev.as_array().unwrap()[0];
    assert_eq!(
        (hoje["data"].clone(), hoje["situacao"].clone()),
        (json!(dia(0).to_string()), json!("atrasada"))
    );
    let longo = json!({ "de": dia(0).to_string(), "ate": dia(90).to_string() });
    assert!(
        app.chamar("inspecao_agenda", longo).await.is_err(),
        "até dois meses"
    );
}

/// [F8-R07] cada gravação deixou a auditoria.
async fn auditoria(db: &sqlx::PgPool, id: i64) {
    let n = |sql: &'static str| {
        let db = db.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .fetch_one(&db)
                .await
                .unwrap()
        }
    };
    assert_eq!(
        n("SELECT count(*) FROM auditoria WHERE entidade='inspecao' AND acao='registrar'").await,
        2
    );
    assert_eq!(
        n("SELECT count(*) FROM auditoria WHERE entidade='pendencia' AND acao='abrir'").await,
        2
    );
    assert_eq!(
        n("SELECT count(*) FROM auditoria WHERE entidade='pendencia' AND acao='corrigir'").await,
        1
    );
    assert_eq!(
        n("SELECT count(*) FROM auditoria WHERE entidade='pendencia' AND acao='continuar'").await,
        1
    );
    let checklist: i64 = sqlx::query_scalar("SELECT count(*) FROM auditoria WHERE entidade='equipamento' AND entidade_id=$1 AND acao='checklist'")
        .bind(id)
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(checklist, 2);
}
