//! Teste do envio do que o celular fez antes de parear (fase 13) com PostgreSQL de verdade (ver `comum`):
//!   [F13-R03] o equipamento novo com um modelo pronto (tipo de id negativo) vira um tipo do ERP: o primeiro cria o
//!            modelo (cópia do pronto) e o tipo, com a auditoria; o segundo usa o mesmo tipo; a inspeção feita com o
//!            modelo pronto fica com o modelo do tipo. O modelo pronto desconhecido não entra.
//! Dados fictícios.

mod comum;

use eng_erp_equipamentos::mudancas::MudancaRecebida;
use eng_erp_equipamentos::mudancas_servico;
use eng_erp_nucleo::App;
use serde_json::{json, Value};

/// O modelo pronto do teste e o id do tipo dele no celular.
const PRONTO: &str = "elevador_cremalheira";
const TIPO_NO_CELULAR: i64 = -104;

/// Chama o comando e devolve a resposta (o teste para no erro).
async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// Uma mudança como o celular manda.
fn mudanca(uuid: &str, tipo: &str, dados: Value) -> MudancaRecebida {
    serde_json::from_value(json!({ "uuid": uuid, "feita_em": "2026-12-07T08:00:00", "mudanca": { "tipo": tipo, "dados": dados } }))
        .unwrap()
}

/// O equipamento novo `local_id` do cliente -1, com o modelo pronto (ou sem ele).
fn equipamento(uuid: &str, local_id: i64, nome: &str, pronto: Option<&str>) -> MudancaRecebida {
    let e = json!({ "cliente": -1, "tipo_id": TIPO_NO_CELULAR, "identificacao": nome, "fabricante": null, "modelo": null,
        "numero_serie": null, "capacidade": null, "observacoes": null, "modelo_pronto": pronto });
    mudanca(
        uuid,
        "equipamento_novo",
        json!({ "local_id": local_id, "equipamento": e }),
    )
}

/// O que o Denys fez no celular sem parear: o cliente, a obra, dois elevadores do modelo pronto, a ida de um deles e a
/// inspeção com o modelo pronto.
fn lote(hoje: &str) -> Vec<MudancaRecebida> {
    let obra = json!({ "nome": "Residencial Exemplo Sem Parear", "endereco": null, "cidade": "Juiz de Fora", "uf": "MG",
        "construtora": null, "contato_nome": null, "contato_telefone": null, "observacoes": null });
    let item = json!({ "id": "cabo", "texto": "Cabo de aço", "resposta": "conforme", "observacao": null, "fotos": [] });
    let inspecao = json!({ "uuid": "insp-sem-parear-1", "equipamento_id": -3, "data": hoje, "itens": [item],
        "pendencias": [], "observacoes": null, "modelo_id": TIPO_NO_CELULAR });
    vec![
        mudanca(
            "s-cliente",
            "cliente_novo",
            json!({ "local_id": -1, "nome": "Locadora Exemplo Sem Parear" }),
        ),
        mudanca(
            "s-obra",
            "obra_nova",
            json!({ "local_id": -2, "obra": obra }),
        ),
        equipamento("s-equip-1", -3, "Elevador SP 1", Some(PRONTO)),
        equipamento("s-equip-2", -4, "Elevador SP 2", Some(PRONTO)),
        mudanca(
            "s-ida",
            "ida",
            json!({ "equipamento": -3, "obra": -2, "liberacao_inicial": hoje }),
        ),
        mudanca(
            "s-insp",
            "inspecao",
            json!({ "equipamento": -3, "inspecao": inspecao }),
        ),
    ]
}

#[tokio::test]
async fn f13_r03_o_que_o_celular_fez_antes_de_parear() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let hoje = eng_sistema::db::hoje().to_string();
    // o modelo pronto desconhecido não entra (desde a fase 16, F16-R03, o tipo negativo sem pronto é o tipo novo do
    // celular, que espera a mudança `tipo_novo`: ver `celular_modelos_laudo.rs`)
    let errado = equipamento("s-errado", -9, "Elevador errado", Some("nada"));
    assert!(mudancas_servico::receber(&db, vec![errado]).await.is_err());
    let tipos_antes = ok(&app, "equipamento_tipo_listar", json!({})).await;
    assert_eq!(
        mudancas_servico::receber(&db, lote(&hoje)).await.unwrap(),
        6
    );
    // a lista "Vindos do celular" mostra o nome do modelo pronto como tipo
    let lista = ok(&app, "campo_mudancas_listar", json!({})).await;
    assert!(lista.to_string().contains("(modelo pronto)"), "{lista}");
    let tudo = ok(&app, "campo_mudancas_aceitar_tudo", json!({})).await;
    assert!(tudo["falharam"].as_array().unwrap().is_empty(), "{tudo}");
    // um tipo novo só, com o modelo copiado do pronto
    let tipos = ok(&app, "equipamento_tipo_listar", json!({})).await;
    let novos: Vec<&Value> = tipos
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| {
            !tipos_antes
                .as_array()
                .unwrap()
                .iter()
                .any(|a| a["id"] == t["id"])
        })
        .collect();
    assert_eq!(novos.len(), 1, "{tipos}");
    let tipo = novos[0];
    assert_eq!(tipo["equipamentos"], 2, "os dois elevadores no mesmo tipo");
    let modelo_id = tipo["dados"]["modelo_id"].as_i64().unwrap();
    let modelo = ok(&app, "equipamento_modelo_ver", json!({ "id": modelo_id })).await;
    assert_eq!(modelo["pronto"], PRONTO);
    assert!(!modelo["dados"]["nome"]
        .as_str()
        .unwrap()
        .ends_with("(pronto)"));
    // a inspeção ficou com o modelo do tipo
    let equipamentos = ok(&app, "equipamento_listar", json!({})).await;
    let elevador = equipamentos
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["identificacao"] == "Elevador SP 1")
        .unwrap_or_else(|| panic!("{equipamentos}"));
    let id = elevador["id"].as_i64().unwrap();
    let inspecoes = ok(&app, "inspecao_listar", json!({ "equipamento_id": id })).await;
    let ins = ok(&app, "inspecao_ver", json!({ "id": inspecoes[0]["id"] })).await;
    assert_eq!(ins["modelo_id"], modelo_id);
    // o modelo e o tipo criados com a auditoria
    for entidade in ["equipamento_modelo", "equipamento_tipo"] {
        let a: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM auditoria WHERE entidade = $1 AND acao = 'criar'",
        )
        .bind(entidade)
        .fetch_one(&db)
        .await
        .unwrap();
        assert!(a >= 1, "{entidade} sem auditoria");
    }
    comum::apagar_banco(&cfg).await;
}
