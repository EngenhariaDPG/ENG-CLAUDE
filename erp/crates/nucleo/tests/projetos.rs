//! Testes da 1.2 (projetos) com PostgreSQL de verdade (ver `comum`): a ficha, ligar o orçamento e ver
//! o contrato e as OS dele entrarem sozinhos, a recusa do item de outro cliente ou já ligado, o
//! cronograma com o caminho crítico e a linha de base, a situação, os documentos do projeto, o
//! resultado (sem o Financeiro), o painel e a auditoria. Dados fictícios.

mod comum;

use eng_erp_nucleo::App;
use serde_json::{json, Value};

/// Um cliente com o nome dado; devolve o id.
async fn cliente(app: &App, nome: &str) -> i64 {
    let c = app
        .chamar(
            "parceiro_salvar",
            json!({ "dados": { "nome": nome, "cliente": true } }),
        )
        .await
        .unwrap();
    c["id"].as_i64().unwrap()
}

/// Um orçamento aceito de um laudo a R$ 3.000 para o cliente; devolve o id.
async fn orcamento_aceito(app: &App, cli: i64) -> i64 {
    let mut o = app.chamar("orcamento_novo", json!({})).await.unwrap();
    o["parceiro_id"] = json!(cli);
    o["titulo"] = json!("Inspeção NR-13");
    o["opcoes"][0]["itens"] = json!([ { "descricao": "Laudo NR-13", "quantidade": "1", "preco_unitario": "3000",
        "documentos": [ { "nome": "Laudo NR-13", "tipo": "gera" } ] } ]);
    let o = app
        .chamar("orcamento_salvar", json!({ "dados": o }))
        .await
        .unwrap();
    app.chamar(
        "orcamento_aceitar",
        json!({ "id": o["id"], "aceite": { "opcao": 0, "por": "Ana" } }),
    )
    .await
    .unwrap();
    o["id"].as_i64().unwrap()
}

/// O contrato do orçamento aceito, gravado em rascunho; devolve o contrato.
async fn contrato_do(app: &App, orc: i64) -> Value {
    let mut d = app
        .chamar("contrato_do_orcamento", json!({ "orcamento_id": orc }))
        .await
        .unwrap();
    d["parcelas_avulsas"] =
        json!([ { "descricao": "Na entrega", "valor": "3000", "vencimento": "2026-12-18" } ]);
    app.chamar("contrato_salvar", json!({ "dados": d }))
        .await
        .unwrap()
}

/// Os itens do projeto: (tipo, ligado à mão).
fn itens(p: &Value) -> Vec<(String, bool)> {
    p["itens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            (
                i["tipo"].as_str().unwrap().to_string(),
                i["ligado"].as_bool().unwrap(),
            )
        })
        .collect()
}

#[tokio::test]
async fn cliente_projeto_e_tudo_dentro() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let cli = cliente(&app, "Condomínio Exemplo").await;
    let p = app
        .chamar("projeto_salvar", json!({ "dados": { "parceiro_id": cli, "titulo": "Inspeção da caldeira 2",
            "inicio": "2026-11-16", "entrega_prevista": "2026-12-18", "valor_previsto": "3000", "calendario": "uteis" } }))
        .await
        .unwrap();
    let id = p["resumo"]["id"].as_i64().unwrap();
    assert!(p["resumo"]["codigo"].as_str().unwrap().starts_with("PRJ-"));
    assert_eq!(p["resumo"]["status"], "planejado");

    // liga o orçamento; o contrato e a OS que vêm dele entram sozinhos
    let orc = orcamento_aceito(&app, cli).await;
    app.chamar(
        "projeto_ligar",
        json!({ "id": id, "tipo": "orcamento", "alvo_id": orc }),
    )
    .await
    .unwrap();
    let ct = contrato_do(&app, orc).await;
    app.chamar("contrato_ativar", json!({ "id": ct["id"] }))
        .await
        .unwrap(); // só o ativo conta no contratado
    let os = app
        .chamar(
            "os_salvar",
            json!({ "dados": { "parceiro_id": cli, "titulo": "Ensaio", "contrato_id": ct["id"] } }),
        )
        .await
        .unwrap();
    let p = app
        .chamar("projeto_ver", json!({ "id": id }))
        .await
        .unwrap();
    assert_eq!(
        itens(&p),
        [
            ("contrato".into(), false),
            ("orcamento".into(), true),
            ("os".into(), false)
        ]
    );
    let de = app
        .chamar("projeto_de", json!({ "tipo": "os", "id": os["id"] }))
        .await
        .unwrap();
    assert_eq!(de["id"].as_i64(), Some(id), "a OS sabe de que projeto é");

    recusas_de_ligacao(&app, id, cli, ct["id"].as_i64().unwrap()).await;
    cronograma_e_situacao(&app, id).await;
    documentos_e_resultado(&app, id).await;

    let acoes: Vec<String> = sqlx::query_scalar(
        "SELECT acao FROM auditoria WHERE entidade='projeto' AND entidade_id=$1 ORDER BY id",
    )
    .bind(id)
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        acoes,
        [
            "criar",
            "ligar",
            "cronograma",
            "linha_de_base",
            "em_andamento",
            "pausado"
        ]
    );
    db.close().await;
    comum::apagar_banco(&cfg).await;
}

/// Item de outro cliente, item já no projeto, item que veio de outro e projeto do contrato.
async fn recusas_de_ligacao(app: &App, id: i64, cli: i64, contrato: i64) {
    let outro = cliente(app, "Indústria Exemplo").await;
    let alheio = orcamento_aceito(app, outro).await;
    let e = app
        .chamar(
            "projeto_ligar",
            json!({ "id": id, "tipo": "orcamento", "alvo_id": alheio }),
        )
        .await;
    assert!(e.unwrap_err().to_string().contains("outro cliente"));
    let e = app
        .chamar(
            "projeto_ligar",
            json!({ "id": id, "tipo": "contrato", "alvo_id": contrato }),
        )
        .await;
    assert!(e.unwrap_err().to_string().contains("Já está neste projeto"));
    let e = app
        .chamar(
            "projeto_desligar",
            json!({ "id": id, "tipo": "contrato", "alvo_id": contrato }),
        )
        .await;
    assert!(
        e.is_err(),
        "o contrato veio do orçamento: desliga-se o orçamento"
    );
    assert!(app
        .chamar("projeto_do_contrato", json!({ "contrato_id": contrato }))
        .await
        .is_err());
    // outro contrato, solto: vira projeto próprio
    let solto = orcamento_aceito(app, cli).await;
    let c2 = contrato_do(app, solto).await;
    let p2 = app
        .chamar("projeto_do_contrato", json!({ "contrato_id": c2["id"] }))
        .await
        .unwrap();
    assert_eq!(p2["resumo"]["dados"]["titulo"], "Inspeção NR-13");
    assert_eq!(itens(&p2), [("contrato".into(), true)]);
}

/// O cronograma (caminho crítico, linha de base) e a situação com o motivo.
async fn cronograma_e_situacao(app: &App, id: i64) {
    let e = |id: u32, nome: &str, dur: i32, dep: &[u32]| {
        json!({ "id": id, "nome": nome, "duracao": dur,
                "depende_de": dep.iter().map(|d| json!({ "etapa": d })).collect::<Vec<_>>() })
    };
    let etapas = json!([
        e(1, "Vistoria", 2, &[]),
        e(2, "Ensaio", 3, &[1]),
        e(3, "Fotos", 1, &[1]),
        e(4, "Laudo", 2, &[2, 3]),
        e(5, "Entrega", 0, &[4])
    ]);
    let circulo = json!([e(1, "A", 1, &[2]), e(2, "B", 1, &[1])]);
    assert!(app
        .chamar("projeto_cronograma", json!({ "id": id, "etapas": circulo }))
        .await
        .is_err());
    let p = app
        .chamar("projeto_cronograma", json!({ "id": id, "etapas": etapas }))
        .await
        .unwrap();
    let c = &p["calculo"]["etapas"];
    let criticas: Vec<bool> = (0..5).map(|i| c[i]["critica"].as_bool().unwrap()).collect();
    assert_eq!(criticas, [true, true, false, true, true]);
    assert_eq!(
        (c[0]["inicio"].as_str(), c[4]["fim"].as_str()),
        (Some("2026-11-16"), Some("2026-11-24"))
    );
    let p = app
        .chamar("projeto_linha_base", json!({ "id": id }))
        .await
        .unwrap();
    assert_eq!(p["cronograma"][4]["base_fim"], "2026-11-24");
    let p = app
        .chamar(
            "projeto_situacao",
            json!({ "id": id, "status": "em_andamento" }),
        )
        .await
        .unwrap();
    assert_eq!(p["resumo"]["status"], "em_andamento");
    assert!(
        app.chamar("projeto_situacao", json!({ "id": id, "status": "pausado" }))
            .await
            .is_err(),
        "pede o motivo"
    );
    let p = app
        .chamar(
            "projeto_situacao",
            json!({ "id": id, "status": "pausado", "motivo": "Cliente sem acesso à caldeira" }),
        )
        .await
        .unwrap();
    assert_eq!(p["motivo"]["motivo"], "Cliente sem acesso à caldeira");
}

/// Os documentos do projeto (o que falta vem do orçamento) e o resultado sem o Financeiro.
async fn documentos_e_resultado(app: &App, id: i64) {
    let falta = app
        .chamar(
            "documento_pendentes",
            json!({ "alvo": "projeto", "id": id }),
        )
        .await
        .unwrap();
    assert_eq!(falta[0]["nome"], "Laudo NR-13");
    assert!(falta[0]["documento_id"].is_null());
    let d = app
        .chamar(
            "documento_salvar",
            json!({ "dados": { "tipo": "laudo", "titulo": "Laudo NR-13 da caldeira 2",
            "alvo": "projeto", "alvo_id": id } }),
        )
        .await
        .unwrap();
    let falta = app
        .chamar(
            "documento_pendentes",
            json!({ "alvo": "projeto", "id": id }),
        )
        .await
        .unwrap();
    assert_eq!(falta[0]["documento_id"], d["resumo"]["id"]);
    let l = app
        .chamar("documento_listar", json!({ "projeto_id": id }))
        .await
        .unwrap();
    assert_eq!(l.as_array().unwrap().len(), 1);
    assert!(l[0]["alvo_nome"].as_str().unwrap().starts_with("PRJ-"));

    let r = app
        .chamar("resultado_projeto", json!({ "id": id }))
        .await
        .unwrap();
    assert_eq!(
        (r["contratado"].as_str(), r["valor_previsto"].as_str()),
        (Some("3000.00"), Some("3000.00"))
    );
    assert!(
        r["financeiro"].is_null() && r["despesas"].is_null(),
        "sem o Financeiro ligado"
    );
    let lista = app
        .chamar("projeto_listar", json!({ "busca": "caldeira" }))
        .await
        .unwrap();
    assert_eq!(lista.as_array().unwrap().len(), 1);
    let painel = app.chamar("projeto_painel", json!({})).await.unwrap();
    assert!(painel["etapas"].as_array().is_some());
}
