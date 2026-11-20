//! Testes da fase 5 do acabamento no ERP (1.6, `docs/acabamento/fase-5.md`): o ERP dono do catálogo e
//! do preço conversa com um Eng CRM 2.44 simulado de verdade pela rede (HTTP, a chave, os tipos v1 e
//! v2). Os testes do lado do CRM estão em `crates/core/src/testes_integracao.rs` (`mod v2`). Dados
//! fictícios.

mod comum;

use axum::http::HeaderMap;
use axum::routing::{get, post, put};
use axum::{extract::State, Json, Router};
use chrono::NaiveDate;
use eng_erp_integracao::modelo::DadosConexao;
use eng_erp_integracao::repositorio::Integracao;
use eng_erp_integracao::{servico, sincronia};
use eng_erp_nucleo::App;
use eng_protocolo::integracao_v1::*;
use eng_protocolo::integracao_v2::*;
use serde_json::json;
use std::sync::{Arc, Mutex};

/// O Eng CRM 2.44 simulado: guarda o catálogo e os contratos que o ERP manda.
#[derive(Default)]
struct Crm {
    catalogo: Option<CatalogoV2>,
    contratos: Option<ContratosV2>,
    vezes_catalogo: usize,
}
type Estado = Arc<Mutex<Crm>>;

fn autorizado(cab: &HeaderMap) -> bool {
    cab.get("authorization").and_then(|v| v.to_str().ok()) == Some("Bearer chave-teste")
}

/// O serviço do CRM que vem na carga inicial (o ERP cria o dele e guarda o vínculo).
fn servico_do_crm() -> ServicoV1 {
    ServicoV1 {
        id_eng: 4,
        nome: "PMOC mensal".into(),
        unidade: "mes".into(),
        preco_base: "900".parse().unwrap(),
        exige_art: true,
        recorrente: true,
        validade_meses: Some(12),
        descricao: None,
        checklist: json!(["Limpar filtros"]),
        documentos: json!([]),
        arquivado: false,
    }
}

/// `PUT /integracao/v2/catalogo`: guarda e devolve a ligação (o que veio do CRM fica com o id de lá;
/// o resto ganha uma cópia nova, 100 + id no ERP).
async fn catalogo(State(e): State<Estado>, cab: HeaderMap, Json(c): Json<CatalogoV2>) -> Json<RecebidoV2> {
    assert!(autorizado(&cab));
    let ligacoes = c
        .servicos
        .iter()
        .map(|s| LigacaoV2 { id_erp: s.id_erp, id_eng: s.id_eng.unwrap_or(100 + s.id_erp) })
        .collect();
    let mut x = e.lock().unwrap();
    x.vezes_catalogo += 1;
    let r = RecebidoV2 { recebidos: c.servicos.len(), ligacoes, ..Default::default() };
    x.catalogo = Some(c);
    Json(r)
}

/// Sobe o Eng CRM simulado numa porta livre; devolve o endereço.
async fn subir(estado: Estado) -> String {
    let info = |cab: HeaderMap| async move {
        assert!(autorizado(&cab));
        Json(InfoV1 {
            produto: "Eng CRM".into(),
            versao: "2.44.0".into(),
            contrato: "1".into(),
            escritorio: "Engenharia Exemplo".into(),
            cnpj: None,
            ultimo_seq: 0,
        })
    };
    let rotas = Router::new()
        .route("/integracao/v1/info", get(info))
        .route("/integracao/v1/clientes", get(|| async { Json(Vec::<ClienteV1>::new()) }))
        .route("/integracao/v1/servicos", get(|| async { Json(vec![servico_do_crm()]) }))
        .route(
            "/integracao/v1/eventos",
            get(|| async { Json(EventosV1 { eventos: vec![], ate_seq: 0, mais: false }) }),
        )
        .route("/integracao/v1/confirmar", post(|| async { Json(json!({})) }))
        .route("/integracao/v1/avisos", post(|| async { Json(Vec::<RecebimentoV1>::new()) }))
        .route(
            "/integracao/v1/escritorio",
            get(|| async {
                Json(EscritorioV1 {
                    razao_social: "Engenharia Exemplo Ltda".into(),
                    cnpj: Some("11.222.333/0001-81".into()),
                    cidade: Some("Juiz de Fora".into()),
                    uf: Some("MG".into()),
                    dados_bancarios: Some("Banco Exemplo, agência 0001".into()),
                    ..Default::default()
                })
            }),
        )
        .route("/integracao/v2/catalogo", put(catalogo))
        .route(
            "/integracao/v2/contratos",
            put(|State(e): State<Estado>, Json(c): Json<ContratosV2>| async move {
                let r = RecebidoV2 { recebidos: c.contratos.len(), ..Default::default() };
                e.lock().unwrap().contratos = Some(c);
                Json(r)
            }),
        )
        .with_state(estado);
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(ouvinte, rotas).await.ok() });
    format!("http://127.0.0.1:{porta}")
}

/// Um cliente com CNPJ e um contrato ativo dele (PMOC de R$ 900 por mês).
async fn contrato_ativo(app: &App) -> i64 {
    let c = app
        .chamar(
            "parceiro_salvar",
            json!({ "dados": { "nome": "Laticínio Exemplo", "cliente": true, "tipo_pessoa": "pj", "documento": "22333444000181" } }),
        )
        .await
        .unwrap();
    let dados = json!({
        "parceiro_id": c["id"], "titulo": "PMOC da fábrica", "tipo": "recorrente",
        "inicio": "2026-11-01", "fim": "2027-10-31", "valor_periodo": "900",
        "periodicidade_meses": 1, "dia_vencimento": 10, "vence_mes_seguinte": true, "aviso_dias": 30,
        "indice_reajuste": "ipca",
        "itens": [ { "descricao": "PMOC mensal", "quantidade": "12", "unidade": "mês", "recorrente": true } ]
    });
    let k = app.chamar("contrato_salvar", json!({ "dados": dados })).await.unwrap();
    app.chamar("contrato_ativar", json!({ "id": k["id"] })).await.unwrap();
    k["id"].as_i64().unwrap()
}

/// [F5-R01] [F5-R02] [F5-R05] [F5-R06] A conversa com o Eng CRM 2.44: o catálogo vai com o serviço do
/// CRM de onde cada um veio, a ligação volta e fica guardada; os contratos ativos vão com o CNPJ; os
/// dados da empresa vêm de lá e só são gravados quando mudam.
#[tokio::test]
async fn f5_o_erp_dono_conversa_com_o_crm_2_44() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let crm: Estado = Arc::default();
    let endereco = subir(crm.clone()).await;
    servico::salvar(&db, DadosConexao { endereco, chave: "chave-teste".into(), ligada: true })
        .await
        .unwrap();
    let hoje = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
    // a primeira conversa traz o serviço do CRM (carga inicial) e já manda o catálogo de volta
    let c = sincronia::conversar(&db, &[], hoje).await.unwrap();
    assert!(c.v2.crm_tem_v2);
    let pmoc_erp = Integracao::vinculo(&db, "servico", 4).await.unwrap().expect("o PMOC do CRM ficou ligado");

    // um serviço feito no ERP e um contrato ativo
    let laudo = app
        .chamar("servico_salvar", json!({ "dados": { "nome": "Laudo de caldeira", "codigo": "LAU-01", "preco_base": "1800" } }))
        .await
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let contrato = contrato_ativo(&app).await;
    let c = sincronia::conversar(&db, &[], hoje).await.unwrap();
    assert_eq!((c.v2.servicos, c.v2.contratos), (2, 1));

    // [F5-R01] o PMOC vai com o id do CRM de onde veio (o CRM não repete); o do ERP vai sem
    let cat = crm.lock().unwrap().catalogo.clone().unwrap();
    let pmoc = cat.servicos.iter().find(|s| s.id_erp == pmoc_erp).unwrap();
    assert_eq!(pmoc.id_eng, Some(4));
    let l = cat.servicos.iter().find(|s| s.id_erp == laudo).unwrap();
    assert_eq!((l.id_eng, l.codigo.as_str(), l.preco_base.to_string().as_str()), (None, "LAU-01", "1800.00"));
    // [F5-R02] a ligação que o CRM devolve fica guardada: o pedido que citar a cópia acha o serviço
    assert_eq!(Integracao::vinculo(&db, "servico", 100 + laudo).await.unwrap(), Some(laudo));

    // [F5-R05] o contrato ativo vai com o CNPJ do cliente e o valor mensal
    let ct = crm.lock().unwrap().contratos.clone().unwrap();
    let k = ct.contratos.iter().find(|k| k.id_erp == contrato).unwrap();
    assert_eq!(k.origem.cliente_cnpj.as_deref(), Some("22333444000181"));
    assert_eq!(k.valor_mensal.map(|v| v.to_string()), Some("900.00".into()));

    // [F5-R06] os dados da empresa vieram do CRM, auditados; a conversa seguinte não grava de novo
    let e = eng_erp_cadastro::empresa::ver(&db).await.unwrap();
    assert_eq!((e.razao_social.as_str(), e.cnpj.as_deref()), ("Engenharia Exemplo Ltda", Some("11222333000181")));
    assert_eq!(e.texto_rodape.as_deref(), Some("Banco Exemplo, agência 0001"));
    let gravacoes = || async {
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM auditoria WHERE entidade='empresa'")
            .fetch_one(&db)
            .await
            .unwrap()
    };
    let antes = gravacoes().await;
    assert!(antes >= 1);
    let c = sincronia::conversar(&db, &[], hoje).await.unwrap();
    assert!(!c.v2.empresa_mudou);
    assert_eq!(gravacoes().await, antes);
    assert!(crm.lock().unwrap().vezes_catalogo >= 3, "o catálogo vai a cada conversa");

    drop(app);
    comum::apagar_banco(&cfg).await;
}
