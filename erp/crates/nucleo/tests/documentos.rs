//! Testes da 1.1 (documentos, o GED) com PostgreSQL de verdade (ver `comum`): a ficha, o arquivo no
//! cofre e as revisões, o que o contrato pede e ainda falta, a validade no painel, a busca, o
//! arquivamento e a auditoria. Dados fictícios.

mod comum;

use base64::Engine;
use eng_erp_nucleo::App;
use serde_json::{json, Value};

const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::STANDARD;

/// Um cliente e um contrato em rascunho cujo serviço gera o "Laudo NR-13" e exige ART.
/// Devolve (id do cliente, id do contrato).
async fn preparar(app: &App) -> (i64, i64) {
    let c = app
        .chamar(
            "parceiro_salvar",
            json!({ "dados": { "nome": "Condomínio Exemplo", "cliente": true } }),
        )
        .await
        .unwrap();
    let hoje = eng_sistema::db::hoje();
    let ct = app
        .chamar("contrato_salvar", json!({ "dados": {
            "parceiro_id": c["id"], "titulo": "Inspeção da caldeira", "tipo": "avulso", "periodicidade_meses": 1,
            "inicio": hoje, "fim": hoje + chrono::Days::new(90), "dia_vencimento": 10, "aviso_dias": 30,
            "indice_reajuste": "nenhum",
            "itens": [ { "descricao": "Inspeção NR-13", "quantidade": "1", "preco_unitario": "1800", "exige_art": true,
                         "documentos": [ { "nome": "Laudo NR-13", "tipo": "gera" } ] } ],
            "parcelas_avulsas": [ { "descricao": "Na entrega", "valor": "1800", "vencimento": hoje } ] } }))
        .await
        .unwrap();
    (c["id"].as_i64().unwrap(), ct["id"].as_i64().unwrap())
}

/// O que o contrato pede: (nome, id do documento que atende).
async fn pendentes(app: &App, contrato: i64) -> Vec<(String, Option<i64>)> {
    let l = app
        .chamar(
            "documento_pendentes",
            json!({ "alvo": "contrato", "id": contrato }),
        )
        .await
        .unwrap();
    l.as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["nome"].as_str().unwrap().to_string(),
                p["documento_id"].as_i64(),
            )
        })
        .collect()
}

/// Anexa um arquivo em base64 (como o navegador manda).
async fn anexar(
    app: &App,
    id: Option<i64>,
    dados: Option<Value>,
    nome: &str,
    conteudo: &[u8],
) -> Value {
    app.chamar(
        "documento_anexar",
        json!({ "id": id, "dados": dados,
        "arquivo": { "nome": nome, "conteudo": B64.encode(conteudo), "observacao": "fictício" } }),
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn ficha_arquivo_revisoes_e_o_que_falta() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    // o cofre do teste numa pasta temporária (não mexe no de verdade)
    std::env::set_var(
        "ENG_DADOS_DIR",
        std::env::temp_dir().join("eng-erp-teste-documentos"),
    );
    let (cliente, contrato) = preparar(&app).await;
    assert_eq!(
        pendentes(&app, contrato).await,
        [("Laudo NR-13".to_string(), None), ("ART".to_string(), None)]
    );
    let vence = eng_sistema::db::hoje() + chrono::Days::new(10);
    let ficha = json!({ "tipo": "art", "titulo": "ART 1420 da inspeção", "numero": "1420",
        "validade": vence, "alvo": "contrato", "alvo_id": contrato });
    let d = anexar(
        &app,
        None,
        Some(ficha),
        "ART 1420.pdf",
        b"%PDF-1.4 ficticio rev 1",
    )
    .await;
    let id = d["resumo"]["id"].as_i64().unwrap();
    assert!(d["resumo"]["codigo"].as_str().unwrap().starts_with("DOC-"));
    assert_eq!(d["resumo"]["situacao"], "vencendo");
    assert!(d["resumo"]["alvo_nome"]
        .as_str()
        .unwrap()
        .contains("Condomínio Exemplo"));
    assert_eq!(
        pendentes(&app, contrato).await[1],
        ("ART".to_string(), Some(id))
    );

    // a revisão nova não apaga a antiga; a maior é a que vale
    let d = anexar(
        &app,
        Some(id),
        None,
        "ART 1420 retificada.pdf",
        b"%PDF-1.4 ficticio rev 2",
    )
    .await;
    let revs = d["revisoes"].as_array().unwrap();
    assert_eq!((revs.len(), revs[0]["revisao"].as_i64()), (2, Some(2)));
    assert_eq!(d["resumo"]["arquivo"], "ART 1420 retificada.pdf");
    let velha = app
        .chamar("documento_conteudo", json!({ "revisao_id": revs[1]["id"] }))
        .await
        .unwrap();
    assert_eq!(
        B64.decode(velha["conteudo"].as_str().unwrap()).unwrap(),
        b"%PDF-1.4 ficticio rev 1"
    );
    assert_eq!(velha["tipo"], "application/pdf");

    conferir_listas_e_painel(&app, cliente, id).await;
    conferir_recusas(&app, contrato, id).await;

    let acoes: Vec<String> = sqlx::query_scalar(
        "SELECT acao FROM auditoria WHERE entidade='documento' AND entidade_id=$1 ORDER BY id",
    )
    .bind(id)
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        acoes,
        ["criar", "revisao_1", "revisao_2", "arquivar", "desarquivar"]
    );
    db.close().await;
    comum::apagar_banco(&cfg).await;
}

/// A busca, o filtro do cliente e o painel (um vencendo do contrato, um vencido da empresa).
async fn conferir_listas_e_painel(app: &App, cliente: i64, id: i64) {
    let ontem = eng_sistema::db::hoje().pred_opt().unwrap();
    app.chamar(
        "documento_salvar",
        json!({ "dados": { "tipo": "licenca", "titulo": "Certidão do CREA",
        "alvo": "empresa", "validade": ontem } }),
    )
    .await
    .unwrap();
    // 1.3: o tipo é livre ("nesse caso era um boleto") e passa a aparecer na lista dos tipos
    app.chamar(
        "documento_salvar",
        json!({ "dados": { "tipo": " Boleto ", "titulo": "Boleto da parcela 1",
        "alvo": "empresa" } }),
    )
    .await
    .unwrap();
    let tipos = app.chamar("documento_tipos", json!({})).await.unwrap();
    assert!(tipos
        .as_array()
        .unwrap()
        .iter()
        .any(|t| t["valor"] == "Boleto" && t["proprio"] == true));
    let licenca = app
        .chamar(
            "documento_salvar",
            json!({ "dados": { "tipo": "Licença", "titulo": "Alvará",
        "alvo": "empresa" } }),
        )
        .await
        .unwrap();
    assert_eq!(
        licenca["resumo"]["dados"]["tipo"], "licenca",
        "o nome do que já vem vira o código"
    );
    // arquivado, não conta nas listas de baixo
    app.chamar(
        "documento_arquivar",
        json!({ "id": licenca["resumo"]["id"], "arquivar": true }),
    )
    .await
    .unwrap();
    let n = |v: Value| v.as_array().unwrap().len();
    let todos = app.chamar("documento_listar", json!({})).await.unwrap();
    assert_eq!(n(todos.clone()), 3, "a certidão, o boleto e a ART");
    assert_eq!(
        todos[0]["situacao"], "vencido",
        "o que vence primeiro no alto"
    );
    let do_cliente = app
        .chamar("documento_listar", json!({ "parceiro_id": cliente }))
        .await
        .unwrap();
    assert_eq!(
        (n(do_cliente.clone()), do_cliente[0]["id"].as_i64()),
        (1, Some(id))
    );
    for busca in ["1420", "retificada", "condominio", "crea"] {
        let l = app
            .chamar("documento_listar", json!({ "busca": busca }))
            .await
            .unwrap();
        assert_eq!(n(l), 1, "busca {busca}");
    }
    let l = app
        .chamar("documento_listar", json!({ "situacao": "vencido" }))
        .await
        .unwrap();
    assert_eq!(l[0]["dados"]["titulo"], "Certidão do CREA");
    let p = app.chamar("documento_painel", json!({})).await.unwrap();
    assert_eq!(
        (p["vencidos"].as_i64(), p["vencendo"].as_i64()),
        (Some(1), Some(1))
    );
}

/// O que não pode: ficha sem dono, dono que não existe, programa, anexar no arquivado.
async fn conferir_recusas(app: &App, contrato: i64, id: i64) {
    let sem_dono = json!({ "tipo": "laudo", "titulo": "Laudo", "alvo": "contrato" });
    assert!(app
        .chamar("documento_salvar", json!({ "dados": sem_dono }))
        .await
        .is_err());
    let fantasma = json!({ "tipo": "laudo", "titulo": "Laudo", "alvo": "os", "alvo_id": 9999 });
    assert!(app
        .chamar("documento_salvar", json!({ "dados": fantasma }))
        .await
        .is_err());
    let programa = app
        .chamar(
            "documento_anexar",
            json!({ "id": id, "arquivo": { "nome": "virus.exe", "conteudo": B64.encode(b"MZ") } }),
        )
        .await;
    assert!(programa.is_err());

    let d = app
        .chamar("documento_arquivar", json!({ "id": id, "arquivar": true }))
        .await
        .unwrap();
    assert_eq!(d["resumo"]["arquivado"], true);
    assert_eq!(
        pendentes(app, contrato).await[1].1,
        None,
        "o arquivado não atende mais"
    );
    let ativos = app
        .chamar(
            "documento_listar",
            json!({ "alvo": "contrato", "alvo_id": contrato }),
        )
        .await
        .unwrap();
    assert!(ativos.as_array().unwrap().is_empty());
    let arquivados = app
        .chamar("documento_listar", json!({ "arquivados": true }))
        .await
        .unwrap();
    assert_eq!(
        arquivados.as_array().unwrap().len(),
        2,
        "a ART e o alvará arquivado antes"
    );
    let r = app
        .chamar(
            "documento_anexar",
            json!({ "id": id, "arquivo": { "nome": "a.pdf", "conteudo": B64.encode(b"x") } }),
        )
        .await;
    assert!(r.is_err(), "não anexa no arquivado");
    app.chamar("documento_arquivar", json!({ "id": id, "arquivar": false }))
        .await
        .unwrap();
}
