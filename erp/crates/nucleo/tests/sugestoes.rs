//! As sugestões da IA (0.8) com PostgreSQL (`ENG_TEST_PG`) e uma IA falsa (servidor compatível com
//! OpenAI numa porta local): sem a IA, cada sugestão sai pelo caminho sem IA com o aviso; com a IA,
//! a resposta dela é conferida (só serviço do catálogo, texto não vazio). O Prumo do ERP escolhe uma
//! ferramenta do ERP. A nota em XML é lida sem IA. Nada disso grava. Dados fictícios.

mod comum;

use axum::routing::post;
use axum::{Json, Router};
use base64::Engine;
use eng_erp_nucleo::app::App;
use serde_json::{json, Value};

/// A IA falsa: responde pelo começo do texto do sistema de cada pedido.
async fn ia_falsa(Json(p): Json<Value>) -> Json<Value> {
    let sistema = p["messages"][0]["content"].as_str().unwrap_or("");
    let usuario = p["messages"][1]["content"].as_str().unwrap_or("");
    let conteudo = if sistema.contains("monta orçamentos") {
        // o id do PMOC na lista de candidatos ("- 12: PMOC mensal (cobrado por mes)")
        let id = usuario
            .lines()
            .find(|l| l.starts_with("- ") && l.contains("PMOC"))
            .and_then(|l| l.trim_start_matches("- ").split(':').next())
            .unwrap_or("0");
        json!({ "itens": [ { "servico": id, "quantidade": 12, "motivo": "PMOC dos 12 aparelhos" },
                           { "servico": "999999", "quantidade": 1, "motivo": "inventado" } ] })
    } else if sistema.contains("redige textos") {
        json!({ "texto": "Texto redigido pela IA a partir dos fatos do texto-base." })
    } else if sistema.contains("Você é o Prumo") {
        json!({ "acao": "resumo_os", "mensagem": "Vou olhar as OS." })
    } else {
        json!({})
    };
    Json(json!({ "choices": [ { "message": { "content": conteudo.to_string() } } ] }))
}

async fn subir_ia() -> String {
    let rotas = Router::new().route("/v1/chat/completions", post(ia_falsa));
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(ouvinte, rotas).await.ok() });
    format!("http://127.0.0.1:{porta}")
}

/// O catálogo (PMOC e laudo NR-13), um cliente, um orçamento, uma OS avulsa e um contrato.
async fn preparar(app: &App) -> (i64, i64, i64) {
    app.chamar(
        "empresa_salvar",
        json!({ "dados": { "razao_social": "Engenharia Exemplo Ltda", "cnpj": "98765432000198" } }),
    )
    .await
    .unwrap();
    let pmoc = app
        .chamar("servico_salvar", json!({ "dados": { "nome": "PMOC mensal", "unidade": "mes", "preco_base": "1500", "recorrente": true,
            "checklist": [ { "texto": "Limpar filtros", "obrigatorio": true }, { "texto": "Medir temperatura" } ] } }))
        .await
        .unwrap();
    app.chamar("servico_salvar", json!({ "dados": { "nome": "Laudo de caldeira NR-13", "unidade": "servico", "preco_base": "3000" } }))
        .await
        .unwrap();
    let c = app
        .chamar(
            "parceiro_salvar",
            json!({ "dados": { "nome": "Condomínio Exemplo", "cliente": true } }),
        )
        .await
        .unwrap();
    let (s, c) = (pmoc["id"].as_i64().unwrap(), c["id"].as_i64().unwrap());
    let mut d = app.chamar("orcamento_novo", json!({})).await.unwrap();
    let item = app
        .chamar("orcamento_item_do_catalogo", json!({ "servico_id": s }))
        .await
        .unwrap();
    d["parceiro_id"] = json!(c);
    d["titulo"] = json!("PMOC do bloco A");
    d["prazo_execucao"] = json!("10 dias úteis");
    d["opcoes"][0]["itens"] = json!([item]);
    let orc = app
        .chamar("orcamento_salvar", json!({ "dados": d }))
        .await
        .unwrap();
    let os = app
        .chamar("os_salvar", json!({ "dados": { "parceiro_id": c, "titulo": "Visita de manutenção",
            "checklist": [ { "texto": "Limpar filtros", "situacao": "ok" }, { "texto": "Dreno entupido", "situacao": "nao_ok", "obs": "desentupido" } ],
            "horas": [ { "quem": "Técnico", "horas": "3" } ] } }))
        .await
        .unwrap();
    let hoje = eng_sistema::db::hoje();
    let ct = app
        .chamar("contrato_salvar", json!({ "dados": { "parceiro_id": c, "titulo": "PMOC do bloco B", "tipo": "recorrente",
            "inicio": hoje, "fim": hoje + chrono::Months::new(12), "valor_periodo": "900", "periodicidade_meses": 1,
            "dia_vencimento": 10, "aviso_dias": 30, "indice_reajuste": "ipca",
            "itens": [ { "servico_id": s, "descricao": "PMOC mensal", "quantidade": "1", "recorrente": true } ] } }))
        .await
        .unwrap();
    (
        orc["id"].as_i64().unwrap(),
        os["id"].as_i64().unwrap(),
        ct["id"].as_i64().unwrap(),
    )
}

const NFE: &str = r#"<nfeProc><NFe><infNFe><ide><nNF>4521</nNF><dhEmi>2026-11-10T09:00:00-03:00</dhEmi></ide>
<emit><CNPJ>11222333000181</CNPJ><xNome>Fornecedora Exemplo Ltda</xNome></emit><dest><CNPJ>98765432000198</CNPJ></dest>
<det><prod><xProd>Filtro de ar G4</xProd></prod></det><total><ICMSTot><vNF>1250.40</vNF></ICMSTot></total></infNFe></NFe></nfeProc>"#;

/// Sem a IA: cada sugestão sai pelo caminho sem IA, com o aviso e os fatos certos.
async fn sem_a_ia(app: &App, pedido: &Value, calls: &[(&str, Value)]) {
    let pedido = pedido.clone();
    // sem a IA: o caminho sem IA, com o aviso
    let s = app.chamar("sugestao_itens", pedido.clone()).await.unwrap();
    assert_eq!(
        (s["com_ia"].as_bool(), s["valor"][0]["nome"].as_str()),
        (Some(false), Some("PMOC mensal"))
    );
    assert!(s["aviso"].as_str().unwrap().contains("IA local"));
    let textos_sem: Vec<String> = {
        let mut l = vec![];
        for (c, a) in calls {
            let r = app.chamar(c, a.clone()).await.unwrap();
            assert_eq!(r["com_ia"], false, "{c}");
            l.push(r["valor"].as_str().unwrap().to_string());
        }
        l
    };
    assert!(
        textos_sem[0].contains("Condomínio Exemplo") && textos_sem[0].contains("10 dias úteis"),
        "{}",
        textos_sem[0]
    );
    assert!(
        textos_sem[1].contains("Dreno entupido (desentupido)") && textos_sem[1].contains("3 h"),
        "{}",
        textos_sem[1]
    );
    assert!(
        textos_sem[2].contains("R$ 900,00 por mês") && textos_sem[2].contains("IPCA"),
        "{}",
        textos_sem[2]
    );
}

/// A nota em XML: lida pelas marcas, o emitente (não a própria empresa); foto é recusada.
async fn nota_em_xml(app: &App) {
    // a nota em XML: lida pelas marcas, o emitente (não a própria empresa)
    let x = base64::engine::general_purpose::STANDARD.encode(NFE);
    let n = app
        .chamar(
            "sugestao_nota",
            json!({ "nome": "nota.xml", "conteudo": x }),
        )
        .await
        .unwrap();
    assert_eq!(
        (
            n["valor"]["documento"].as_str(),
            n["valor"]["valor"].as_str()
        ),
        (Some("11222333000181"), Some("1250.40"))
    );
    let y = base64::engine::general_purpose::STANDARD.encode("foto");
    assert!(app
        .chamar(
            "sugestao_nota",
            json!({ "nome": "foto.jpg", "conteudo": y })
        )
        .await
        .is_err());
}

/// Com a IA (falsa): os itens conferidos, os textos dela e o Prumo escolhendo a ferramenta.
async fn com_a_ia(app: &App, pedido: Value, calls: &[(&str, Value)]) {
    // com a IA (falsa): os itens conferidos e os textos dela
    let url = subir_ia().await;
    app.mudar_config(|c| c.ia.url_externa = Some(url))
        .await
        .unwrap();
    let s = app.chamar("sugestao_itens", pedido).await.unwrap();
    assert_eq!(s["com_ia"], true, "{s}");
    assert_eq!(
        s["valor"].as_array().unwrap().len(),
        1,
        "o serviço inventado ficou de fora: {s}"
    );
    assert_eq!(
        (
            s["valor"][0]["quantidade"].as_str(),
            s["valor"][0]["motivo"].as_str()
        ),
        (Some("12"), Some("PMOC dos 12 aparelhos"))
    );
    for (c, a) in calls {
        let r = app.chamar(c, a.clone()).await.unwrap();
        assert_eq!(
            (
                r["com_ia"].as_bool(),
                r["valor"].as_str().map(|t| t.starts_with("Texto redigido"))
            ),
            (Some(true), Some(true)),
            "{c}"
        );
    }
    // o Prumo do ERP escolhe uma ferramenta do ERP
    let p = app
        .chamar(
            "assistente_passo",
            json!({ "historico": [ { "papel": "usuario", "texto": "como estão as OS?" } ] }),
        )
        .await
        .unwrap();
    assert_eq!(p["acao"]["ferramenta"].as_str(), Some("resumo_os"), "{p}");
}

#[tokio::test]
async fn sugestoes_da_ia() {
    // a configuração deste teste num arquivo só dele (a IA falsa não pode ir para a config da máquina)
    let config = std::env::temp_dir().join(format!(
        "eng-erp-teste-sugestoes-{}.toml",
        std::process::id()
    ));
    std::fs::remove_file(&config).ok();
    std::env::set_var("ENG_CONFIG", &config);
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let (orc, os, ct) = preparar(&app).await;
    let pedido = json!({ "pedido": "Preciso do PMOC de 12 aparelhos de ar-condicionado" });
    let calls = [
        ("sugestao_apresentacao", json!({ "id": orc })),
        ("sugestao_relato", json!({ "id": os })),
        ("sugestao_resumo_contrato", json!({ "id": ct })),
    ];
    sem_a_ia(&app, &pedido, &calls).await;
    nota_em_xml(&app).await;
    com_a_ia(&app, pedido, &calls).await;
    // nada foi gravado pelas sugestões
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM auditoria WHERE acao LIKE 'sugest%'")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(n, 0);
    comum::apagar_banco(&cfg).await;
    std::fs::remove_file(&config).ok();
}
