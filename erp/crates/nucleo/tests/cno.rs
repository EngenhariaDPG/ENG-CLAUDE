//! Teste do Cadastro Nacional de Obras no ERP (fase 9) com PostgreSQL de verdade (ver `comum`) e um servidor
//! falso no lugar da Receita, que manda o `cno.zip` de exemplo (`eng_cno::exemplo`):
//!   [F9-R01] o número do CNO na obra: 12 algarismos, com ou sem a máscara; o mesmo número em duas obras é recusado.
//!   [F9-R02] a conferência: a situação, a data, o início e o responsável na obra; o número que não está no CNO;
//!            o Hoje avisa só das obras com equipamento que pararam; a auditoria só do que mudou; a cópia do
//!            arquivo reaproveitada; a Receita fora do ar deixa o erro e a última conferência boa.
//! Dados fictícios.

mod comum;

use eng_erp_equipamentos::cno;
use eng_erp_nucleo::App;
use eng_plataforma::tarefa::Trabalho;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn ok(app: &App, cmd: &str, args: Value) -> Value {
    app.chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// A "Receita": `HEAD` com a versão e `GET` com o zip; conta os `GET`.
async fn receita(corpo: Arc<Vec<u8>>, gets: Arc<AtomicUsize>) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/cno.zip", l.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            let (corpo, gets) = (corpo.clone(), gets.clone());
            tokio::spawn(async move {
                let mut b = vec![0u8; 4096];
                let n = s.read(&mut b).await.unwrap_or(0);
                let head = b[..n].starts_with(b"HEAD");
                let cab = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nLast-Modified: Fri, 27 Nov 2026 06:00:00 GMT\r\nConnection: close\r\n\r\n",
                    corpo.len()
                );
                let _ = s.write_all(cab.as_bytes()).await;
                if !head {
                    gets.fetch_add(1, Ordering::SeqCst);
                    let _ = s.write_all(&corpo).await;
                }
            });
        }
    });
    url
}

/// Uma obra com o número do CNO e um equipamento dentro (ou não); devolve o id da obra.
async fn obra(app: &App, nome: &str, numero: &str, equipamento: Option<(i64, &Value)>) -> i64 {
    let o = ok(
        app,
        "obra_salvar",
        json!({ "dados": { "nome": nome, "cno": numero } }),
    )
    .await;
    let id = o["resumo"]["id"].as_i64().unwrap();
    if let Some((locadora, tipo)) = equipamento {
        let e = ok(
            app,
            "equipamento_salvar",
            json!({ "dados": { "parceiro_id": locadora, "tipo_id": tipo["id"],
            "identificacao": format!("Elevador de {nome}"), "campos": {} } }),
        )
        .await;
        let hoje = eng_sistema::db::hoje().to_string();
        ok(
            app,
            "equipamento_levar",
            json!({ "id": e["resumo"]["id"], "ida": { "obra_id": id, "liberacao_inicial": hoje } }),
        )
        .await;
    }
    id
}

/// [F9-R01] o número: a máscara, os 12 algarismos e o repetido.
async fn numero_na_obra(app: &App) {
    let o = ok(
        app,
        "obra_salvar",
        json!({ "dados": { "nome": "Obra sem número" } }),
    )
    .await;
    assert!(o["resumo"]["dados"]["cno"].is_null());
    let curto = app
        .chamar(
            "obra_salvar",
            json!({ "dados": { "nome": "Obra X", "cno": "90.000.0000/01" } }),
        )
        .await;
    assert!(format!("{curto:?}").contains("12 algarismos"), "{curto:?}");
    let repetido = app
        .chamar(
            "obra_salvar",
            json!({ "dados": { "nome": "Obra Y", "cno": "900000000001" } }),
        )
        .await;
    assert!(
        format!("{repetido:?}").contains("já está na obra"),
        "{repetido:?}"
    );
}

/// A "Receita" de teste no ar (as variáveis do `eng-cno` apontam para ela); devolve o contador de `GET`.
async fn ligar_receita() -> Arc<AtomicUsize> {
    let pasta = std::env::temp_dir().join(format!("eng-erp-cno-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    let zip = pasta.join("receita.zip");
    eng_cno::exemplo::gravar(&zip, &eng_cno::exemplo::obras_padrao()).unwrap();
    let gets = Arc::new(AtomicUsize::new(0));
    let url = receita(Arc::new(std::fs::read(&zip).unwrap()), gets.clone()).await;
    std::env::set_var("ENG_CNO_URL", url);
    std::env::set_var("ENG_CNO_DIR", pasta.join("copia"));
    std::env::set_var("ENG_CNO_ESPERA_MS", "5");
    gets
}

/// As quatro obras do teste: a ativa, a paralisada e a inventada com equipamento; a encerrada sem.
async fn quatro_obras(app: &App) -> [i64; 4] {
    let l = ok(
        app,
        "parceiro_salvar",
        json!({ "dados": { "nome": "Locadora Exemplo", "cliente": true } }),
    )
    .await;
    let locadora = l["id"].as_i64().unwrap();
    let tipo = ok(app, "equipamento_tipo_listar", json!({})).await[0].clone();
    let com = Some((locadora, &tipo));
    [
        obra(app, "Residencial Exemplo", "90.000.00000/01", com).await,
        obra(app, "Edifício Exemplo", "900000000002", com).await,
        obra(app, "Obra Inventada", "999999999999", com).await,
        obra(app, "Predio Antigo", "900000000005", None).await,
    ]
}

/// O que a conferência achou na obra.
async fn no_cno(app: &App, id: i64) -> Value {
    ok(app, "obra_ver", json!({ "id": id })).await["resumo"]["no_cno"].clone()
}

/// [F9-R02] a situação de cada obra e o aviso do Hoje.
async fn situacoes(app: &App, [ativa, parada, sumida, sem_equipamento]: [i64; 4]) {
    let a = no_cno(app, ativa).await;
    assert_eq!(
        (a["achado"].as_bool(), a["situacao"].as_str()),
        (Some(true), Some("ativa"))
    );
    assert_eq!(a["responsavel"], "CONSTRUTORA EXEMPLO LTDA");
    assert_eq!(a["responsavel_cnpj"], "11222333000181");
    let p = no_cno(app, parada).await;
    assert_eq!(
        (p["situacao"].as_str(), p["situacao_data"].as_str()),
        (Some("paralisada"), Some("2026-11-20"))
    );
    assert_eq!(no_cno(app, sumida).await["achado"], false);
    assert_eq!(no_cno(app, sem_equipamento).await["situacao"], "encerrada");
    let painel = ok(app, "inspecao_painel", json!({})).await;
    let avisos: Vec<String> = painel["obras_no_cno"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            format!(
                "{}: {}",
                a["nome"].as_str().unwrap(),
                a["situacao"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(
        avisos,
        [
            "Edifício Exemplo: Paralisada",
            "Obra Inventada: Não encontrado no CNO"
        ],
        "só as com equipamento; a encerrada sem equipamento fica de fora"
    );
}

#[tokio::test]
async fn f9_r02_conferencia_no_cno() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let gets = ligar_receita().await;
    let obras = quatro_obras(&app).await;
    numero_na_obra(&app).await;
    let r = cno::conferir(&db, "x", &Trabalho::default()).await.unwrap();
    assert_eq!((r.obras, r.nao_encontradas, r.mudaram), (4, 1, 4));
    situacoes(&app, obras).await;

    let de_novo = cno::conferir(&db, "x", &Trabalho::default()).await.unwrap();
    assert_eq!(de_novo.mudaram, 0, "nada mudou: nada a auditar");
    assert_eq!(
        gets.load(Ordering::SeqCst),
        1,
        "a mesma versão: a cópia do computador serve"
    );
    let sql = "SELECT count(*) FROM plataforma.auditoria WHERE acao = 'conferir_cno'";
    let auditoria: i64 = sqlx::query_scalar(sql).fetch_one(&db).await.unwrap();
    assert_eq!(auditoria, 4);

    // a Receita fora do ar: o erro fica anotado e a última conferência boa continua
    std::env::set_var("ENG_CNO_URL", "http://127.0.0.1:9/cno.zip");
    assert!(cno::conferir(&db, "x", &Trabalho::default()).await.is_err());
    let e = ok(&app, "obra_cno_estado", json!({})).await;
    assert!(e["erro"].as_str().unwrap().contains("Receita"), "{e}");
    assert!(e["conferido_em"].is_string());
    assert_eq!(e["obras_com_numero"], 4);
    assert_eq!(
        no_cno(&app, obras[1]).await["situacao"],
        "paralisada",
        "o erro não apaga o que já se sabia"
    );
    comum::apagar_banco(&cfg).await;
}
