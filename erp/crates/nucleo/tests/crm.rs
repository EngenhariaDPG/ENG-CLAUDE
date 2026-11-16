//! A conversa com o Eng CRM (ERP 0.7) com PostgreSQL (`ENG_TEST_PG`) e um Eng CRM simulado de
//! verdade pela rede (HTTP, a chave, os tipos do contrato v1): a carga inicial traz o cliente (o
//! contato de prospecção não) e o serviço; a venda e o "Orçar no ERP" chegam à caixa de entrada; a
//! venda vira contrato rascunho e, ativo, volta como aviso; o pedido vira orçamento e, enviado,
//! volta como proposta; a venda de uma oportunidade orçada aqui se resolve sozinha; conversar de
//! novo não duplica; o Gestão antigo vira contrato rascunho e conta em aberto. Dados fictícios.

mod comum;

use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::NaiveDate;
use eng_erp_integracao::modelo::DadosConexao;
use eng_erp_integracao::repositorio::Integracao;
use eng_erp_integracao::{acoes, legado, servico, sincronia};
use eng_protocolo::integracao_v1::*;
use rust_decimal::Decimal;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// O Eng CRM simulado: avisos por `seq` e os avisos recebidos do ERP.
#[derive(Default)]
struct Crm {
    eventos: Vec<EventoV1>,
    recebidos: Vec<AvisoErpV1>,
}
type Estado = Arc<Mutex<Crm>>;

fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, dia).unwrap()
}

fn dec(s: &str) -> Decimal {
    s.parse().unwrap()
}

fn cliente(id: i64, nome: &str, eh_cliente: bool) -> ClienteV1 {
    ClienteV1 {
        id_eng: id,
        codigo: format!("EMP-{id:04}"),
        cnpj: (id == 12).then(|| "98765432000198".into()),
        razao_social: nome.into(),
        nome_fantasia: None,
        endereco: None,
        bairro: None,
        cidade: Some("Juiz de Fora".into()),
        uf: Some("MG".into()),
        cep: None,
        municipio_ibge: None,
        telefone: None,
        email: None,
        cliente: eh_cliente,
        fornecedor: false,
        arquivado: false,
        contatos: vec![],
    }
}

fn servico_pmoc() -> ServicoV1 {
    ServicoV1 {
        id_eng: 4,
        nome: "PMOC mensal".into(),
        unidade: "mes".into(),
        preco_base: dec("900"),
        exige_art: true,
        recorrente: true,
        validade_meses: Some(12),
        descricao: Some("Plano de manutenção, operação e controle".into()),
        checklist: json!(["Limpar filtros", "Medir temperatura"]),
        documentos: json!([]),
        arquivado: false,
    }
}

fn evento(seq: i64, tipo: &str, id: i64, dados: Value) -> EventoV1 {
    EventoV1 {
        seq,
        tipo: tipo.into(),
        ocorrido_em: d(2026, 11, 13).and_hms_opt(10, 0, 0).unwrap(),
        id_eng: id,
        dados: Some(dados),
    }
}

fn venda(op: i64) -> VendaV1 {
    let item = |desc: &str, v: &str, rec: bool| ItemVendaV1 {
        servico_id_eng: rec.then_some(4),
        servico_nome: None,
        descricao: desc.into(),
        quantidade: dec("1"),
        valor_unitario: dec(v),
        subtotal: dec(v),
        recorrente: rec,
        validade_meses: None,
    };
    VendaV1 {
        oportunidade_id_eng: op,
        oportunidade_codigo: format!("OP-2026-{op:04}"),
        titulo: "PMOC do bloco B".into(),
        cliente: cliente(12, "Condomínio Exemplo", true),
        valor: dec("1400"),
        fechada_em: Some(d(2026, 11, 13).and_hms_opt(10, 0, 0).unwrap()),
        proposta_codigo: Some("PR-2026-0031".into()),
        proposta_revisao: Some(1),
        condicoes_pagamento: Some("30 dias".into()),
        prazo_execucao: None,
        observacoes: None,
        itens: vec![
            item("PMOC mensal", "900", true),
            item("Implantação", "500", false),
        ],
        aceite: None,
    }
}

fn autorizado(cab: &HeaderMap) -> bool {
    cab.get("authorization").and_then(|v| v.to_str().ok()) == Some("Bearer chave-teste")
}

/// `GET /info`: quem é o Eng CRM (só com a chave certa).
async fn info(cab: HeaderMap) -> Result<Json<InfoV1>, StatusCode> {
    if !autorizado(&cab) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(Json(InfoV1 {
        produto: "Eng CRM".into(),
        versao: "2.38.0".into(),
        contrato: "1".into(),
        escritorio: "Engenharia Exemplo".into(),
        cnpj: None,
        ultimo_seq: 10,
    }))
}

/// `GET /clientes`: um cliente e um contato de prospecção, numa página só.
async fn clientes(Query(q): Query<HashMap<String, i64>>) -> Json<Vec<ClienteV1>> {
    Json(if q.get("depois_id").copied().unwrap_or(0) == 0 {
        vec![
            cliente(12, "Condomínio Exemplo", true),
            cliente(13, "Prospecção Exemplo", false),
        ]
    } else {
        vec![]
    })
}

/// `GET /eventos`: os avisos depois de `depois`.
async fn eventos(
    State(e): State<Estado>,
    Query(q): Query<HashMap<String, i64>>,
) -> Json<EventosV1> {
    let depois = q.get("depois").copied().unwrap_or(0);
    let c = e.lock().unwrap();
    let eventos: Vec<EventoV1> = c
        .eventos
        .iter()
        .filter(|x| x.seq > depois)
        .cloned()
        .collect();
    let ate_seq = c
        .eventos
        .iter()
        .map(|x| x.seq)
        .max()
        .unwrap_or(depois)
        .max(depois);
    Json(EventosV1 {
        eventos,
        ate_seq,
        mais: false,
    })
}

/// `GET /legado`: um contrato ativo e uma conta em aberto do Gestão antigo.
async fn legado_do_gestao() -> Json<LegadoV1> {
    Json(LegadoV1 {
        contratos: vec![ContratoLegadoV1 {
            id_eng: 1,
            codigo: "CT-0001".into(),
            cliente_id_eng: 12,
            servico_nome: Some("PMOC".into()),
            objeto: "Manutenção do bloco A".into(),
            valor_mensal: dec("700"),
            dia_vencimento: 5,
            inicio: d(2025, 3, 1),
            fim: d(2027, 2, 28),
            status: "ativo".into(),
            reajuste_indice: "ipca".into(),
            observacoes: None,
        }],
        titulos: vec![TituloLegadoV1 {
            id_eng: 9,
            codigo: "TIT-0009".into(),
            tipo: "receber".into(),
            descricao: "PMOC out/2026".into(),
            contraparte: None,
            cliente_id_eng: Some(12),
            competencia: Some("2026-10".into()),
            valor: dec("700"),
            vencimento: d(2026, 11, 5),
            pago_em: None,
            valor_pago: None,
            status: "aberto".into(),
            nota_numero: None,
        }],
        clientes: vec![cliente(12, "Condomínio Exemplo", true)],
    })
}

/// `POST /avisos`: guarda o que o ERP mandou; o repetido volta como "repetido".
async fn avisos(
    State(e): State<Estado>,
    Json(l): Json<Vec<AvisoErpV1>>,
) -> Json<Vec<RecebimentoV1>> {
    let mut c = e.lock().unwrap();
    let r = l
        .iter()
        .map(|a| RecebimentoV1 {
            id: a.id.clone(),
            situacao: if c.recebidos.iter().any(|x| x.id == a.id) {
                "repetido"
            } else {
                "recebido"
            }
            .into(),
            texto: String::new(),
        })
        .collect();
    c.recebidos.extend(l);
    Json(r)
}

/// Sobe o Eng CRM simulado numa porta livre; devolve o endereço.
async fn subir(estado: Estado) -> String {
    let rotas = Router::new()
        .route("/integracao/v1/info", get(info))
        .route("/integracao/v1/clientes", get(clientes))
        .route(
            "/integracao/v1/servicos",
            get(|| async { Json(vec![servico_pmoc()]) }),
        )
        .route("/integracao/v1/eventos", get(eventos))
        .route(
            "/integracao/v1/confirmar",
            post(|| async { Json(json!({})) }),
        )
        .route("/integracao/v1/legado", get(legado_do_gestao))
        .route("/integracao/v1/avisos", post(avisos))
        .with_state(estado);
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(ouvinte, rotas).await.ok() });
    format!("http://127.0.0.1:{porta}")
}

/// Liga, faz a carga e lê a venda e o pedido de orçamento.
async fn ligar_e_carregar(db: &eng_sistema::db::Db, crm: &Estado, endereco: &str) {
    crm.lock().unwrap().eventos = vec![
        evento(15, "venda", 57, serde_json::to_value(venda(57)).unwrap()),
        evento(
            16,
            "orcar",
            58,
            serde_json::to_value(OportunidadeV1 {
                oportunidade_id_eng: 58,
                oportunidade_codigo: "OP-2026-0058".into(),
                titulo: "Laudo NR-13 da caldeira".into(),
                cliente: cliente(12, "Condomínio Exemplo", true),
                servico_id_eng: Some(4),
                servico_nome: Some("PMOC mensal".into()),
                valor_estimado: Some(dec("1800")),
                pedido: Some("Caldeira de 2 t/h".into()),
                pedido_em: None,
            })
            .unwrap(),
        ),
    ];
    let errada = DadosConexao {
        endereco: endereco.into(),
        chave: "outra".into(),
        ligada: true,
    };
    assert!(
        servico::salvar(db, errada).await.is_err(),
        "chave errada não liga"
    );
    let t = servico::salvar(
        db,
        DadosConexao {
            endereco: endereco.into(),
            chave: "chave-teste".into(),
            ligada: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(t.conexao.escritorio.as_deref(), Some("Engenharia Exemplo"));
    let c = sincronia::conversar(db, &[], d(2026, 11, 15))
        .await
        .unwrap();
    assert_eq!(
        (c.carga, c.lidos, c.erros.len()),
        (2, 2, 0),
        "1 cliente (o de prospecção não) + 1 serviço; 2 avisos"
    );
    let t = servico::tela(db).await.unwrap();
    assert_eq!(t.pendentes, 2);
    let auditados: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM auditoria WHERE entidade IN ('entrada_integracao', 'vinculo_integracao')",
    )
    .fetch_one(db)
    .await
    .unwrap();
    assert!(
        auditados >= 4,
        "2 pedidos + cliente e serviço ligados, auditados"
    );
}

/// A venda vira contrato e o pedido vira orçamento; os dois voltam como aviso ao Eng CRM.
async fn contrato_e_proposta_voltam(db: &eng_sistema::db::Db, crm: &Estado) {
    let t = servico::tela(db).await.unwrap();
    let id_de = |tipo: &str| t.entradas.iter().find(|e| e.tipo == tipo).unwrap().id;

    // a venda vira contrato rascunho; ativo, volta como aviso com o cliente e a oportunidade
    let contrato = acoes::criar_contrato(db, id_de("venda"), d(2026, 11, 15))
        .await
        .unwrap();
    let c = eng_erp_contrato::servico::ver(db, contrato).await.unwrap();
    assert_eq!(
        (c.dados.valor_periodo, c.dados.parcelas_avulsas.len()),
        (Some(dec("900")), 1)
    );
    assert!(
        c.dados.itens[0].servico_id.is_some(),
        "o serviço do catálogo veio do Eng CRM"
    );
    eng_erp_contrato::servico::ativar(db, contrato)
        .await
        .unwrap();

    // o pedido vira orçamento com o serviço do catálogo; enviado, volta como proposta
    let orc = acoes::criar_orcamento(db, id_de("orcar")).await.unwrap();
    eng_erp_orcamento::servico::enviar(db, orc).await.unwrap();
    let c = sincronia::conversar(db, &[], d(2026, 11, 15))
        .await
        .unwrap();
    assert_eq!((c.avisos_novos, c.enviados), (2, 2));
    let recebidos = crm.lock().unwrap().recebidos.clone();
    let contrato_aviso = recebidos.iter().find(|a| a.tipo == "contrato").unwrap();
    assert_eq!(
        (
            contrato_aviso.dados["cliente_id_eng"].as_i64(),
            contrato_aviso.dados["oportunidade_id_eng"].as_i64()
        ),
        (Some(12), Some(57))
    );
    let proposta = recebidos.iter().find(|a| a.tipo == "proposta").unwrap();
    assert_eq!(
        (
            proposta.dados["status"].as_str(),
            proposta.dados["oportunidade_id_eng"].as_i64()
        ),
        (Some("enviada"), Some(58))
    );
    assert!(proposta.dados["valor"].as_str().is_some(), "{proposta:?}");
}

/// A venda de uma oportunidade orçada no ERP se resolve sozinha; conversar de novo não duplica.
async fn venda_orcada_se_resolve(db: &eng_sistema::db::Db, crm: &Estado) {
    // a venda da oportunidade orçada aqui chega e se resolve sozinha; de novo, nada duplica
    crm.lock().unwrap().eventos.push(evento(
        21,
        "venda",
        58,
        serde_json::to_value(VendaV1 {
            oportunidade_id_eng: 58,
            ..venda(58)
        })
        .unwrap(),
    ));
    let c = sincronia::conversar(db, &[], d(2026, 11, 15))
        .await
        .unwrap();
    assert_eq!((c.lidos, c.avisos_novos), (1, 0));
    let t = servico::tela(db).await.unwrap();
    let v58 = t
        .entradas
        .iter()
        .find(|e| e.tipo == "venda" && e.oportunidade_id_eng == 58)
        .unwrap();
    assert_eq!(v58.resolucao.as_deref(), Some("ja_orcado"));
    assert_eq!(t.pendentes, 0);
    assert!(
        acoes::descartar(db, v58.id, "x").await.is_err(),
        "resolvido não se resolve de novo"
    );
}

/// O Gestão antigo: contrato ativo vira rascunho; importar de novo não repete.
async fn gestao_antigo(db: &eng_sistema::db::Db) {
    // o Gestão antigo: o contrato ativo vira rascunho a partir do mês que vem; a conta em aberto fica pronta
    let l = sincronia::ler_legado(db).await.unwrap();
    let mut r = legado::importar_contratos(db, &l, d(2026, 11, 15))
        .await
        .unwrap();
    assert_eq!(r.contratos, 1);
    let titulos = legado::titulos_a_importar(db, &l, &mut r).await.unwrap();
    assert_eq!(titulos.len(), 1);
    let de_novo = legado::importar_contratos(db, &l, d(2026, 11, 15))
        .await
        .unwrap();
    assert_eq!((de_novo.contratos, de_novo.repetidos), (0, 1));
    assert!(Integracao::vinculo(db, "legado_contrato", 1)
        .await
        .unwrap()
        .is_some());
}

/// "Trazer do Eng CRM" (1.2.1): este CRM de teste é como o 2.39 (sem a rota `/escritorio`), então
/// vem só o nome e o CNPJ do `info`, marcado como incompleto.
async fn empresa_do_crm(db: &eng_sistema::db::Db) {
    let (e, completo) = sincronia::ler_escritorio(db).await.unwrap();
    assert!(!completo);
    assert!(!e.razao_social.is_empty());
    assert_eq!(e.telefone, None);
}

#[tokio::test]
async fn conversa_com_o_eng_crm() {
    let Some((_app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let crm: Estado = Arc::default();
    let endereco = subir(crm.clone()).await;
    ligar_e_carregar(&db, &crm, &endereco).await;
    contrato_e_proposta_voltam(&db, &crm).await;
    venda_orcada_se_resolve(&db, &crm).await;
    gestao_antigo(&db).await;
    empresa_do_crm(&db).await;
    comum::apagar_banco(&cfg).await;
}
