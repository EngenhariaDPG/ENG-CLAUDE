//! Testes da 0.4 (contratos: do orçamento aceito ao contrato, parcelas, aditivo, reajuste,
//! renovação, encerramento e cancelamento) com PostgreSQL de verdade (ver `comum`). Dados fictícios.

mod comum;

use eng_erp_nucleo::App;
use serde_json::{json, Value};

/// Um cliente fictício com uma contato. Devolve o id do cliente.
async fn cliente(app: &App) -> i64 {
    let c = app
        .chamar(
            "parceiro_salvar",
            json!({ "dados": { "nome": "Condomínio Exemplo", "cliente": true,
                "contatos": [ { "nome": "Ana", "cargo": "Síndica" } ] } }),
        )
        .await
        .unwrap();
    c["id"].as_i64().unwrap()
}

/// Um PMOC mensal de R$ 900 de 01/11/2026 a 31/10/2027, com implantação de R$ 500 em 10/11/2026.
fn pmoc(cliente: i64) -> Value {
    json!({
        "parceiro_id": cliente, "titulo": "PMOC do bloco B", "tipo": "recorrente",
        "inicio": "2026-11-01", "fim": "2027-10-31", "valor_periodo": "900",
        "periodicidade_meses": 1, "dia_vencimento": 10, "vence_mes_seguinte": true, "aviso_dias": 30,
        "indice_reajuste": "ipca",
        "parcelas_avulsas": [ { "descricao": "Implantação", "valor": "500", "vencimento": "2026-11-10" } ],
        "itens": [ { "descricao": "PMOC mensal", "quantidade": "12", "unidade": "mês", "recorrente": true } ],
        "retencoes": { "inss": "11" }
    })
}

/// Grava e ativa o contrato; devolve o completo.
async fn ativo(app: &App, dados: Value) -> Value {
    let c = app
        .chamar("contrato_salvar", json!({ "dados": dados }))
        .await
        .unwrap();
    app.chamar("contrato_ativar", json!({ "id": c["id"] }))
        .await
        .unwrap()
}

/// As parcelas previstas: (competência ou descrição, valor).
fn previstas(c: &Value) -> Vec<(String, String)> {
    c["parcelas"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["status"] == "prevista")
        .map(|p| {
            let quando = p["competencia"]
                .as_str()
                .unwrap_or(p["descricao"].as_str().unwrap());
            (quando.to_string(), p["valor"].as_str().unwrap().to_string())
        })
        .collect()
}

/// Um orçamento de dois laudos a R$ 1.500 para o cliente, conferindo que antes do aceite ele não
/// vira contrato; devolve o orçamento já aceito pela Ana.
async fn orcamento_aceito(app: &App, cli: i64) -> Value {
    let mut o = app.chamar("orcamento_novo", json!({})).await.unwrap();
    o["parceiro_id"] = json!(cli);
    o["titulo"] = json!("Laudo NR-13");
    o["opcoes"][0]["itens"] =
        json!([ { "descricao": "Laudo", "quantidade": "2", "preco_unitario": "1500" } ]);
    let o = app
        .chamar("orcamento_salvar", json!({ "dados": o }))
        .await
        .unwrap();
    let id = o["id"].clone();
    assert!(app
        .chamar("contrato_do_orcamento", json!({ "orcamento_id": id }))
        .await
        .is_err());
    app.chamar(
        "orcamento_aceitar",
        json!({ "id": id, "aceite": { "opcao": 0, "por": "Ana" } }),
    )
    .await
    .unwrap()
}

/// Encerra o avulso: a parcela "na entrega" passa a vencer no dia; depois disso nada muda.
async fn encerrar_avulso(app: &App, c: &Value) {
    let fim = app
        .chamar(
            "contrato_terminar",
            json!({ "id": c["id"], "encerramento": { "status": "encerrado" } }),
        )
        .await
        .unwrap();
    assert_eq!(fim["status"], "encerrado");
    let entrega = fim["parcelas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["descricao"] == "Na entrega")
        .unwrap();
    assert!(entrega["vencimento"].is_string(), "{entrega}");
    assert!(app
        .chamar(
            "contrato_reajustar",
            json!({ "id": c["id"], "reajuste": { "percentual": "4" } })
        )
        .await
        .is_err());
}

#[tokio::test]
async fn do_orcamento_aceito_ao_contrato_avulso() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let cli = cliente(&app).await;
    let o = orcamento_aceito(&app, cli).await;
    let id_orc = o["id"].clone();
    let mut d = app
        .chamar("contrato_do_orcamento", json!({ "orcamento_id": id_orc }))
        .await
        .unwrap();
    assert_eq!(
        (
            d["tipo"].as_str(),
            d["parcelas_avulsas"][0]["valor"].as_str()
        ),
        (Some("avulso"), Some("3000.00"))
    );
    // divide em entrada e na entrega, grava e ativa
    d["parcelas_avulsas"] = json!([
        { "descricao": "Entrada", "valor": "1500", "vencimento": "2026-11-05" },
        { "descricao": "Na entrega", "valor": "1500" } ]);
    let c = ativo(&app, d.clone()).await;
    assert!(c["codigo"].as_str().unwrap().starts_with("CTR-"));
    assert_eq!(c["status"], "ativo");
    assert_eq!(c["totais"]["total"], "3000.00");
    assert_eq!(c["totais"]["valor_aceite"], "3000.00");
    assert_eq!(c["orcamento_codigo"], o["codigo"]);
    // o mesmo orçamento não vira dois contratos
    let erro = app
        .chamar("contrato_do_orcamento", json!({ "orcamento_id": id_orc }))
        .await
        .unwrap_err();
    assert!(
        erro.to_string().contains(c["codigo"].as_str().unwrap()),
        "{erro}"
    );
    assert!(app
        .chamar("contrato_salvar", json!({ "dados": d }))
        .await
        .is_err());
    // ativo não se edita
    assert!(app
        .chamar(
            "contrato_salvar",
            json!({ "id": c["id"], "dados": c["dados"] })
        )
        .await
        .is_err());
    encerrar_avulso(&app, &c).await;

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

#[tokio::test]
async fn recorrente_gera_parcelas_e_reajusta() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let cli = cliente(&app).await;
    // a prévia não grava e mostra o que vai ser gerado
    let p = app
        .chamar("contrato_previa", json!({ "dados": pmoc(cli) }))
        .await
        .unwrap();
    assert_eq!(p["parcelas"].as_array().unwrap().len(), 13);
    assert_eq!(p["totais"]["total"], "11300.00");
    assert_eq!(p["totais"]["liquido"], "10057.00", "11.300 − 11% de INSS");
    let c = ativo(&app, pmoc(cli)).await;
    let l = previstas(&c);
    assert_eq!(l.len(), 13);
    assert_eq!(l[1], ("2026-11-01".into(), "900.00".into()));
    // reajuste de 4,68% a partir de 01/05/2027: só as de maio em diante sobem; a data-base anda
    let r = app
        .chamar("contrato_reajustar", json!({ "id": c["id"], "reajuste": { "percentual": "4.68", "a_partir_de": "2027-05-01" } }))
        .await
        .unwrap();
    let l = previstas(&r);
    assert!(l.contains(&("2027-04-01".into(), "900.00".into())));
    assert!(l.contains(&("2027-05-01".into(), "942.12".into())));
    assert_eq!(r["dados"]["valor_periodo"], "942.12");
    assert_eq!(r["dados"]["proximo_reajuste"], "2028-05-01");
    assert_eq!(
        r["alteracoes"][0]["descricao"],
        "Reajuste de 4,68% pelo IPCA (IBGE) a partir de 01/05/2027"
    );
    // o termo do reajuste
    let termo = app
        .chamar(
            "contrato_documento",
            json!({ "id": c["id"], "alteracao_id": r["alteracoes"][0]["id"] }),
        )
        .await
        .unwrap();
    assert!(termo
        .as_str()
        .unwrap()
        .contains("passa de R$ 900,00 para R$ 942,12"));

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

#[tokio::test]
async fn aditivo_de_valor_prazo_e_extra() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let cli = cliente(&app).await;
    let c = ativo(&app, pmoc(cli)).await;
    // sem descrição ou sem mudança, recusa
    assert!(app
        .chamar(
            "contrato_aditivo",
            json!({ "id": c["id"], "aditivo": { "descricao": "nada" } })
        )
        .await
        .is_err());
    // encurta para 31/03/2027, sobe para 1.100 desde jan/2027 e cobra 300 de um aparelho a mais
    let a = app
        .chamar(
            "contrato_aditivo",
            json!({ "id": c["id"], "aditivo": {
            "descricao": "Mais dois aparelhos e fim antecipado", "a_partir_de": "2027-01-01",
            "novo_valor_periodo": "1100", "novo_fim": "2027-03-31",
            "valor_adicional": "300", "vencimento_adicional": "2027-01-20" } }),
        )
        .await
        .unwrap();
    let l = previstas(&a);
    assert!(l.contains(&("2026-12-01".into(), "900.00".into())));
    assert!(l.contains(&("2027-03-01".into(), "1100.00".into())));
    assert!(
        !l.iter().any(|(q, _)| q == "2027-04-01"),
        "abril em diante cancelado"
    );
    assert!(l.contains(&("Aditivo nº 1 — PMOC do bloco B".into(), "300.00".into())));
    let canceladas = a["parcelas"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["status"] == "cancelada")
        .count();
    assert_eq!(canceladas, 7, "abr a out/2027");
    // estica de novo até 30/06/2027: abril a junho voltam pelo valor novo
    let b = app
        .chamar("contrato_aditivo", json!({ "id": c["id"], "aditivo": { "descricao": "Volta até junho", "novo_fim": "2027-06-30" } }))
        .await
        .unwrap();
    assert!(previstas(&b).contains(&("2027-06-01".into(), "1100.00".into())));
    assert_eq!(b["alteracoes"].as_array().unwrap().len(), 2);
    let termo = app
        .chamar(
            "contrato_documento",
            json!({ "id": c["id"], "alteracao_id": a["alteracoes"][0]["id"] }),
        )
        .await
        .unwrap();
    let termo = termo.as_str().unwrap();
    assert!(
        termo.contains("Termo aditivo nº 1") && termo.contains("R$ 300,00 a mais"),
        "{termo}"
    );

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

#[tokio::test]
async fn renovar_cancelar_painel_e_auditoria() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let cli = cliente(&app).await;
    let c = ativo(&app, pmoc(cli)).await;
    // renova 12 meses com 5% de reajuste: as parcelas novas já saem reajustadas
    let r = app
        .chamar(
            "contrato_renovar",
            json!({ "id": c["id"], "renovacao": { "reajuste": "5" } }),
        )
        .await
        .unwrap();
    assert_eq!(r["dados"]["fim"], "2028-10-31");
    let l = previstas(&r);
    assert_eq!(l.len(), 25);
    assert!(l.contains(&("2027-10-01".into(), "900.00".into())));
    assert!(l.contains(&("2027-11-01".into(), "945.00".into())));
    assert_eq!(r["dados"]["proximo_reajuste"], "2028-11-01");
    // cancelar precisa do motivo; com ele, as futuras são canceladas
    let sem_motivo = json!({ "id": c["id"], "encerramento": { "status": "cancelado" } });
    assert!(app.chamar("contrato_terminar", sem_motivo).await.is_err());
    let x = app
        .chamar(
            "contrato_terminar",
            json!({ "id": c["id"], "encerramento": {
            "status": "cancelado", "motivo": "pedido_do_cliente", "em": "2026-11-10" } }),
        )
        .await
        .unwrap();
    assert_eq!(x["status"], "cancelado");
    // cancelado em 10/11: a implantação (vence no dia) e a de novembro ficam; o resto cai
    assert_eq!(previstas(&x).len(), 2);
    let doc = app
        .chamar("contrato_documento", json!({ "id": c["id"] }))
        .await
        .unwrap();
    assert!(doc.as_str().unwrap().contains("CANCELADO"));
    // um rascunho descartado sai da lista; o painel conta os ativos
    let rasc = app
        .chamar("contrato_salvar", json!({ "dados": pmoc(cli) }))
        .await
        .unwrap();
    app.chamar("contrato_arquivar", json!({ "id": rasc["id"] }))
        .await
        .unwrap();
    assert_eq!(
        app.chamar("contrato_listar", json!({}))
            .await
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        1
    );
    ativo(&app, pmoc(cli)).await;
    let painel = app.chamar("contrato_painel", json!({})).await.unwrap();
    assert_eq!(painel["ativos"], 1);
    let acoes: Vec<String> =
        sqlx::query_scalar("SELECT acao FROM auditoria WHERE entidade='contrato' ORDER BY id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(
        acoes,
        ["criar", "ativar", "renovar", "cancelar", "criar", "arquivar", "criar", "ativar"]
    );

    db.close().await;
    comum::apagar_banco(&cfg).await;
}
