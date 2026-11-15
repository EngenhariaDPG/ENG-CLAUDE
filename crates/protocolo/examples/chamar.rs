//! Diagnóstico: chama um comando no Eng Servidor como os programas fazem (ligando o
//! servidor se ele estiver desligado). Uso: `chamar <comando> [json]`.

#[tokio::main]
async fn main() {
    let mut a = std::env::args().skip(1);
    let cmd = a.next().unwrap_or_else(|| "sistema_status".into());
    let args: serde_json::Value = a
        .next()
        .map(|j| serde_json::from_str(&j).expect("JSON dos argumentos"))
        .unwrap_or(serde_json::Value::Null);
    match eng_protocolo::Cliente::new().chamar(&cmd, &args).await {
        Ok(v) => println!("{v}"),
        Err(e) => {
            eprintln!("{} ({})", e.mensagem, e.tipo);
            std::process::exit(1);
        }
    }
}
