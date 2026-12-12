//! Testes dos modelos de checklist da fase 11 com PostgreSQL de verdade (ver `comum`):
//!   [F11-R02] o modelo é gravado, copiado e arquivado com a auditoria; o nome não se repete; o tipo escolhe o
//!             modelo e a inspeção nova começa pelas perguntas dele, com as assinaturas pedidas;
//!   [F11-R03] o PDF da inspeção sai pelos blocos do modelo, com a medição, a seção e a assinatura; a prévia abre;
//!   [F11-R04] a biblioteca guarda só PNG e JPEG; o logo do cliente entra no relatório; o celular recebe os dois;
//!   [F11-R07] o tema: a fonte, o tamanho e a cor dos títulos, dos subtítulos e do texto; os temas do Denys
//!             gravados com nome, mudados e arquivados;
//!   [F11-R06] o modelo pronto vira um modelo do Denys com a marca de onde veio.
//! Dados fictícios.

mod comum;

use base64::Engine;
use chrono::Days;
use eng_erp_nucleo::App;
use serde_json::{json, Value};

/// Uma imagem PNG de 1×1 (fictícia).
const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// O modelo do teste: uma medição de tensão, uma pergunta de conformidade, uma assinatura obrigatória e um
/// relatório com a imagem da biblioteca, o logo do cliente, os dados escolhidos e as assinaturas.
fn modelo(imagem_id: i64) -> Value {
    json!({
        "nome": "Elevador — modelo do teste",
        "norma": "ABNT NBR 16200",
        "itens": [
            { "id": "t", "texto": "Tensão no painel", "formato": "medicao", "unidade": "V", "minimo": 200, "maximo": 240,
              "secao": "Elétrica", "referencia": "NR-10" },
            { "id": "f", "texto": "Freio de segurança", "secao": "Segurança", "referencia": "ABNT NBR 16200" }
        ],
        "assinaturas": [{ "papel": "Responsável na obra", "obrigatoria": true }],
        "relatorio": {
            "cor": "#0f766e",
            "titulos": { "fonte": "courier", "tamanho": 18, "cor": "#b91c1c", "negrito": true },
            "subtitulos": { "fonte": "times", "tamanho": 12, "cor": "#0f766e", "negrito": true },
            "texto": { "fonte": "times", "tamanho": 10, "cor": "#111827" },
            "rodape": "{equipamento} · {data}",
            "blocos": [
                { "bloco": "imagens", "alinhamento": "espalhado",
                  "imagens": [{ "origem": format!("biblioteca:{imagem_id}"), "altura": 30 },
                              { "origem": "logo_cliente", "altura": 30 }] },
                { "bloco": "titulo", "texto": "Laudo do {equipamento}", "tamanho": 16, "alinhamento": "centro" },
                { "bloco": "dados", "chaves": ["cliente", "obra", "proxima"], "colunas": 3 },
                { "bloco": "checklist", "titulo": "Perguntas", "por_secao": true, "referencia": true,
                  "observacao": true, "fotos": true, "resumo": true },
                { "bloco": "assinaturas", "titulo": "Assinaturas", "colunas": 2 }
            ]
        }
    })
}

#[tokio::test]
async fn f11_modelos_de_checklist() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let imagem = biblioteca(&app).await;
    let m = modelo_gravado(&app, imagem).await;
    let (equipamento, cliente) = equipamento_com_modelo(&app, &m).await;
    ok(
        &app,
        "equipamento_logo_cliente_salvar",
        json!({ "parceiro_id": cliente, "nome": "logo.png", "conteudo": PNG }),
    )
    .await;
    inspecao_pelo_modelo(&app, equipamento, &m).await;
    celular(&app, &m).await;
    prontos(&app).await;
    temas(&app).await;
    // a auditoria de cada gravação, na mesma transação
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM auditoria WHERE entidade IN ('equipamento_modelo', 'equipamento_imagem', \
         'logo_cliente', 'equipamento_tema')",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert!(
        n >= 5,
        "criar, editar, copiar, arquivar, imagem e logo ({n})"
    );
    comum::apagar_banco(&cfg).await;
}

/// [F11-R04] a biblioteca guarda o PNG e recusa o que não é imagem; devolve o id.
async fn biblioteca(app: &App) -> i64 {
    let i = ok(
        app,
        "equipamento_imagem_guardar",
        json!({ "nome": "Selo do CREA.png", "conteudo": PNG }),
    )
    .await;
    assert_eq!(i["nome"], "Selo do CREA");
    assert!(i["endereco"]
        .as_str()
        .unwrap()
        .starts_with("data:image/png;base64,"));
    for nome in ["selo.webp", "selo.pdf"] {
        assert!(app
            .chamar(
                "equipamento_imagem_guardar",
                json!({ "nome": nome, "conteudo": PNG })
            )
            .await
            .is_err());
    }
    i["id"].as_i64().unwrap()
}

/// [F11-R02] grava, recusa o nome repetido, edita, copia e arquiva a cópia; devolve o modelo.
async fn modelo_gravado(app: &App, imagem: i64) -> Value {
    let m = ok(
        app,
        "equipamento_modelo_salvar",
        json!({ "dados": modelo(imagem) }),
    )
    .await;
    assert_eq!(m["dados"]["itens"].as_array().unwrap().len(), 2);
    assert_eq!(m["dados"]["relatorio"]["texto"]["fonte"], "times");
    assert_eq!(
        m["dados"]["relatorio"]["titulos"]["cor"], "#b91c1c",
        "[F11-R07] a letra de cada parte"
    );
    assert!(
        app.chamar(
            "equipamento_modelo_salvar",
            json!({ "dados": modelo(imagem) })
        )
        .await
        .is_err(),
        "o nome não se repete"
    );
    let mut sem_imagem = modelo(999_999);
    sem_imagem["nome"] = "Outro".into();
    assert!(app
        .chamar("equipamento_modelo_salvar", json!({ "dados": sem_imagem }))
        .await
        .is_err());
    let mut d = m["dados"].clone();
    d["descricao"] = "Descrição nova".into();
    let m = ok(
        app,
        "equipamento_modelo_salvar",
        json!({ "id": m["id"], "dados": d }),
    )
    .await;
    assert_eq!(m["dados"]["descricao"], "Descrição nova");
    let copia = ok(app, "equipamento_modelo_copiar", json!({ "id": m["id"] })).await;
    assert_eq!(copia["dados"]["nome"], "Elevador — modelo do teste (cópia)");
    ok(
        app,
        "equipamento_modelo_arquivar",
        json!({ "id": copia["id"], "arquivar": true }),
    )
    .await;
    let lista = ok(app, "equipamento_modelo_listar", json!({})).await;
    assert_eq!(lista.as_array().unwrap().len(), 1);
    // [F11-R03] a prévia com os dados de exemplo
    let previa = ok(
        app,
        "equipamento_modelo_previa",
        json!({ "dados": m["dados"] }),
    )
    .await;
    assert!(previa
        .as_str()
        .unwrap()
        .starts_with("data:application/pdf;base64,"));
    // [F12-R02] a prévia do laudo do modelo
    let laudo = ok(
        app,
        "equipamento_modelo_previa",
        json!({ "dados": m["dados"], "laudo": true }),
    )
    .await;
    assert!(
        laudo
            .as_str()
            .unwrap()
            .starts_with("data:application/pdf;base64,")
            && laudo != previa
    );
    m
}

/// O tipo de equipamento com o modelo e um equipamento dele numa obra; devolve (equipamento, cliente).
async fn equipamento_com_modelo(app: &App, m: &Value) -> (i64, i64) {
    let tipo = ok(
        app,
        "equipamento_tipo_salvar",
        json!({ "dados": { "nome": "Elevador do teste", "campos": [], "checklist": [],
            "periodicidade": { "numero": 1, "unidade": "meses" }, "modelo_id": m["id"] } }),
    )
    .await;
    assert_eq!(tipo["dados"]["modelo_id"], m["id"]);
    // o modelo escolhido por um tipo em uso não arquiva
    assert!(app
        .chamar(
            "equipamento_modelo_arquivar",
            json!({ "id": m["id"], "arquivar": true })
        )
        .await
        .is_err());
    let c = ok(
        app,
        "parceiro_salvar",
        json!({ "dados": { "nome": "Locadora Exemplo da Fase 11", "cliente": true } }),
    )
    .await;
    let e = ok(
        app,
        "equipamento_salvar",
        json!({ "dados": { "parceiro_id": c["id"], "tipo_id": tipo["id"], "identificacao": "Elevador 11" } }),
    )
    .await;
    let o = ok(
        app,
        "obra_salvar",
        json!({ "dados": { "nome": "Obra Exemplo 11" } }),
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
    (id, c["id"].as_i64().unwrap())
}

/// [F11-R02] [F11-R03] [F11-R04] a inspeção começa pelo modelo; o PDF sai pelos blocos dele.
async fn inspecao_pelo_modelo(app: &App, equipamento: i64, m: &Value) {
    let comeco = ok(
        app,
        "inspecao_comecar",
        json!({ "equipamento_id": equipamento }),
    )
    .await;
    assert_eq!(comeco["checklist"][0]["formato"], "medicao");
    assert_eq!(comeco["modelo"]["id"], m["id"]);
    assert_eq!(
        comeco["modelo"]["assinaturas"][0]["papel"],
        "Responsável na obra"
    );
    let assinatura = ok(
        app,
        "inspecao_foto_guardar",
        json!({ "nome": "assinatura.png", "conteudo": PNG }),
    )
    .await;
    let itens: Vec<Value> = comeco["checklist"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            let mut r = i.clone();
            if i["formato"] == "medicao" {
                r["valor"] = "250".into();
                r["resposta"] = "conforme".into();
            } else {
                r["resposta"] = "conforme".into();
            }
            r
        })
        .collect();
    let i = ok(
        app,
        "inspecao_registrar",
        json!({ "dados": { "uuid": "8f0d4c4e-0000-4000-8000-000000000011", "equipamento_id": equipamento,
            "data": eng_sistema::db::hoje(), "itens": itens, "pendencias": [], "modelo_id": m["id"],
            "assinaturas": [{ "papel": "Responsável na obra", "nome": "Fulano Exemplo", "cargo": "Mestre de obras",
                              "imagem": assinatura }] } }),
    )
    .await;
    assert_eq!(
        i["itens"][0]["resposta"], "nao_conforme",
        "250 V fora da faixa de 200 a 240 V"
    );
    assert_eq!(i["modelo_id"], m["id"]);
    assert_eq!(i["assinaturas"][0]["nome"], "Fulano Exemplo");
    let texto = texto_do_pdf(app, &i).await;
    for esperado in [
        "Laudo do Elevador 11",
        "Locadora Exemplo da Fase 11",
        "Elétrica",
        "Referência: NR-10",
        "Resposta: 250 V (de 200 a 240 V)",
        "Fulano Exemplo",
        "Elevador 11 · ",
    ] {
        assert!(
            texto.contains(esperado),
            "falta \"{esperado}\" no PDF: {texto}"
        );
    }
}

/// O texto da primeira página do PDF da inspeção (o documento da locadora).
async fn texto_do_pdf(app: &App, i: &Value) -> String {
    let d = ok(
        app,
        "documento_ver",
        json!({ "id": i["resumo"]["documento_id"] }),
    )
    .await;
    let c = ok(
        app,
        "documento_conteudo",
        json!({ "revisao_id": d["revisoes"][0]["id"] }),
    )
    .await;
    let pdf = base64::engine::general_purpose::STANDARD
        .decode(c["conteudo"].as_str().unwrap())
        .unwrap();
    let doc = lopdf::Document::load_mem(&pdf).unwrap();
    let paginas: Vec<u32> = doc.get_pages().keys().copied().collect();
    doc.extract_text(&paginas).unwrap()
}

/// [F11-R04] [F11-R05] o celular recebe o modelo do tipo, a imagem da biblioteca e o logo do cliente.
async fn celular(app: &App, m: &Value) {
    let d = ok(app, "campo_dados", json!({})).await;
    assert_eq!(d["modelos"].as_array().unwrap().len(), 1);
    assert_eq!(d["modelos"][0]["id"], m["id"]);
    assert_eq!(d["imagens"].as_array().unwrap().len(), 1);
    assert_eq!(d["logos_clientes"].as_array().unwrap().len(), 1);
}

/// [F11-R06] [F20-R02] os nove modelos prontos (a grua entrou na fase 20); o usado vira modelo do Denys com a marca.
async fn prontos(app: &App) {
    let p = ok(app, "equipamento_modelo_prontos", json!({})).await;
    assert_eq!(p.as_array().unwrap().len(), 9);
    let m = ok(
        app,
        "equipamento_modelo_usar_pronto",
        json!({ "chave": "betoneira" }),
    )
    .await;
    assert_eq!(m["dados"]["nome"], "Betoneira");
    assert_eq!(m["pronto"], "betoneira");
    let de_novo = ok(
        app,
        "equipamento_modelo_usar_pronto",
        json!({ "chave": "betoneira" }),
    )
    .await;
    assert_eq!(de_novo["dados"]["nome"], "Betoneira (cópia)");
}

/// [F11-R07] os temas do Denys: grava com nome, recusa o nome repetido e a cor errada, muda e arquiva.
async fn temas(app: &App) {
    let tema = |cor: &str| {
        json!({ "cor": cor,
            "titulos": { "fonte": "times", "tamanho": 40, "cor": "#1f2937", "negrito": true },
            "subtitulos": { "fonte": "times", "tamanho": 13, "cor": "#374151", "negrito": true },
            "texto": { "fonte": "helvetica", "tamanho": 10, "cor": "#111827" } })
    };
    let t = ok(
        app,
        "equipamento_tema_salvar",
        json!({ "nome": "Laudos da locadora", "dados": tema("#0F766E") }),
    )
    .await;
    assert_eq!(t["dados"]["cor"], "#0f766e");
    assert_eq!(
        t["dados"]["titulos"]["tamanho"], 28.0,
        "o título vai até 28 pontos"
    );
    let repetido = json!({ "nome": "laudos da locadora", "dados": tema("#000000") });
    assert!(app
        .chamar("equipamento_tema_salvar", repetido)
        .await
        .is_err());
    let sem_cor = json!({ "nome": "Outro", "dados": tema("verde") });
    assert!(app
        .chamar("equipamento_tema_salvar", sem_cor)
        .await
        .is_err());
    let mudado = json!({ "id": t["id"], "nome": "Laudos da locadora", "dados": tema("#b91c1c") });
    assert_eq!(
        ok(app, "equipamento_tema_salvar", mudado).await["dados"]["cor"],
        "#b91c1c"
    );
    ok(
        app,
        "equipamento_tema_arquivar",
        json!({ "id": t["id"], "arquivar": true }),
    )
    .await;
    assert_eq!(
        ok(app, "equipamento_tema_listar", json!({}))
            .await
            .as_array()
            .unwrap()
            .len(),
        0
    );
    let arquivados = ok(
        app,
        "equipamento_tema_listar",
        json!({ "arquivados": true }),
    )
    .await;
    assert_eq!(arquivados.as_array().unwrap().len(), 1, "nada é apagado");
}
