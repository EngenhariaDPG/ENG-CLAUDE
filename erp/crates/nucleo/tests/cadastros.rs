//! Testes da 0.2 (clientes e fornecedores, custo da hora, catálogo) com PostgreSQL de verdade
//! (ver `comum`). Dados fictícios.

mod comum;

use serde_json::{json, Value};

/// Quantas linhas de auditoria a entidade `e` tem com a ação `acao`.
async fn auditorias(db: &eng_sistema::db::Db, e: &str, acao: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM auditoria WHERE entidade=$1 AND acao=$2")
        .bind(e)
        .bind(acao)
        .fetch_one(db)
        .await
        .unwrap()
}

#[tokio::test]
async fn clientes_fornecedores_e_contatos() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let novo = json!({ "dados": {
        "tipo_pessoa": "pj", "documento": "11.222.333/0001-81", "nome": "Condomínio Exemplo",
        "cliente": true, "cidade": "Juiz de Fora", "uf": "mg",
        "contatos": [ { "nome": "Ana", "cargo": "Síndica" }, { "nome": "Bruno", "principal": true }, {} ]
    } });
    let p = app.chamar("parceiro_salvar", novo.clone()).await.unwrap();
    let id = p["id"].as_i64().unwrap();
    let contatos = p["dados"]["contatos"].as_array().unwrap();
    assert_eq!(contatos.len(), 2, "o contato vazio saiu");
    assert_eq!(contatos[0]["nome"], "Bruno", "o principal vem primeiro");

    // o mesmo CNPJ em outro cadastro é recusado
    let erro = app.chamar("parceiro_salvar", novo).await.unwrap_err();
    assert!(erro.to_string().contains("já está no cadastro"), "{erro}");

    // tirar a Ana da lista arquiva o contato (nada é apagado)
    let mut dados = p["dados"].clone();
    dados["contatos"] = json!([contatos[0].clone()]);
    dados["fornecedor"] = json!(true);
    let p2 = app
        .chamar("parceiro_salvar", json!({ "id": id, "dados": dados }))
        .await
        .unwrap();
    assert_eq!(p2["dados"]["contatos"].as_array().unwrap().len(), 1);
    let arquivados: i64 =
        sqlx::query_scalar("SELECT count(*) FROM contato WHERE arquivado_em IS NOT NULL")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(arquivados, 1);

    // a lista acha pelo nome sem acento e pelo pedaço do CNPJ, e filtra o papel
    let busca = |b: &str, papel: &str| {
        let app = &app;
        let (b, papel) = (b.to_string(), papel.to_string());
        async move {
            app.chamar("parceiro_listar", json!({ "busca": b, "papel": papel }))
                .await
                .unwrap()
                .as_array()
                .unwrap()
                .len()
        }
    };
    assert_eq!(busca("condominio", "").await, 1);
    assert_eq!(busca("222.333", "fornecedor").await, 1);
    assert_eq!(busca("outro", "").await, 0);

    // arquivar tira da lista dos ativos
    app.chamar("parceiro_arquivar", json!({ "id": id, "arquivar": true }))
        .await
        .unwrap();
    assert_eq!(busca("condominio", "").await, 0);
    assert!(app
        .chamar("parceiro_arquivar", json!({ "id": id, "arquivar": true }))
        .await
        .is_err());
    assert_eq!(auditorias(&db, "parceiro", "criar").await, 1);
    assert_eq!(auditorias(&db, "parceiro", "editar").await, 1);
    assert_eq!(auditorias(&db, "parceiro", "arquivar").await, 1);

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

/// Cadastra o custo da hora do engenheiro (o primeiro: vira o padrão) e um de terceiro marcado como
/// padrão; confere a conta e que o padrão é um só. Devolve (engenheiro, terceiro).
async fn custos_da_hora(app: &eng_erp_nucleo::App) -> (i64, Value) {
    let eu = app
        .chamar("custo_hora_salvar", json!({ "dados": {
            "nome": "Engenheiro", "tipo": "proprio", "custo_mensal": "12000", "horas_mes": "110" } }))
        .await
        .unwrap();
    assert_eq!(eu["valor_hora"], "109.09");
    assert_eq!(eu["dados"]["padrao"], true);
    let tec = app
        .chamar("custo_hora_salvar", json!({ "dados": {
            "nome": "Técnico terceirizado", "tipo": "terceiro", "valor_hora": "80", "padrao": true } }))
        .await
        .unwrap();
    let lista = app.chamar("custo_hora_listar", json!({})).await.unwrap();
    let padroes: Vec<&Value> = lista
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["dados"]["padrao"] == true)
        .collect();
    assert_eq!(padroes.len(), 1);
    assert_eq!(padroes[0]["id"], tec["id"]);
    (eu["id"].as_i64().unwrap(), tec)
}

/// Um laudo com 6 h do engenheiro, 40 km a 1,35 e a ART de 99,64.
fn laudo(eu: i64) -> Value {
    json!({
        "codigo": "laudo-1", "nome": "Laudo técnico", "preco_base": "1500", "exige_art": true,
        "validade_meses": 12,
        "checklist": [ { "texto": "Vistoria", "obrigatorio": true } ],
        "composicao": [
            { "tipo": "hora", "descricao": "Horas", "quantidade": "6", "custo_hora_id": eu },
            { "tipo": "deslocamento", "descricao": "Deslocamento", "quantidade": "40", "custo_unitario": "1.35" },
            { "tipo": "art", "descricao": "ART", "quantidade": "1", "custo_unitario": "99.64" }
        ]
    })
}

/// Mudar o custo da hora muda o custo do serviço; arquivar a hora avisa sem perder o valor;
/// arquivar o serviço tira do catálogo.
async fn custo_acompanha_a_hora(
    app: &eng_erp_nucleo::App,
    db: &eng_sistema::db::Db,
    eu_id: i64,
    servico: &Value,
) {
    let s = json!({ "id": servico });
    // a lista mostra custo e margem; mudar o custo da hora muda o custo do serviço
    app.chamar(
        "custo_hora_salvar",
        json!({ "id": eu_id, "dados": {
        "nome": "Engenheiro", "tipo": "proprio", "custo_mensal": "13200", "horas_mes": "110" } }),
    )
    .await
    .unwrap();
    let l = app
        .chamar("servico_listar", json!({ "busca": "laudo" }))
        .await
        .unwrap();
    assert_eq!(l[0]["custo"], "873.64"); // 6 × 120 + 54 + 99,64
                                         // arquivar o custo da hora avisa no serviço, sem perder o valor
    app.chamar(
        "custo_hora_arquivar",
        json!({ "id": eu_id, "arquivar": true }),
    )
    .await
    .unwrap();
    let v = app
        .chamar("servico_ver", json!({ "id": s["id"] }))
        .await
        .unwrap();
    assert_eq!(v["custo"]["total"], "873.64");
    assert!(v["custo"]["avisos"][0]
        .as_str()
        .unwrap()
        .contains("arquivado"));
    app.chamar(
        "servico_arquivar",
        json!({ "id": s["id"], "arquivar": true }),
    )
    .await
    .unwrap();
    assert_eq!(
        app.chamar("servico_listar", json!({}))
            .await
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(auditorias(db, "servico", "criar").await, 1);
    assert_eq!(auditorias(db, "custo_hora", "arquivar").await, 1);
}

#[tokio::test]
async fn custo_da_hora_e_catalogo() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let (eu_id, tec) = custos_da_hora(&app).await;
    // os modelos prontos vêm com o custo da hora padrão nas horas
    let modelos = app.chamar("servico_modelos", json!({})).await.unwrap();
    let pmoc = modelos
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["codigo"] == "PMOC-M")
        .unwrap()
        .clone();
    assert_eq!(pmoc["composicao"][0]["custo_hora_id"], tec["id"]);

    let laudo = laudo(eu_id);
    // a prévia do custo não grava nada
    let previa = app
        .chamar("servico_custo", json!({ "dados": laudo }))
        .await
        .unwrap();
    assert_eq!(previa["total"], "808.18"); // 654,54 + 54 + 99,64
    let s = app
        .chamar("servico_salvar", json!({ "dados": laudo }))
        .await
        .unwrap();
    assert_eq!(s["dados"]["codigo"], "LAUDO-1");
    assert_eq!(s["custo"]["total"], "808.18");
    assert_eq!(s["custo"]["margem_percentual"], "46.12");
    assert_eq!(s["custo"]["avisos"].as_array().unwrap().len(), 0);
    // o mesmo código em outro serviço é recusado
    let mut outro = laudo.clone();
    outro["nome"] = json!("Outro laudo");
    assert!(app
        .chamar("servico_salvar", json!({ "dados": outro }))
        .await
        .is_err());
    // custo da hora que não existe é recusado
    let mut ruim = laudo.clone();
    ruim["codigo"] = json!(null);
    ruim["composicao"][0]["custo_hora_id"] = json!(99_999);
    assert!(app
        .chamar("servico_salvar", json!({ "dados": ruim }))
        .await
        .is_err());

    custo_acompanha_a_hora(&app, &db, eu_id, &s["id"]).await;

    db.close().await;
    comum::apagar_banco(&cfg).await;
}
