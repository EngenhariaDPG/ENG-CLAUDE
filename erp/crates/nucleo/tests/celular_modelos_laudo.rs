//! Testes da fase 16 com PostgreSQL de verdade (ver `comum`): o que o Eng Campo cria além das inspeções.
//!   [F16-R03] o modelo de checklist novo, o tipo novo que usa esse modelo e o equipamento desse tipo, tudo com
//!            os ids provisórios do celular; a correção do modelo novo no mesmo lote;
//!   [F16-R02] o laudo do celular recebe o número do ERP (LAU-ano-0001); o segundo laudo da mesma inspeção é
//!            uma nova emissão, com uma nova revisão do PDF;
//!   [F16-R01] a cópia do celular leva o histórico (a inspeção e o laudo, com o PDF), os laudos inteiros, todos
//!            os modelos em uso e os temas.
//! Dados fictícios.

mod comum;

use chrono::Days;
use eng_erp_equipamentos::mudancas::MudancaRecebida;
use eng_erp_equipamentos::{campo_dados, mudancas_servico};
use eng_erp_nucleo::App;
use serde_json::{json, Value};

const UUID: &str = "8f0d4c4e-0000-4000-8000-000000000160";

async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// Uma mudança como o celular manda.
fn mudanca(uuid: &str, tipo: &str, dados: Value) -> MudancaRecebida {
    serde_json::from_value(json!({ "uuid": uuid, "feita_em": "2026-12-10T09:00:00", "mudanca": { "tipo": tipo, "dados": dados } }))
        .unwrap()
}

/// O cliente, o equipamento numa obra desde ontem e a inspeção com uma pergunta não conforme.
/// Devolve (cliente, equipamento).
async fn preparar(app: &App) -> (i64, i64) {
    let tipo = ok(
        app,
        "equipamento_tipo_salvar",
        json!({ "dados": { "nome": "Elevador do teste", "campos": [],
        "checklist": [{ "id": "a", "texto": "Cabo de aço" }],
        "periodicidade": { "numero": 1, "unidade": "meses" } } }),
    )
    .await;
    let c = ok(
        app,
        "parceiro_salvar",
        json!({ "dados": { "nome": "Locadora Exemplo Ltda", "cliente": true } }),
    )
    .await;
    let e = ok(
        app,
        "equipamento_salvar",
        json!({ "dados": { "parceiro_id": c["id"], "tipo_id": tipo["id"], "identificacao": "Elevador 16" } }),
    )
    .await;
    let o = ok(
        app,
        "obra_salvar",
        json!({ "dados": { "nome": "Obra Exemplo 16" } }),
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
        json!({ "dados": { "uuid": UUID, "equipamento_id": id, "data": eng_sistema::db::hoje(), "pendencias": [],
        "itens": [{ "id": "a", "texto": "Cabo de aço", "resposta": "nao_conforme" }] } }),
    )
    .await;
    (c["id"].as_i64().unwrap(), id)
}

/// O laudo que o celular sugere para a inspeção com pendência.
fn laudo(uuid: &str, equipamento: i64, parecer: &str) -> MudancaRecebida {
    mudanca(
        uuid,
        "laudo",
        json!({ "equipamento": equipamento, "inspecao_uuid": UUID,
        "dados": { "conclusao": "apto_com_restricao", "parecer": parecer, "recomendacoes": ["Cabo de aço"] } }),
    )
}

/// O lote do celular: o modelo novo, a correção dele, o tipo novo, o equipamento desse tipo e o laudo.
fn lote(cliente: i64, equipamento: i64) -> Vec<MudancaRecebida> {
    let modelo = |nome: &str, perguntas: Value| json!({ "nome": nome, "itens": perguntas });
    vec![
        mudanca(
            "m-1",
            "modelo_novo",
            json!({ "local_id": -10, "dados": modelo("Plataforma do celular", json!([{ "id": "p1", "texto": "Piso" }])) }),
        ),
        mudanca(
            "m-2",
            "modelo_editado",
            json!({ "modelo": -10, "dados": modelo("Plataforma do celular",
                json!([{ "id": "p1", "texto": "Piso" }, { "id": "p2", "texto": "Guarda-corpo" }])) }),
        ),
        mudanca(
            "m-3",
            "tipo_novo",
            json!({ "local_id": -11, "dados": { "nome": "Plataforma elevatória", "campos": [], "checklist": [],
            "periodicidade": { "numero": 6, "unidade": "meses" }, "modelo_id": -10 } }),
        ),
        mudanca(
            "m-4",
            "equipamento_novo",
            json!({ "local_id": -12, "equipamento": { "cliente": cliente, "tipo_id": -11,
            "identificacao": "Plataforma 1", "fabricante": null, "modelo": null, "numero_serie": null,
            "capacidade": null, "observacoes": null } }),
        ),
        laudo("m-5", equipamento, "Apto com a troca do cabo."),
    ]
}

/// [F16-R03] o modelo, o tipo e o equipamento depois de aceitos, com os ids do ERP no lugar dos provisórios.
async fn modelos(app: &App, db: &eng_sistema::db::Db) {
    let d = campo_dados::montar(db).await.unwrap();
    let m = d
        .modelos
        .iter()
        .find(|m| m.dados.nome == "Plataforma do celular")
        .expect("o modelo novo vai para o celular mesmo antes de ter tipo");
    assert_eq!(m.dados.itens.len(), 2, "a correção do mesmo lote valeu");
    let t = d
        .tipos
        .iter()
        .find(|t| t.dados.nome == "Plataforma elevatória")
        .unwrap();
    assert_eq!(t.dados.modelo_id, Some(m.id), "o tipo usa o modelo do ERP");
    assert!(d
        .equipamentos
        .iter()
        .any(|e| e.resumo.identificacao == "Plataforma 1" && e.resumo.tipo_id == t.id));
    // o tema guardado com as cores do relatório do modelo vai para o editor do celular
    let r = serde_json::to_value(&m.dados.relatorio).unwrap();
    ok(
        app,
        "equipamento_tema_salvar",
        json!({ "nome": "Tema do teste", "dados": { "cor": r["cor"], "titulos": r["titulos"],
        "subtitulos": r["subtitulos"], "texto": r["texto"] } }),
    )
    .await;
}

/// [F16-R01] [F16-R02] o laudo numerado, a segunda emissão e o histórico na cópia do celular.
async fn laudos(db: &eng_sistema::db::Db, equipamento: i64) {
    let d = campo_dados::montar(db).await.unwrap();
    let ano = eng_sistema::db::hoje().format("%Y");
    let l = d
        .laudos
        .iter()
        .find(|l| l.inspecao_uuid == UUID)
        .expect("o laudo vai para o celular");
    assert_eq!(l.laudo.codigo, format!("LAU-{ano}-0001"));
    assert_eq!(l.laudo.emissoes, 2, "o segundo laudo é uma nova emissão");
    assert_eq!(l.laudo.dados.parecer, "Apto, cabo trocado.");
    let doc: Vec<_> = d
        .historico
        .iter()
        .filter(|h| h.equipamento_id == equipamento)
        .collect();
    assert!(doc
        .iter()
        .any(|h| h.tipo == "laudo" && h.codigo == l.laudo.codigo && h.revisao_id.is_some()));
    assert!(doc
        .iter()
        .any(|h| h.tipo == "inspecao" && h.inspecao_uuid == UUID && h.revisao_id.is_some()));
    assert!(d.temas.iter().any(|t| t.nome == "Tema do teste"));
}

#[tokio::test]
async fn f16_o_que_o_celular_cria() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let (cliente, equipamento) = preparar(&app).await;
    assert_eq!(
        mudancas_servico::receber(&db, lote(cliente, equipamento))
            .await
            .unwrap(),
        5
    );
    let tudo = ok(&app, "campo_mudancas_aceitar_tudo", json!({})).await;
    assert!(tudo["falharam"].as_array().unwrap().is_empty(), "{tudo}");
    modelos(&app, &db).await;
    // o celular corrige o laudo: o mesmo número, outra emissão
    mudancas_servico::receber(&db, vec![laudo("m-6", equipamento, "Apto, cabo trocado.")])
        .await
        .unwrap();
    let tudo = ok(&app, "campo_mudancas_aceitar_tudo", json!({})).await;
    assert!(tudo["falharam"].as_array().unwrap().is_empty(), "{tudo}");
    laudos(&db, equipamento).await;
    comum::apagar_banco(&cfg).await;
}
