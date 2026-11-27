//! Testes da fase 8 (equipamentos em obra) com PostgreSQL de verdade (ver `comum`):
//!   [F8-R01] cadastra um equipamento da locadora, leva a uma obra, muda de obra e lê o histórico;
//!   [F8-R02] a próxima inspeção conta da liberação inicial, com a periodicidade do tipo ou a própria,
//!            e para quando o equipamento sai da obra;
//!   [F8-R09] os tipos com campos próprios e checklist modelo, o checklist do equipamento guardado
//!            como modelo do tipo, e os ajustes (o aviso de 7 dias e o relatório).
//! Toda gravação deixa a auditoria. Dados fictícios.

mod comum;

use chrono::{Days, Months};
use eng_erp_nucleo::App;
use serde_json::{json, Value};

/// Um cliente com o nome dado; devolve o id.
async fn cliente(app: &App, nome: &str) -> i64 {
    let c = app
        .chamar(
            "parceiro_salvar",
            json!({ "dados": { "nome": nome, "cliente": true } }),
        )
        .await
        .unwrap();
    c["id"].as_i64().unwrap()
}

/// Uma obra com a construtora; devolve o id.
async fn obra(app: &App, nome: &str, construtora: &str) -> i64 {
    let o = app
        .chamar("obra_salvar", json!({ "dados": { "nome": nome, "endereco": "Rua Exemplo, 100", "cidade": "Belo Horizonte",
            "uf": "mg", "construtora": construtora, "contato_nome": "Mestre de obras", "contato_telefone": "(31) 90000-0000" } }))
        .await
        .unwrap();
    o["resumo"]["id"].as_i64().unwrap()
}

/// A data de hoje mais (ou menos) dias, em texto.
fn dia(desvio: i64) -> String {
    let h = eng_sistema::db::hoje();
    let d = if desvio >= 0 {
        h.checked_add_days(Days::new(desvio as u64))
    } else {
        h.checked_sub_days(Days::new((-desvio) as u64))
    };
    d.unwrap().to_string()
}

/// O tipo que a migração traz (Elevador cremalheira).
async fn tipo_cremalheira(app: &App) -> Value {
    let tipos = app
        .chamar("equipamento_tipo_listar", json!({}))
        .await
        .unwrap();
    tipos
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["dados"]["nome"] == "Elevador cremalheira")
        .cloned()
        .expect("o tipo de partida")
}

/// [F8-R01] o equipamento da locadora, com os campos próprios do tipo; devolve o id.
async fn cadastro(app: &App, locadora: i64, tipo: &Value) -> i64 {
    let e = ok(app, "equipamento_salvar", json!({ "dados": { "parceiro_id": locadora, "tipo_id": tipo["id"],
        "identificacao": "Elevador 3", "fabricante": "Fabricante Exemplo", "modelo": "EX-1500", "numero_serie": "SN-0001",
        "capacidade": "1.500 kg", "campos": { "altura": "45", "cabine": "Dupla", "nao_existe": "x" } } })).await;
    assert!(e["resumo"]["codigo"].as_str().unwrap().starts_with("EQP-"));
    assert_eq!(
        e["dados"]["campos"],
        json!({ "altura": "45", "cabine": "Dupla" }),
        "só os campos do tipo ficam"
    );
    assert!(
        e["resumo"]["proxima"].is_null(),
        "fora de obra não há prazo"
    );
    assert_eq!(e["checklist_do_tipo"], true);
    let errado = json!({ "dados": { "parceiro_id": locadora, "tipo_id": tipo["id"], "identificacao": "Elevador 4",
        "campos": { "cabine": "Tripla" } } });
    assert!(
        recusa(app, "equipamento_salvar", errado).await,
        "a escolha fora das opções é recusada"
    );
    e["resumo"]["id"].as_i64().unwrap()
}

#[tokio::test]
async fn f8_equipamento_obra_periodicidade_e_personalizacao() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let locadora = cliente(&app, "Locadora Exemplo de Elevadores").await;
    let tipo = tipo_cremalheira(&app).await;
    assert_eq!(
        tipo["dados"]["periodicidade"],
        json!({ "numero": 1, "unidade": "meses" }),
        "o padrão é 1 mês"
    );
    assert!(
        tipo["dados"]["checklist"].as_array().unwrap().len() >= 5,
        "o tipo traz um checklist de partida"
    );

    let id = cadastro(&app, locadora, &tipo).await;

    let a = obra(
        &app,
        "Residencial Exemplo, torre A",
        "Construtora Exemplo A",
    )
    .await;
    let b = obra(&app, "Comercial Exemplo", "Construtora Exemplo B").await;
    periodicidade(&app, id, a).await;
    troca_de_obra(&app, id, a, b).await;
    saida_da_obra(&app, id, a).await;
    personalizacao(&app, id, tipo["id"].as_i64().unwrap()).await;

    // a ficha do cliente mostra os equipamentos dele
    let do_cliente = app
        .chamar("equipamento_listar", json!({ "parceiro_id": locadora }))
        .await
        .unwrap();
    assert_eq!(do_cliente.as_array().unwrap().len(), 1);

    let acoes: Vec<String> = sqlx::query_scalar(
        "SELECT acao FROM auditoria WHERE entidade='equipamento' AND entidade_id=$1 ORDER BY id",
    )
    .bind(id)
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        acoes,
        [
            "criar",
            "levar_a_obra",
            "corrigir_obra",
            "sair_da_obra",
            "levar_a_obra",
            "sair_da_obra",
            "levar_a_obra",
            "checklist"
        ]
    );
    comum::apagar_banco(&cfg).await;
}

/// Chama o comando e devolve a resposta (o teste para no erro).
async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// O comando é recusado.
async fn recusa(app: &App, cmd: &str, args: Value) -> bool {
    app.chamar(cmd, args).await.is_err()
}

/// O prazo da ficha: (a próxima inspeção, a situação).
fn prazo(e: &Value) -> (Value, Value) {
    (
        e["resumo"]["proxima"].clone(),
        e["resumo"]["situacao"].clone(),
    )
}

/// [F8-R02] a próxima inspeção conta da liberação inicial, com a periodicidade do tipo (1 mês) ou a
/// própria (7 dias); a liberação não vem antes da entrada.
async fn periodicidade(app: &App, id: i64, a: i64) {
    // liberado há 25 dias, com a periodicidade do tipo: vence em 3 a 6 dias, dentro do aviso
    let e = ok(
        app,
        "equipamento_levar",
        json!({ "id": id, "ida": { "obra_id": a, "liberacao_inicial": dia(-25) } }),
    )
    .await;
    let lib = chrono::NaiveDate::parse_from_str(&dia(-25), "%Y-%m-%d").unwrap();
    let mes = lib.checked_add_months(Months::new(1)).unwrap().to_string();
    assert_eq!(
        prazo(&e),
        (json!(mes), json!("proxima")),
        "vence dentro dos 7 dias do aviso"
    );
    assert_eq!(e["resumo"]["obra_nome"], "Residencial Exemplo, torre A");

    // a liberação muda para há 10 dias, a cada 7 dias: atrasada há 3 dias
    let estadia = e["obras"][0]["id"].as_i64().unwrap();
    let semana = json!({ "numero": 7, "unidade": "dias" });
    let e = ok(
        app,
        "equipamento_corrigir_obra",
        json!({ "estadia_id": estadia, "entrada": dia(-12),
        "liberacao_inicial": dia(-10), "periodicidade": semana }),
    )
    .await;
    assert_eq!(prazo(&e), (json!(dia(-3)), json!("atrasada")));
    let antes = json!({ "estadia_id": estadia, "entrada": dia(-9), "liberacao_inicial": dia(-10), "periodicidade": semana });
    assert!(
        recusa(app, "equipamento_corrigir_obra", antes).await,
        "a liberação não vem antes da entrada"
    );
}

/// [F8-R01] [F8-R02] a troca de obra fecha a anterior e recomeça da nova liberação (a cada 2 semanas);
/// o histórico das obras e a ficha da obra com os equipamentos de agora e os anteriores.
async fn troca_de_obra(app: &App, id: i64, a: i64, b: i64) {
    let e = ok(
        app,
        "equipamento_levar",
        json!({ "id": id, "ida": { "obra_id": b, "liberacao_inicial": dia(0),
        "periodicidade": { "numero": 2, "unidade": "semanas" } } }),
    )
    .await;
    assert_eq!(prazo(&e), (json!(dia(14)), json!("depois")));
    let obras = e["obras"].as_array().unwrap();
    assert_eq!(obras.len(), 2, "a obra atual e a anterior");
    assert_eq!(
        (obras[0]["obra_id"].as_i64(), obras[0]["saida"].is_null()),
        (Some(b), true)
    );
    assert_eq!(
        (obras[1]["obra_id"].as_i64(), obras[1]["saida"].clone()),
        (Some(a), json!(dia(0)))
    );
    let mesma = json!({ "id": id, "ida": { "obra_id": b, "liberacao_inicial": dia(0) } });
    assert!(
        recusa(app, "equipamento_levar", mesma).await,
        "levar à obra onde já está é recusado"
    );

    // B tem o equipamento agora e não se arquiva com ele; A o tem entre os anteriores
    let ficha_b = ok(app, "obra_ver", json!({ "id": b })).await;
    assert_eq!(ficha_b["equipamentos"][0]["id"].as_i64(), Some(id));
    let ficha_a = ok(app, "obra_ver", json!({ "id": a })).await;
    assert_eq!(ficha_a["equipamentos"].as_array().unwrap().len(), 0);
    assert_eq!(
        ficha_a["anteriores"][0]["equipamento_id"].as_i64(),
        Some(id)
    );
    assert!(recusa(app, "obra_arquivar", json!({ "id": b, "arquivar": true })).await);
}

/// [F8-R02] fora de obra, o prazo para; o equipamento numa obra não se arquiva; a volta à obra A é
/// a terceira passagem.
async fn saida_da_obra(app: &App, id: i64, a: i64) {
    let e = ok(
        app,
        "equipamento_retirar",
        json!({ "id": id, "saida": dia(1) }),
    )
    .await;
    assert!(e["resumo"]["proxima"].is_null() && e["resumo"]["obra_id"].is_null());
    assert!(
        recusa(
            app,
            "equipamento_retirar",
            json!({ "id": id, "saida": dia(1) })
        )
        .await
    );
    let e = ok(
        app,
        "equipamento_levar",
        json!({ "id": id, "ida": { "obra_id": a, "liberacao_inicial": dia(2) } }),
    )
    .await;
    assert!(
        recusa(
            app,
            "equipamento_arquivar",
            json!({ "id": id, "arquivar": true })
        )
        .await
    );
    assert_eq!(
        e["obras"].as_array().unwrap().len(),
        3,
        "voltou à obra A: três passagens"
    );
}

/// [F8-R09] um tipo novo com campos próprios, o checklist do equipamento como modelo do tipo, e os ajustes.
async fn personalizacao(app: &App, id: i64, tipo_id: i64) {
    let balancim = app
        .chamar("equipamento_tipo_salvar", json!({ "dados": { "nome": "Balancim", "periodicidade": { "numero": 15, "unidade": "dias" },
            "campos": [ { "id": "", "rotulo": "Comprimento da plataforma", "tipo": "numero" },
                        { "id": "", "rotulo": "Último laudo", "tipo": "data" },
                        { "id": "", "rotulo": "Acionamento", "tipo": "escolha", "opcoes": ["Manual", "Elétrico"] } ],
            "checklist": [ { "id": "", "texto": "Cabo de aço sem fios partidos" }, { "id": "", "texto": "Trava-quedas" } ] } }))
        .await
        .unwrap();
    assert_eq!(balancim["dados"]["campos"].as_array().unwrap().len(), 3);
    assert_eq!(balancim["dados"]["checklist"][1]["id"], "c2");
    let repetido = app
        .chamar(
            "equipamento_tipo_salvar",
            json!({ "dados": { "nome": "balancim", "campos": [], "checklist": [],
        "periodicidade": { "numero": 1, "unidade": "meses" } } }),
        )
        .await;
    assert!(repetido.is_err(), "o nome do tipo não se repete");
    assert!(
        app.chamar(
            "equipamento_tipo_arquivar",
            json!({ "id": tipo_id, "arquivar": true })
        )
        .await
        .is_err(),
        "tipo em uso fica"
    );

    // o checklist montado para o equipamento vira o modelo do tipo, quando o RT pede
    let itens = json!([ { "id": "c1", "texto": "Cremalheira lubrificada" }, { "id": "", "texto": "Cabo de aço da porta" } ]);
    let e = app
        .chamar(
            "equipamento_checklist_salvar",
            json!({ "id": id, "itens": itens }),
        )
        .await
        .unwrap();
    assert_eq!(
        (
            e["checklist_do_tipo"].clone(),
            e["checklist"].as_array().unwrap().len()
        ),
        (json!(false), 2)
    );
    let t = app
        .chamar("equipamento_checklist_para_tipo", json!({ "id": id }))
        .await
        .unwrap();
    assert_eq!(t["dados"]["checklist"][1]["texto"], "Cabo de aço da porta");

    // os ajustes: o aviso de 7 dias por padrão, o título e o rodapé do relatório
    let a = app
        .chamar("equipamento_ajustes_ver", json!({}))
        .await
        .unwrap();
    assert_eq!(
        (a["aviso_dias"].clone(), a["relatorio_titulo"].clone()),
        (json!(7), json!("Relatório de inspeção"))
    );
    let a = app.chamar("equipamento_ajustes_salvar", json!({ "dados": { "aviso_dias": 10, "relatorio_titulo": "Relatório de inspeção periódica",
        "relatorio_rodape": "Locadora Exemplo — RT responsável", "relatorio_logo": null } })).await.unwrap();
    assert_eq!(a["aviso_dias"], 10);
    assert!(app
        .chamar(
            "equipamento_ajustes_salvar",
            json!({ "dados": { "aviso_dias": 100, "relatorio_titulo": "x" } })
        )
        .await
        .is_err());
}

/// [F8-R14] os arquivos do equipamento: a ART de instalação, o livro e o manual nos documentos do ERP, com o
/// equipamento como dono; aparecem também nos documentos do cliente (a locadora).
#[tokio::test]
async fn f8_r14_arquivos_do_equipamento() {
    let Some((app, _db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let locadora = cliente(&app, "Locadora Exemplo de Elevadores").await;
    let tipo = tipo_cremalheira(&app).await;
    let id = cadastro(&app, locadora, &tipo).await;
    for (tipo, titulo) in [("manual", "Manual do fabricante"), ("Livro do equipamento", "Livro do Elevador 3"), ("ART", "ART de instalação")] {
        let d = ok(&app, "documento_salvar", json!({ "dados": { "tipo": tipo, "titulo": titulo, "alvo": "equipamento", "alvo_id": id } })).await;
        assert!(d["resumo"]["alvo_nome"].as_str().unwrap().ends_with("Elevador 3"), "{d}");
    }
    let do_equipamento = ok(&app, "documento_listar", json!({ "alvo": "equipamento", "alvo_id": id })).await;
    let mut tipos: Vec<&str> = do_equipamento.as_array().unwrap().iter().map(|d| d["dados"]["tipo"].as_str().unwrap()).collect();
    tipos.sort();
    assert_eq!(tipos, ["art", "livro", "manual"], "os tipos do ERP pelo código");
    let do_cliente = ok(&app, "documento_listar", json!({ "parceiro_id": locadora })).await;
    assert_eq!(do_cliente.as_array().unwrap().len(), 3, "os arquivos do equipamento aparecem no cliente");
    let sem_dono = json!({ "dados": { "tipo": "manual", "titulo": "x", "alvo": "equipamento", "alvo_id": 999_999 } });
    assert!(recusa(&app, "documento_salvar", sem_dono).await, "equipamento que não existe");
    comum::apagar_banco(&cfg).await;
}
