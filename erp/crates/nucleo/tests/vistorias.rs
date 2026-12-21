//! Teste da aba Vistorias (fase 31) com PostgreSQL de verdade (ver `comum`):
//!   [F31-R01] as vistorias do período com o equipamento, o cliente, a obra, os itens e as pendências que abriram e
//!             que foram corrigidas; os filtros por cliente, obra e equipamento; os quatro agrupamentos; a arquivada
//!             fica de fora;
//!   [F31-R02] o relatório do período: só o resumo (uma página, com os totais) ou com o relatório completo de cada
//!             vistoria depois dele; sem vistoria, o erro.
//! Dados fictícios.

mod comum;

use base64::Engine;
use chrono::{Days, NaiveDate};
use eng_erp_nucleo::App;
use serde_json::{json, Value};

async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// Hoje menos `dias`.
fn antes(dias: u64) -> NaiveDate {
    eng_sistema::db::hoje()
        .checked_sub_days(Days::new(dias))
        .unwrap()
}

fn item(id: &str, texto: &str, resposta: &str) -> Value {
    json!({ "id": id, "texto": texto, "resposta": resposta })
}

/// Um equipamento do cliente `cliente` levado para a obra `obra` (ids); devolve o id do equipamento.
async fn equipamento(app: &App, cliente: &Value, obra: &Value, nome: &str) -> i64 {
    let tipos = ok(app, "equipamento_tipo_listar", json!({})).await;
    let e = ok(
        app,
        "equipamento_salvar",
        json!({ "dados": { "parceiro_id": cliente["id"], "tipo_id": tipos[0]["id"], "identificacao": nome } }),
    )
    .await;
    let id = e["resumo"]["id"].as_i64().unwrap();
    ok(app, "equipamento_levar", json!({ "id": id, "ida": { "obra_id": obra["resumo"]["id"], "liberacao_inicial": antes(90) } }))
        .await;
    id
}

/// Registra uma vistoria; devolve a ficha da inspeção.
async fn vistoria(
    app: &App,
    uuid: &str,
    eq: i64,
    dias: u64,
    itens: Value,
    pendencias: Value,
) -> Value {
    let dados = json!({ "uuid": uuid, "equipamento_id": eq, "data": antes(dias).to_string(), "itens": itens,
        "pendencias": pendencias });
    ok(app, "inspecao_registrar", json!({ "dados": dados })).await
}

/// Dois clientes, duas obras, três equipamentos e cinco vistorias (uma arquivada, uma fora do período).
/// Devolve (cliente A, obra Norte, elevador 1).
async fn dados(app: &App) -> (i64, i64, i64) {
    let a = ok(
        app,
        "parceiro_salvar",
        json!({ "dados": { "nome": "Ágape Locações Exemplo", "cliente": true } }),
    )
    .await;
    let z = ok(
        app,
        "parceiro_salvar",
        json!({ "dados": { "nome": "Zeta Locações Exemplo", "cliente": true } }),
    )
    .await;
    let norte = ok(
        app,
        "obra_salvar",
        json!({ "dados": { "nome": "Obra Norte Exemplo" } }),
    )
    .await;
    let sul = ok(
        app,
        "obra_salvar",
        json!({ "dados": { "nome": "Obra Sul Exemplo" } }),
    )
    .await;
    let e1 = equipamento(app, &a, &norte, "Elevador 1").await;
    let e2 = equipamento(app, &a, &sul, "Elevador 2").await;
    let e3 = equipamento(app, &z, &norte, "Balancim 3").await;
    // e1: a primeira abre duas pendências; a segunda corrige uma
    let nc = json!([
        item("c1", "Cremalheira lubrificada", "nao_conforme"),
        item("c2", "Cabo de aço", "nao_conforme"),
        item("c3", "Placa de capacidade", "conforme")
    ]);
    vistoria(app, "vist-1", e1, 20, nc, json!([])).await;
    let pend =
        ok(app, "inspecao_comecar", json!({ "equipamento_id": e1 })).await["pendencias"].clone();
    let corrige = json!([{ "pendencia_id": pend[0]["id"], "corrigida": true, "observacao": "Lubrificada" },
        { "pendencia_id": pend[1]["id"], "corrigida": false }]);
    let tudo_ok = json!([
        item("c1", "Cremalheira lubrificada", "conforme"),
        item("c2", "Cabo de aço", "nao_conforme"),
        item("c3", "Placa de capacidade", "nao_se_aplica")
    ]);
    vistoria(app, "vist-2", e1, 5, tudo_ok, corrige).await;
    let simples = json!([item("c1", "Piso", "conforme")]);
    vistoria(app, "vist-3", e2, 10, simples.clone(), json!([])).await;
    vistoria(app, "vist-4", e3, 3, simples.clone(), json!([])).await;
    // fora do período (60 dias) e uma arquivada
    vistoria(app, "vist-5", e3, 60, simples.clone(), json!([])).await;
    let arq = vistoria(app, "vist-6", e2, 2, simples, json!([])).await;
    ok(
        app,
        "inspecao_arquivar",
        json!({ "id": arq["resumo"]["id"], "arquivar": true }),
    )
    .await;
    (
        a["id"].as_i64().unwrap(),
        norte["resumo"]["id"].as_i64().unwrap(),
        e1,
    )
}

/// O filtro dos últimos 30 dias com o agrupamento e os filtros dados.
fn filtro(agrupar: &str, extra: Value) -> Value {
    let mut f =
        json!({ "de": antes(30).to_string(), "ate": antes(0).to_string(), "agrupar": agrupar });
    for (k, v) in extra.as_object().unwrap() {
        f[k] = v.clone();
    }
    f
}

/// [F31-R01] a lista, os totais, os agrupamentos e os filtros.
async fn f31_r01_lista(app: &App, (cliente, obra, e1): (i64, i64, i64)) {
    let p = ok(
        app,
        "equipamento_vistorias",
        json!({ "filtro": filtro("cliente", json!({})) }),
    )
    .await;
    let t = &p["totais"];
    assert_eq!(
        (
            t["vistorias"].as_i64(),
            t["equipamentos"].as_i64(),
            t["nao_conformes"].as_i64()
        ),
        (Some(4), Some(3), Some(3)),
        "a arquivada e a de 60 dias ficam de fora: {t}"
    );
    assert_eq!(
        (
            t["pendencias_abertas"].as_i64(),
            t["pendencias_corrigidas"].as_i64()
        ),
        (Some(2), Some(1))
    );
    let grupos = p["grupos"].as_array().unwrap();
    assert_eq!(grupos[0]["titulo"], "Ágape Locações Exemplo");
    assert_eq!(grupos[0]["vistorias"].as_array().unwrap().len(), 3);
    let primeira = &grupos[0]["vistorias"][0];
    assert_eq!(
        (primeira["equipamento"].as_str(), primeira["obra"].as_str()),
        (Some("Elevador 1"), Some("Obra Norte Exemplo"))
    );
    assert_eq!(
        (
            primeira["conformes"].as_i64(),
            primeira["nao_conformes"].as_i64(),
            primeira["nao_se_aplica"].as_i64()
        ),
        (Some(1), Some(1), Some(1))
    );
    assert_eq!(
        (
            primeira["pendencias_abertas"].as_i64(),
            primeira["pendencias_corrigidas"].as_i64()
        ),
        (Some(0), Some(1))
    );
    f31_r01_agrupamentos_e_filtros(app, (cliente, obra, e1)).await;
}

/// [F31-R01] os outros três agrupamentos, os filtros por cliente, obra e equipamento e o período invertido.
async fn f31_r01_agrupamentos_e_filtros(app: &App, (cliente, obra, e1): (i64, i64, i64)) {
    let titulos = |p: &Value| -> Vec<String> {
        p["grupos"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| g["titulo"].as_str().unwrap().to_string())
            .collect()
    };
    let por_obra = ok(
        app,
        "equipamento_vistorias",
        json!({ "filtro": filtro("obra", json!({})) }),
    )
    .await;
    assert_eq!(
        titulos(&por_obra),
        ["Obra Norte Exemplo", "Obra Sul Exemplo"]
    );
    let por_eq = ok(
        app,
        "equipamento_vistorias",
        json!({ "filtro": filtro("equipamento", json!({})) }),
    )
    .await;
    assert_eq!(por_eq["grupos"].as_array().unwrap().len(), 3);
    let por_mes = ok(
        app,
        "equipamento_vistorias",
        json!({ "filtro": filtro("mes", json!({})) }),
    )
    .await;
    assert!(
        titulos(&por_mes).iter().all(|m| m.contains(" de 20")),
        "{:?}",
        titulos(&por_mes)
    );

    let conta = |p: &Value| p["totais"]["vistorias"].as_i64().unwrap();
    let so_cliente = ok(
        app,
        "equipamento_vistorias",
        json!({ "filtro": filtro("obra", json!({ "parceiro_id": cliente })) }),
    )
    .await;
    assert_eq!(conta(&so_cliente), 3);
    let so_obra = ok(
        app,
        "equipamento_vistorias",
        json!({ "filtro": filtro("cliente", json!({ "obra_id": obra })) }),
    )
    .await;
    assert_eq!(conta(&so_obra), 3, "e1 duas vezes e o balancim");
    let so_eq = ok(
        app,
        "equipamento_vistorias",
        json!({ "filtro": filtro("mes", json!({ "equipamento_id": e1 })) }),
    )
    .await;
    assert_eq!(conta(&so_eq), 2);
    let invertido = json!({ "de": antes(0).to_string(), "ate": antes(30).to_string() });
    assert!(app
        .chamar("equipamento_vistorias", json!({ "filtro": invertido }))
        .await
        .is_err());
}

/// Lê o PDF do endereço `data:` e devolve o documento.
fn pdf(r: &Value) -> lopdf::Document {
    let url = r["pdf"].as_str().unwrap();
    let b64 = url
        .strip_prefix("data:application/pdf;base64,")
        .expect("endereço data: de PDF");
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .unwrap();
    lopdf::Document::load_mem(&bytes).unwrap()
}

/// [F31-R02] só o resumo, depois com os completos; sem vistoria, o erro.
async fn f31_r02_relatorio(app: &App, (cliente, _, _): (i64, i64, i64)) {
    let mut empresa = ok(app, "empresa_ver", json!({})).await;
    empresa["razao_social"] = json!("Engenharia Exemplo Ltda");
    empresa["responsavel_tecnico"] = json!("Eng. Exemplo");
    empresa["registro_crea"] = json!("MG-000000/D");
    ok(app, "empresa_salvar", json!({ "dados": empresa })).await;

    let f = filtro("obra", json!({ "parceiro_id": cliente }));
    let r = ok(
        app,
        "equipamento_vistorias_relatorio",
        json!({ "filtro": f, "completos": false }),
    )
    .await;
    assert_eq!(r["vistorias"].as_i64(), Some(3));
    assert!(r["nome"].as_str().unwrap().starts_with("vistorias-"));
    let resumo = pdf(&r);
    assert_eq!(resumo.get_pages().len(), 1);
    let texto = resumo.extract_text(&[1]).unwrap();
    for esperado in [
        "Relatório de vistorias",
        "Engenharia Exemplo Ltda",
        "Eng. Exemplo · CREA MG-000000/D",
        "Cliente: Ágape Locações Exemplo",
        "Agrupado por obra",
        "Obra: Obra Norte Exemplo — 2 vistorias",
    ] {
        assert!(texto.contains(esperado), "falta \"{esperado}\": {texto}");
    }

    let r = ok(
        app,
        "equipamento_vistorias_relatorio",
        json!({ "filtro": f, "completos": true }),
    )
    .await;
    let todo = pdf(&r);
    let n = todo.get_pages().len();
    assert!(
        n >= 4,
        "o resumo e as três vistorias inteiras ({n} páginas)"
    );
    // depois do resumo, o primeiro completo é o da vistoria mais antiga do primeiro grupo (Obra Norte, há 20 dias)
    let segunda = todo.extract_text(&[2]).unwrap();
    assert!(
        segunda.contains("Cremalheira lubrificada") && segunda.contains("Elevador 1"),
        "{segunda}"
    );

    let vazio = json!({ "de": "2001-01-01", "ate": "2001-01-31" });
    let erro = app
        .chamar(
            "equipamento_vistorias_relatorio",
            json!({ "filtro": vazio, "completos": false }),
        )
        .await;
    assert!(format!("{erro:?}").contains("Nenhuma vistoria"), "{erro:?}");
}

#[tokio::test]
async fn f31_vistorias() {
    let Some((app, _db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let d = dados(&app).await;
    f31_r01_lista(&app, d).await;
    f31_r02_relatorio(&app, d).await;
    comum::apagar_banco(&cfg).await;
}
