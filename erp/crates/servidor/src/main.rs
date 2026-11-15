//! `eng-erp` — o Eng ERP pela linha de comando (vai em `cli\eng-erp.exe`, ao lado do programa).
//!
//! - `eng-erp serve [--porta 8798]`: o ERP no navegador (telas e API local), para desenvolver e testar.
//! - `eng-erp componentes instalar`: baixa o PostgreSQL mais novo para a pasta do programa (o
//!   instalador chama; o programa também baixa sozinho se faltar).
//! - `eng-erp db parar`: desliga o PostgreSQL embutido do ERP (o instalador chama antes de trocar
//!   os arquivos).
//! - `eng-erp --version`: a versão.
//!
//! Usa a identidade do ERP (pastas, banco e portas próprios); `ENG_CONFIG` e `ENG_DADOS_DIR` mudam
//! as pastas, como no Comercial.

use eng_sistema::servidor_postgres as servidor_pg;

const USO: &str = "uso: eng-erp serve [--porta 8798] | componentes instalar | db parar | --version";

fn main() -> anyhow::Result<()> {
    eng_erp_nucleo::usar_identidade_do_erp();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("eng-erp {}", eng_erp_nucleo::VERSAO);
        return Ok(());
    }
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("ENG_LOG")
                .unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .try_init();
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(8 * 1024 * 1024)
        .build()?;
    let palavras: Vec<&str> = args.iter().map(String::as_str).collect();
    match palavras.as_slice() {
        ["serve", ..] => {
            let porta = args
                .windows(2)
                .find(|w| w[0] == "--porta")
                .and_then(|w| w[1].parse().ok())
                .unwrap_or(8798);
            rt.block_on(eng_erp_servidor::servir(porta))
        }
        ["componentes", "instalar"] => {
            let t = eng_plataforma::tarefa::Trabalho::default();
            let versao = rt.block_on(eng_sistema::componentes::instalar_postgres(&t))?;
            println!("PostgreSQL {versao} pronto");
            Ok(())
        }
        ["db", "parar"] => {
            let parou = rt.block_on(servidor_pg::desligar_na_porta(servidor_pg::porta_padrao()));
            println!(
                "{}",
                if parou {
                    "banco desligado"
                } else {
                    "o banco não estava ligado"
                }
            );
            Ok(())
        }
        _ => {
            eprintln!("{USO}");
            std::process::exit(2);
        }
    }
}
