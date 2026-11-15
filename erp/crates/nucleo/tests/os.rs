//! Testes da 0.5 (ordens de serviço: o cronograma do contrato recorrente, a OS do orçamento aceito,
//! a execução até a conclusão, o relatório e as fotos no cofre) com PostgreSQL de verdade (ver
//! `comum`). Dados fictícios.

mod comum;

use chrono::Datelike;
use eng_erp_nucleo::App;
use serde_json::{json, Value};

/// Custo da hora (110,00), um PMOC mensal com checklist (um item obrigatório) e um cliente com uma
/// contato. Devolve (id do custo da hora, id do serviço, id do cliente).
async fn preparar(app: &App) -> (i64, i64, i64) {
    app.chamar(
        "empresa_salvar",
        json!({ "dados": { "razao_social": "Engenharia Exemplo Ltda" } }),
    )
    .await
    .unwrap();
    let h = app
        .chamar("custo_hora_salvar", json!({ "dados": {
            "nome": "Engenheiro", "tipo": "proprio", "custo_mensal": "11000", "horas_mes": "100" } }))
        .await
        .unwrap();
    let s = app
        .chamar("servico_salvar", json!({ "dados": {
            "nome": "PMOC mensal", "unidade": "mes", "preco_base": "1500", "recorrente": true,
            "checklist": [ { "texto": "Limpar filtros", "obrigatorio": true }, { "texto": "Medir temperatura" } ] } }))
        .await
        .unwrap();
    let c = app
        .chamar(
            "parceiro_salvar",
            json!({ "dados": { "nome": "Condomínio Exemplo", "cliente": true,
            "contatos": [ { "nome": "Ana", "cargo": "Síndica" } ] } }),
        )
        .await
        .unwrap();
    (
        h["id"].as_i64().unwrap(),
        s["id"].as_i64().unwrap(),
        c["id"].as_i64().unwrap(),
    )
}

/// Um contrato recorrente ativo a partir do dia 1 deste mês, por 12 meses: o PMOC todo mês e uma
/// visita a cada 3 meses. Devolve o id.
async fn contrato(app: &App, servico: i64, cliente: i64) -> i64 {
    let hoje = eng_sistema::db::hoje();
    let inicio = hoje.with_day(1).unwrap();
    let fim = inicio
        .checked_add_months(chrono::Months::new(12))
        .unwrap()
        .pred_opt()
        .unwrap();
    let c = app
        .chamar("contrato_salvar", json!({ "dados": {
            "parceiro_id": cliente, "titulo": "PMOC do bloco B", "tipo": "recorrente",
            "inicio": inicio, "fim": fim, "valor_periodo": "900", "periodicidade_meses": 1,
            "dia_vencimento": 10, "vence_mes_seguinte": true, "aviso_dias": 30, "indice_reajuste": "ipca",
            "itens": [
                { "servico_id": servico, "descricao": "PMOC mensal", "quantidade": "12", "recorrente": true },
                { "descricao": "Visita trimestral", "quantidade": "4", "recorrente": true, "periodicidade_meses": 3 } ] } }))
        .await
        .unwrap();
    app.chamar("contrato_ativar", json!({ "id": c["id"] }))
        .await
        .unwrap();
    c["id"].as_i64().unwrap()
}

/// As OS do contrato.
async fn do_contrato(app: &App, id: i64) -> Vec<Value> {
    let l = app
        .chamar("os_listar", json!({ "contrato_id": id }))
        .await
        .unwrap();
    l.as_array().unwrap().clone()
}

#[tokio::test]
async fn contrato_gera_o_cronograma_uma_vez_so() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let (_, servico, cliente) = preparar(&app).await;
    let id = contrato(&app, servico, cliente).await;
    let g = app.chamar("os_gerar", json!({})).await.unwrap();
    let criadas = g["criadas"].as_u64().unwrap();
    // este mês: o PMOC e a visita; o mês que vem entra se começar nos próximos 30 dias
    assert!((2..=3).contains(&criadas), "{g}");
    let l = do_contrato(&app, id).await;
    assert_eq!(l.len() as u64, criadas);
    assert!(l
        .iter()
        .all(|o| o["origem"] == "contrato" && o["status"] == "aberta"));
    let pmoc = l
        .iter()
        .find(|o| o["titulo"].as_str().unwrap().starts_with("PMOC mensal"))
        .unwrap();
    let o = app
        .chamar("os_ver", json!({ "id": pmoc["id"] }))
        .await
        .unwrap();
    assert_eq!(
        o["dados"]["checklist"].as_array().unwrap().len(),
        2,
        "checklist do catálogo"
    );
    assert_eq!(o["dados"]["checklist"][0]["servico"], "PMOC mensal");
    // de novo não duplica; a cancelada não volta
    assert_eq!(
        app.chamar("os_gerar", json!({})).await.unwrap()["criadas"],
        0
    );
    let visita = l
        .iter()
        .find(|o| o["titulo"].as_str().unwrap().starts_with("Visita"))
        .unwrap();
    app.chamar(
        "os_cancelar",
        json!({ "id": visita["id"], "cancelamento": { "motivo": "Cliente remarcou" } }),
    )
    .await
    .unwrap();
    assert_eq!(
        app.chamar("os_gerar", json!({})).await.unwrap()["criadas"],
        0
    );
    // contrato cancelado hoje: as abertas dos meses seguintes são canceladas; as deste mês ficam
    app.chamar(
        "contrato_terminar",
        json!({ "id": id, "encerramento": {
        "status": "cancelado", "motivo": "pedido_do_cliente" } }),
    )
    .await
    .unwrap();
    let g = app.chamar("os_gerar", json!({})).await.unwrap();
    assert_eq!(g["canceladas"].as_u64().unwrap(), criadas - 2, "{g}");
    let abertas = do_contrato(&app, id)
        .await
        .into_iter()
        .filter(|o| o["status"] == "aberta")
        .count();
    assert_eq!(abertas, 1, "o PMOC deste mês");

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

/// O orçamento aceito de um PMOC avulso a R$ 1.500. Devolve o id.
async fn orcamento_aceito(app: &App, servico: i64, cliente: i64) -> Value {
    let mut o = app.chamar("orcamento_novo", json!({})).await.unwrap();
    let item = app
        .chamar(
            "orcamento_item_do_catalogo",
            json!({ "servico_id": servico }),
        )
        .await
        .unwrap();
    o["parceiro_id"] = json!(cliente);
    o["titulo"] = json!("Levantamento do PMOC");
    o["opcoes"][0]["itens"] = json!([item]);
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
    o
}

/// Marca o checklist, escreve o relato e aponta horas e materiais; grava.
async fn executar(app: &App, os: &Value, hora: i64) -> Value {
    let mut d = os["dados"].clone();
    d["checklist"][0]["situacao"] = json!("ok");
    d["checklist"][1]["situacao"] = json!("nao_ok");
    d["checklist"][1]["obs"] = json!("18 °C");
    d["relato"] = json!("Filtros limpos; temperatura fora do padrão.");
    d["horas"] = json!([ { "quem": "Eng. Exemplo", "custo_hora_id": hora, "horas": "2" } ]);
    d["materiais"] = json!([ { "descricao": "Filtro G4", "quantidade": "2", "unidade": "un", "custo_unitario": "35" } ]);
    d["nao_conformidades"] = json!([ { "descricao": "Dreno entupido", "gravidade": "alta", "recomendacao": "Desobstruir" } ]);
    app.chamar("os_salvar", json!({ "id": os["id"], "dados": d }))
        .await
        .unwrap()
}

/// Concluída: o relatório sem custo nem marca, o painel com o valor a faturar; reabrir volta para a
/// execução e cancelar pede o motivo.
async fn depois_de_concluir(app: &App, os: &Value) {
    let rel = app
        .chamar("os_relatorio", json!({ "id": os["id"] }))
        .await
        .unwrap();
    let rel = rel.as_str().unwrap();
    assert!(
        rel.contains("Recebido por: Ana — Síndica")
            && rel.contains("Dreno entupido")
            && rel.contains("✗ não conforme")
    );
    assert!(
        !rel.contains("35,00") && !rel.contains("RASCUNHO"),
        "sem custo e sem marca"
    );
    let p = app.chamar("os_painel", json!({})).await.unwrap();
    assert_eq!(
        (p["a_faturar"].as_i64(), p["a_faturar_valor"].as_str()),
        (Some(1), Some("1500.00"))
    );
    // reabrir volta para a execução; cancelar pede o motivo
    let os = app
        .chamar("os_reabrir", json!({ "id": os["id"] }))
        .await
        .unwrap();
    assert_eq!(os["status"], "em_execucao");
    assert!(app
        .chamar(
            "os_cancelar",
            json!({ "id": os["id"], "cancelamento": { "motivo": " " } })
        )
        .await
        .is_err());
}

#[tokio::test]
async fn orcamento_aceito_vira_os_e_conclui() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let (hora, servico, cliente) = preparar(&app).await;
    let orc = orcamento_aceito(&app, servico, cliente).await;
    let d = app
        .chamar("os_do_orcamento", json!({ "orcamento_id": orc["id"] }))
        .await
        .unwrap();
    assert_eq!(d["valor_a_faturar"], "1500.00");
    assert!(d["descricao"]
        .as_str()
        .unwrap()
        .contains(orc["codigo"].as_str().unwrap()));
    let os = app
        .chamar("os_salvar", json!({ "dados": d }))
        .await
        .unwrap();
    assert_eq!(
        (os["origem"].as_str(), os["status"].as_str()),
        (Some("orcamento"), Some("aberta"))
    );
    let os = app
        .chamar("os_iniciar", json!({ "id": os["id"] }))
        .await
        .unwrap();
    // sem o checklist obrigatório e o relato, não conclui
    let erro = app
        .chamar("os_concluir", json!({ "id": os["id"], "conclusao": {} }))
        .await
        .unwrap_err();
    assert!(erro.to_string().contains("Limpar filtros"), "{erro}");
    let os = executar(&app, &os, hora).await;
    assert_eq!(
        os["dados"]["horas"][0]["valor_hora"], "110.00",
        "hora congelada"
    );
    assert_eq!(os["custo"], "290.00", "2 h × 110 + 2 × 35");
    let os = app
        .chamar(
            "os_concluir",
            json!({ "id": os["id"], "conclusao": { "recebido_por": "Ana", "cargo": "Síndica" } }),
        )
        .await
        .unwrap();
    assert_eq!(os["status"], "concluida");
    assert!(app
        .chamar("os_salvar", json!({ "id": os["id"], "dados": os["dados"] }))
        .await
        .is_err());
    depois_de_concluir(&app, &os).await;

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

#[tokio::test]
async fn fotos_no_cofre_e_auditoria() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    // o cofre do teste numa pasta temporária (não mexe no de verdade)
    std::env::set_var(
        "ENG_DADOS_DIR",
        std::env::temp_dir().join("eng-erp-teste-os"),
    );
    let (_, _, cliente) = preparar(&app).await;
    let mut d = app.chamar("os_nova", json!({})).await.unwrap();
    d["parceiro_id"] = json!(cliente);
    d["titulo"] = json!("Vazamento na casa de máquinas");
    let os = app
        .chamar("os_salvar", json!({ "dados": d }))
        .await
        .unwrap();
    assert_eq!(os["origem"], "avulsa");
    const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
    let os = app
        .chamar("os_foto_anexar", json!({ "id": os["id"], "nome": "IMG_1.PNG", "conteudo": format!("data:image/png;base64,{PNG}"), "legenda": "Antes" }))
        .await
        .unwrap();
    let f = &os["dados"]["fotos"][0];
    assert_eq!(
        (f["extensao"].as_str(), f["legenda"].as_str()),
        (Some("png"), Some("Antes"))
    );
    let src = app
        .chamar(
            "os_foto",
            json!({ "sha256": f["sha256"], "extensao": "png" }),
        )
        .await
        .unwrap();
    assert_eq!(
        src.as_str().unwrap(),
        format!("data:image/png;base64,{PNG}")
    );
    let rel = app
        .chamar("os_relatorio", json!({ "id": os["id"] }))
        .await
        .unwrap();
    assert!(
        rel.as_str().unwrap().contains("data:image/png;base64,")
            && rel.as_str().unwrap().contains("RASCUNHO")
    );
    assert!(app
        .chamar(
            "os_foto_anexar",
            json!({ "id": os["id"], "nome": "a.pdf", "conteudo": PNG })
        )
        .await
        .is_err());
    assert!(app
        .chamar("os_foto", json!({ "sha256": "../x", "extensao": "png" }))
        .await
        .is_err());
    let acoes: Vec<String> =
        sqlx::query_scalar("SELECT acao FROM auditoria WHERE entidade='os' ORDER BY id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(acoes, ["criar", "foto"]);

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

/// O resultado do contrato (1.0): o custo das OS (horas pelo custo da hora congelado e materiais)
/// sai do faturado; a OS cancelada não conta.
#[tokio::test]
async fn resultado_do_contrato_desconta_o_custo_das_os() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let (hora, servico, cliente) = preparar(&app).await;
    let id = contrato(&app, servico, cliente).await;
    app.chamar("os_gerar", json!({})).await.unwrap();
    let l = do_contrato(&app, id).await;
    let pmoc = l
        .iter()
        .find(|o| o["titulo"].as_str().unwrap().starts_with("PMOC mensal"))
        .unwrap();
    let o = app
        .chamar("os_ver", json!({ "id": pmoc["id"] }))
        .await
        .unwrap();
    executar(&app, &o, hora).await;
    let r = app
        .chamar("resultado_contrato", json!({ "id": id }))
        .await
        .unwrap();
    // 2 h × R$ 110 + 2 filtros × R$ 35
    assert_eq!(r["custo_os"], "290.00", "{r}");
    assert_eq!(r["horas"], "2", "{r}");
    assert_eq!(r["os_total"].as_u64().unwrap() as usize, l.len());
    assert!(r["recebido"].is_null(), "sem o Financeiro, sem recebido");
    let visita = l
        .iter()
        .find(|o| o["titulo"].as_str().unwrap().starts_with("Visita"));
    if let Some(v) = visita {
        app.chamar(
            "os_cancelar",
            json!({ "id": v["id"], "cancelamento": { "motivo": "Cliente remarcou" } }),
        )
        .await
        .unwrap();
        let r2 = app
            .chamar("resultado_contrato", json!({ "id": id }))
            .await
            .unwrap();
        assert_eq!(r2["os_total"].as_u64().unwrap() as usize, l.len() - 1);
    }
    db.close().await;
    comum::apagar_banco(&cfg).await;
}
