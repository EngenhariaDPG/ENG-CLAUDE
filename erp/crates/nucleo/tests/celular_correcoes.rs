//! Testes da fase 15 com PostgreSQL de verdade (ver `comum`): o que o Eng Campo cadastra e corrige na rua.
//!   [F15-R02] o cliente novo com o contato (o CNPJ vira o documento) e a correção do cliente do ERP;
//!   [F15-R03] a obra nova com o ponto do GPS;
//!   [F15-R04] a correção do equipamento troca o dono para o cliente novo do celular;
//!   [F15-R05] a correção da inspeção: a versão anterior na auditoria, a pendência da pergunta que deixou de ser
//!            não conforme fecha, a da que passou a ser abre, a fora do checklist abre, e o PDF ganha a revisão 2;
//!            a cópia do celular leva os clientes com o contato e as últimas inspeções.
//! Dados fictícios.

mod comum;

use chrono::Days;
use eng_erp_equipamentos::mudancas::MudancaRecebida;
use eng_erp_equipamentos::{campo_dados, mudancas_servico};
use eng_erp_nucleo::App;
use serde_json::{json, Value};

const UUID: &str = "8f0d4c4e-0000-4000-8000-000000000150";

async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// Uma mudança como o celular manda.
fn mudanca(uuid: &str, tipo: &str, dados: Value) -> MudancaRecebida {
    serde_json::from_value(json!({ "uuid": uuid, "feita_em": "2026-12-08T09:00:00", "mudanca": { "tipo": tipo, "dados": dados } }))
        .unwrap()
}

/// O cliente, o equipamento de duas perguntas numa obra desde ontem e a inspeção com a pergunta "a" não conforme.
/// Devolve (cliente, equipamento, inspeção).
async fn preparar(app: &App) -> (i64, i64, Value) {
    let tipo = ok(
        app,
        "equipamento_tipo_salvar",
        json!({ "dados": { "nome": "Elevador do teste", "campos": [],
        "checklist": [{ "id": "a", "texto": "Cabo de aço" }, { "id": "b", "texto": "Freio" }],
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
        json!({ "dados": { "parceiro_id": c["id"], "tipo_id": tipo["id"],
        "identificacao": "Elevador 15" } }),
    )
    .await;
    let o = ok(
        app,
        "obra_salvar",
        json!({ "dados": { "nome": "Obra Exemplo 15" } }),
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
    let i = ok(
        app,
        "inspecao_registrar",
        json!({ "dados": { "uuid": UUID, "equipamento_id": id,
        "data": eng_sistema::db::hoje(), "pendencias": [],
        "itens": [{ "id": "a", "texto": "Cabo de aço", "resposta": "nao_conforme" },
                  { "id": "b", "texto": "Freio", "resposta": "conforme" }] } }),
    )
    .await;
    (c["id"].as_i64().unwrap(), id, i)
}

/// O lote do celular: o cliente novo, a correção do cliente, a obra com o GPS, a troca do dono e a inspeção corrigida.
fn lote(cliente: i64, equipamento: i64) -> Vec<MudancaRecebida> {
    let contato = json!({ "cnpj": "11222333000181", "telefone": "(32) 98888-0000", "email": "nova@exemplo.com.br",
        "cidade": "Juiz de Fora", "uf": "MG" });
    let obra = json!({ "nome": "Obra do GPS", "endereco": "Rua Exemplo, 100", "cidade": "Juiz de Fora", "uf": "MG",
        "construtora": null, "contato_nome": null, "contato_telefone": null, "observacoes": null,
        "latitude": -21.7642, "longitude": -43.3496 });
    let correcao = json!({ "identificacao": "Elevador 15-A", "fabricante": null, "modelo": null, "numero_serie": null,
        "capacidade": null, "observacoes": null, "cliente": -1 });
    let inspecao = json!({ "uuid": UUID, "equipamento_id": equipamento, "data": eng_sistema::db::hoje(),
        "pendencias": [], "observacoes": "Corrigido no celular",
        "itens": [{ "id": "a", "texto": "Cabo de aço", "resposta": "conforme" },
                  { "id": "b", "texto": "Freio", "resposta": "nao_conforme" }],
        "fora_do_checklist": [{ "texto": "Corrimão solto", "categoria": "Cabine" }] });
    vec![
        mudanca(
            "c-1",
            "cliente_novo",
            json!({ "local_id": -1, "nome": "Locadora Nova", "contato": contato }),
        ),
        mudanca(
            "c-2",
            "cliente_editado",
            json!({ "cliente": cliente, "nome": "Locadora Corrigida",
            "contato": { "telefone": "(32) 3333-0000", "email": "corrigida@exemplo.com.br", "cidade": "Juiz de Fora", "uf": "MG" } }),
        ),
        mudanca("c-3", "obra_nova", json!({ "local_id": -2, "obra": obra })),
        mudanca(
            "c-4",
            "equipamento_editado",
            json!({ "equipamento": equipamento, "dados": correcao }),
        ),
        mudanca(
            "c-5",
            "inspecao_corrigida",
            json!({ "equipamento": equipamento, "inspecao": inspecao }),
        ),
    ]
}

/// [F15-R02] [F15-R03] [F15-R04] os cadastros depois de aceitos.
async fn cadastros(app: &App, cliente: i64, equipamento: i64) {
    let c = ok(app, "parceiro_ver", json!({ "id": cliente })).await;
    assert_eq!(c["dados"]["nome"], "Locadora Corrigida");
    assert_eq!(c["dados"]["telefone"], "(32) 3333-0000");
    let e = ok(app, "equipamento_ver", json!({ "id": equipamento })).await;
    assert_eq!(e["dados"]["identificacao"], "Elevador 15-A");
    let nova = ok(
        app,
        "parceiro_ver",
        json!({ "id": e["dados"]["parceiro_id"] }),
    )
    .await;
    assert_eq!(nova["dados"]["nome"], "Locadora Nova");
    assert_eq!(nova["dados"]["documento"], "11222333000181");
    let obras = ok(app, "obra_listar", json!({ "busca": "Obra do GPS" })).await;
    let o = &obras.as_array().unwrap()[0];
    let o = ok(app, "obra_ver", json!({ "id": o["id"] })).await;
    assert_eq!(o["resumo"]["dados"]["latitude"], -21.7642);
    assert_eq!(o["resumo"]["dados"]["longitude"], -43.3496);
}

/// [F15-R05] a inspeção depois da correção.
async fn inspecao(app: &App, db: &eng_sistema::db::Db, id: &Value) {
    let i = ok(app, "inspecao_ver", json!({ "id": id })).await;
    assert_eq!(i["observacoes"], "Corrigido no celular");
    assert_eq!(i["itens"][0]["resposta"], "conforme");
    let novas: Vec<&str> = i["pendencias_novas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["texto"].as_str().unwrap())
        .collect();
    assert_eq!(
        novas,
        ["Freio", "Cabine: Corrimão solto"],
        "a do cabo fechou e some das listas"
    );
    assert!(i["pendencias_corrigidas"].as_array().unwrap().is_empty());
    let doc = ok(
        app,
        "documento_ver",
        json!({ "id": i["resumo"]["documento_id"] }),
    )
    .await;
    assert_eq!(
        doc["revisoes"].as_array().unwrap().len(),
        2,
        "o PDF corrigido é a revisão 2"
    );
    let antes: Value = sqlx::query_scalar(
        "SELECT valor_antigo FROM auditoria WHERE entidade = 'inspecao' AND acao = 'corrigir' AND entidade_id = $1",
    )
    .bind(id.as_i64().unwrap())
    .fetch_one(db)
    .await
    .unwrap();
    assert_eq!(
        antes["itens"][0]["resposta"], "nao_conforme",
        "a versão anterior fica na auditoria"
    );
}

#[tokio::test]
async fn f15_o_que_o_celular_corrige() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let (cliente, equipamento, i) = preparar(&app).await;
    assert_eq!(
        mudancas_servico::receber(&db, lote(cliente, equipamento))
            .await
            .unwrap(),
        5
    );
    let tudo = ok(&app, "campo_mudancas_aceitar_tudo", json!({})).await;
    assert!(tudo["falharam"].as_array().unwrap().is_empty(), "{tudo}");
    cadastros(&app, cliente, equipamento).await;
    inspecao(&app, &db, &i["resumo"]["id"]).await;
    // a cópia do celular: os clientes com o contato e as últimas inspeções, com o uuid
    let d = campo_dados::montar(&db).await.unwrap();
    let c = d
        .clientes
        .iter()
        .find(|c| c.nome == "Locadora Nova")
        .unwrap();
    assert_eq!(c.cnpj.as_deref(), Some("11222333000181"));
    assert!(d
        .inspecoes
        .iter()
        .any(|x| x.uuid == UUID && x.observacoes.as_deref() == Some("Corrigido no celular")));
    comum::apagar_banco(&cfg).await;
}
