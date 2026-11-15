//! O programa do complemento de verdade: abre o `eng-erp-financeiro`, manda o `iniciar` e alguns
//! comandos pela entrada padrão e lê as respostas na saída, como o ERP faz (ADR 0041). Usa o
//! PostgreSQL de `ENG_TEST_PG` (sem a variável, pula) num banco novo, apagado no fim.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

/// Manda um pedido e lê a resposta.
fn pedir(
    entrada: &mut impl Write,
    saida: &mut impl BufRead,
    id: u64,
    cmd: &str,
    args: Value,
) -> Value {
    writeln!(entrada, "{}", json!({ "id": id, "cmd": cmd, "args": args })).unwrap();
    entrada.flush().unwrap();
    let mut linha = String::new();
    saida.read_line(&mut linha).unwrap();
    let r: Value = serde_json::from_str(&linha).unwrap();
    assert_eq!(r["id"], id);
    r
}

/// A conexão de `ENG_TEST_PG` (usuário, senha, host, porta).
fn conexao_de_teste() -> Option<(String, String, String, String)> {
    let url = std::env::var("ENG_TEST_PG").ok()?;
    let (cred, host) = url.split_once('@')?;
    let (usuario, senha) = cred.split_once(':').unwrap_or((cred, ""));
    let (host, porta) = host.split_once(':').unwrap_or((host, "5432"));
    Some((usuario.into(), senha.into(), host.into(), porta.into()))
}

/// Roda um comando no banco `db` pelo `psql`.
fn psql(c: &(String, String, String, String), sql: &str, db: &str) {
    let ok = Command::new("psql")
        .args(["-h", &c.2, "-p", &c.3, "-U", &c.0, "-d", db, "-qc", sql])
        .env("PGPASSWORD", &c.1)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    assert!(ok, "psql: {sql}");
}

#[test]
fn conversa_pela_entrada_e_saida() {
    let Some(c) = conexao_de_teste() else {
        eprintln!("ENG_TEST_PG não definido; teste pulado");
        return;
    };
    let (usuario, senha, host, porta) = c.clone();
    let banco = format!("eng_fin_teste_{}", std::process::id());
    psql(&c, &format!("CREATE DATABASE {banco}"), "postgres");
    psql(&c, "CREATE SCHEMA financeiro", &banco);

    let mut filho = Command::new(env!("CARGO_BIN_EXE_eng-erp-financeiro"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut entrada = filho.stdin.take().unwrap();
    let mut saida = BufReader::new(filho.stdout.take().unwrap());
    // antes do iniciar não atende
    assert_eq!(
        pedir(&mut entrada, &mut saida, 1, "fin_painel", json!({}))["erro"]["tipo"],
        "sem_conexao"
    );
    let conexao = json!({ "host": host, "porta": porta.parse::<u16>().unwrap(), "usuario": usuario, "senha": senha, "banco": banco });
    let r = pedir(
        &mut entrada,
        &mut saida,
        2,
        "iniciar",
        json!({ "conexao": conexao, "versao_erp": "0.6.0", "contrato": 1 }),
    );
    assert_eq!(r["ok"]["versao"], env!("CARGO_PKG_VERSION"), "{r}");
    let r = pedir(&mut entrada, &mut saida, 3, "fin_categorias", json!({}));
    assert!(
        r["ok"].as_array().unwrap().len() >= 10,
        "o plano de partida"
    );
    let r = pedir(
        &mut entrada,
        &mut saida,
        4,
        "fin_titulo_salvar",
        json!({ "dados": { "tipo": "pagar", "pessoa": "Contador Exemplo", "descricao": "Honorários", "vencimento": "2026-11-20", "valor": "450" } }),
    );
    assert!(
        r["ok"]["titulo"]["codigo"]
            .as_str()
            .unwrap()
            .starts_with("PAG-"),
        "{r}"
    );
    let r = pedir(
        &mut entrada,
        &mut saida,
        5,
        "fin_titulo_salvar",
        json!({ "dados": { "tipo": "pagar", "pessoa": "", "descricao": "x" } }),
    );
    assert_eq!(
        (r["erro"]["tipo"].as_str(), r["erro"]["campo"].as_str()),
        (Some("validacao"), Some("pessoa"))
    );
    assert_eq!(
        pedir(&mut entrada, &mut saida, 6, "fin_nada", json!({}))["erro"]["tipo"],
        "comando_desconhecido"
    );
    despesa_no_projeto(&mut entrada, &mut saida);
    // fechar a entrada encerra o complemento
    drop(entrada);
    assert!(filho.wait().unwrap().success());
    psql(
        &c,
        &format!("DROP DATABASE {banco} WITH (FORCE)"),
        "postgres",
    );
}

/// 1.3: a despesa lançada no projeto aparece no financeiro do projeto (a de fora, não).
fn despesa_no_projeto(entrada: &mut impl Write, saida: &mut impl BufRead) {
    let r = pedir(
        entrada,
        saida,
        7,
        "fin_titulo_salvar",
        json!({ "dados": { "tipo": "pagar", "pessoa": "Laboratório Exemplo", "descricao": "Ensaio",
            "vencimento": "2026-11-25", "valor": "350", "projeto_id": 7, "projeto": "PRJ-2026-0007 · Caldeira" } }),
    );
    assert_eq!(
        r["ok"]["titulo"]["projeto"], "PRJ-2026-0007 · Caldeira",
        "{r}"
    );
    let r = pedir(entrada, saida, 8, "fin_projeto", json!({ "projeto_id": 7 }));
    assert_eq!(
        (
            r["ok"]["titulos"].as_array().map(Vec::len),
            r["ok"]["pagar"].as_str()
        ),
        (Some(1), Some("350.00")),
        "{r}"
    );
}
