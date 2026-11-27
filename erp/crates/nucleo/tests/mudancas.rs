//! Teste da importação do que veio do celular (fase 8, etapa G) com PostgreSQL de verdade (ver `comum`):
//!   [F8-R13] a sincronia só guarda (nenhuma ficha muda); a mesma mudança entra uma vez; a lista mostra o
//!            que espera e as fichas parecidas; a ordem das dependências ("Aceite antes"); "É o mesmo que"
//!            liga o cliente novo a um que já existe; "Aceitar tudo" cria a obra e o equipamento, leva à obra
//!            e grava a inspeção com o PDF; recusar arquiva junto o que depende; tudo com a auditoria.
//!   [F8-R14] o arquivo anexado no celular vira documento do equipamento quando o RT aceita.
//! Dados fictícios.

mod comum;

use eng_erp_equipamentos::mudancas::MudancaRecebida;
use eng_erp_equipamentos::mudancas_servico;
use eng_erp_nucleo::App;
use serde_json::{json, Value};

/// Chama o comando e devolve a resposta (o teste para no erro).
async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// Uma mudança como o celular manda.
fn mudanca(uuid: &str, tipo: &str, dados: Value) -> MudancaRecebida {
    serde_json::from_value(json!({ "uuid": uuid, "feita_em": "2026-11-27T08:00:00", "mudanca": { "tipo": tipo, "dados": dados } }))
        .unwrap()
}

/// O lote da visita: o cliente novo, a obra nova, o equipamento novo nela, a inspeção e um arquivo.
fn lote(tipo_id: i64, hoje: &str, sha256: &str) -> Vec<MudancaRecebida> {
    let obra = json!({ "nome": "Residencial Exemplo do Celular", "endereco": "Rua Exemplo, 10", "cidade": "Juiz de Fora",
        "uf": "MG", "construtora": "Construtora Exemplo", "contato_nome": null, "contato_telefone": null, "observacoes": null });
    let equipamento = json!({ "cliente": -101, "tipo_id": tipo_id, "identificacao": "Elevador 9", "fabricante": null,
        "modelo": null, "numero_serie": "SN-CEL-9", "capacidade": null, "observacoes": null });
    let item = json!({ "id": "cabo", "texto": "Cabo de aço", "resposta": "conforme", "observacao": null, "fotos": [] });
    let inspecao = json!({ "uuid": "insp-cel-1", "equipamento_id": -103, "data": hoje, "itens": [item], "pendencias": [], "observacoes": null });
    let arquivo = json!({ "tipo": "art", "titulo": "ART de instalação", "nome_arquivo": "art.pdf", "sha256": sha256, "extensao": "pdf" });
    vec![
        mudanca(
            "m-cliente",
            "cliente_novo",
            json!({ "local_id": -101, "nome": "Locadora Exemplo do Celular" }),
        ),
        mudanca(
            "m-obra",
            "obra_nova",
            json!({ "local_id": -102, "obra": obra }),
        ),
        mudanca(
            "m-equip",
            "equipamento_novo",
            json!({ "local_id": -103, "equipamento": equipamento }),
        ),
        mudanca(
            "m-ida",
            "ida",
            json!({ "equipamento": -103, "obra": -102, "liberacao_inicial": hoje }),
        ),
        mudanca(
            "m-insp",
            "inspecao",
            json!({ "equipamento": -103, "inspecao": inspecao }),
        ),
        mudanca(
            "m-arq",
            "arquivo",
            json!({ "equipamento": -103, "arquivo": arquivo }),
        ),
    ]
}

#[tokio::test]
async fn f8_r13_importacao_do_celular() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let tipos = ok(&app, "equipamento_tipo_listar", json!({})).await;
    let tipo_id = tipos[0]["id"].as_i64().unwrap();
    let hoje = eng_sistema::db::hoje().to_string();
    let existente = ok(
        &app,
        "parceiro_salvar",
        json!({ "dados": { "nome": "Locadora Exemplo do Celular", "cliente": true } }),
    )
    .await;
    let pdf = mudancas_servico::guardar_arquivo(
        "art.pdf",
        "data:application/pdf;base64,JVBERi0xLjQKJSVFT0YK",
    )
    .await
    .unwrap();
    assert_eq!(
        mudancas_servico::receber(&db, lote(tipo_id, &hoje, &pdf.sha256))
            .await
            .unwrap(),
        6
    );
    assert_eq!(
        mudancas_servico::receber(&db, lote(tipo_id, &hoje, &pdf.sha256))
            .await
            .unwrap(),
        0,
        "o mesmo uuid entra uma vez"
    );
    let obras = ok(&app, "obra_listar", json!({})).await;
    assert!(
        obras.as_array().unwrap().is_empty(),
        "a sincronia não muda ficha nenhuma"
    );
    let painel = ok(&app, "inspecao_painel", json!({})).await;
    assert_eq!(
        painel["vindos_do_celular"], 6,
        "o Hoje mostra quantas esperam"
    );
    revisao_da_lista(&app, &existente).await;
    let tudo = ok(&app, "campo_mudancas_aceitar_tudo", json!({})).await;
    assert_eq!(tudo["aceitas"], 5, "{tudo}");
    assert!(tudo["falharam"].as_array().unwrap().is_empty(), "{tudo}");
    importado(&app, &existente, &hoje).await;
    recusa_em_cadeia(&app, &db).await;
    comum::apagar_banco(&cfg).await;
}

/// A lista "Vindos do celular": as parecidas, os nomes, as dependências ("Aceite antes") e o "É o mesmo que".
async fn revisao_da_lista(app: &App, existente: &Value) {
    let lista = ok(app, "campo_mudancas_listar", json!({})).await;
    let id_de = |tipo: &str| {
        lista
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["mudanca"]["tipo"] == tipo)
            .unwrap()["id"]
            .as_i64()
            .unwrap()
    };
    let cliente = lista
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["mudanca"]["tipo"] == "cliente_novo")
        .unwrap();
    assert_eq!(
        cliente["parecidas"][0]["id"], existente["id"],
        "a ficha parecida para o \"É o mesmo que\""
    );
    let ida = lista
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["mudanca"]["tipo"] == "ida")
        .unwrap();
    assert_eq!(
        ida["onde"],
        "Elevador 9 (novo) → Residencial Exemplo do Celular (nova)"
    );
    assert_eq!(
        ida["espera_por"],
        json!([id_de("obra_nova"), id_de("equipamento_novo")])
    );
    let erro = app
        .chamar("campo_mudanca_aceitar", json!({ "id": id_de("ida") }))
        .await
        .unwrap_err();
    assert!(format!("{erro:?}").contains("Aceite antes"), "{erro:?}");

    // o cliente novo é o mesmo que já existe: não cria outro
    let r = ok(
        app,
        "campo_mudanca_aceitar",
        json!({ "id": id_de("cliente_novo"), "mesmo_que": existente["id"] }),
    )
    .await;
    assert_eq!(r, existente["id"]);
}

/// Depois do "Aceitar tudo": o equipamento do cliente que já existia, na obra nova, com a inspeção e a ART.
async fn importado(app: &App, existente: &Value, hoje: &str) {
    let equipamentos = ok(app, "equipamento_listar", json!({ "busca": "SN-CEL-9" })).await;
    let e = &equipamentos[0];
    assert_eq!(
        e["parceiro_id"], existente["id"],
        "o dono é o cliente que já existia"
    );
    assert_eq!(e["obra_nome"], "Residencial Exemplo do Celular");
    assert_eq!(e["ultima_inspecao"], hoje, "a inspeção da visita entrou");
    let ficha = ok(app, "equipamento_ver", json!({ "id": e["id"] })).await;
    assert_eq!(ficha["inspecoes"][0]["origem"], "celular");
    let docs = ok(
        app,
        "documento_listar",
        json!({ "alvo": "equipamento", "alvo_id": e["id"] }),
    )
    .await;
    assert_eq!(
        docs[0]["dados"]["titulo"], "ART de instalação",
        "[F8-R14] o arquivo do celular é documento do equipamento"
    );
    assert_eq!(
        ok(app, "inspecao_painel", json!({})).await["vindos_do_celular"],
        0
    );
}

/// Recusar a obra nova recusa junto a ida para ela; nada é apagado e a auditoria fica.
async fn recusa_em_cadeia(app: &App, db: &eng_sistema::db::Db) {
    let obra = json!({ "nome": "Obra recusada", "endereco": null, "cidade": null, "uf": null, "construtora": null,
        "contato_nome": null, "contato_telefone": null, "observacoes": null });
    let equipamentos = ok(app, "equipamento_listar", json!({ "busca": "SN-CEL-9" })).await;
    let lote = vec![
        mudanca(
            "r-obra",
            "obra_nova",
            json!({ "local_id": -201, "obra": obra }),
        ),
        mudanca(
            "r-ida",
            "ida",
            json!({ "equipamento": equipamentos[0]["id"], "obra": -201, "liberacao_inicial": eng_sistema::db::hoje() }),
        ),
    ];
    mudancas_servico::receber(db, lote).await.unwrap();
    let lista = ok(app, "campo_mudancas_listar", json!({})).await;
    let obra_id = lista
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["mudanca"]["tipo"] == "obra_nova")
        .unwrap()["id"]
        .clone();
    assert_eq!(
        ok(app, "campo_mudanca_recusar", json!({ "id": obra_id })).await,
        2,
        "a ida cai junto"
    );
    assert!(ok(app, "campo_mudancas_listar", json!({}))
        .await
        .as_array()
        .unwrap()
        .is_empty());
    let todas = ok(app, "campo_mudancas_listar", json!({ "todas": true })).await;
    assert_eq!(
        todas
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| m["situacao"] == "recusada")
            .count(),
        2,
        "nada é apagado"
    );
    let auditoria: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM plataforma.auditoria WHERE entidade = 'mudanca_campo'",
    )
    .fetch_one(db)
    .await
    .unwrap();
    assert_eq!(auditoria, 8 + 6 + 2, "receber, aceitar e recusar auditados");
}
