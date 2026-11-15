//! A ferramenta de quem publica o complemento (ADR 0041):
//!
//! - `eng-erp-assinar gerar-chave <arquivo-da-chave-privada>`: cria o par de chaves, grava a privada
//!   (hexadecimal) no arquivo e mostra a pública para pôr em `CHAVE_PUBLICA`;
//! - `eng-erp-assinar assinar <pasta> <arquivo-da-chave-privada> <nome> <versão> <executável> [telas.js [telas.css]]`:
//!   escreve o `manifesto.json` e o `manifesto.sig` da pasta;
//! - `eng-erp-assinar conferir <pasta>`: confere a pasta com a chave pública do ERP, como o ERP faz antes de ligar.
//!
//! A chave privada nunca entra no repositório nem no instalador.

use eng_erp_complemento::manifesto::{assinar, de_hex, gerar_chave, hex, Manifesto, Telas};
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = match args.first().map(String::as_str) {
        Some("gerar-chave") if args.len() == 2 => gerar(&args[1]),
        Some("assinar") if args.len() >= 6 => assinar_pasta(&args[1..]),
        Some("conferir") if args.len() == 2 => conferir_pasta(&args[1]),
        _ => Err("uso: eng-erp-assinar gerar-chave <arquivo> | assinar <pasta> <chave> <nome> <versão> <executável> [js [css]] | conferir <pasta>".into()),
    };
    if let Err(e) = r {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn gerar(arquivo: &str) -> Result<(), String> {
    if Path::new(arquivo).exists() {
        return Err(format!("{arquivo} já existe: não sobrescrevo uma chave"));
    }
    let (privada, publica) = gerar_chave().map_err(|e| e.to_string())?;
    std::fs::write(arquivo, hex(&privada)).map_err(|e| e.to_string())?;
    let bytes: Vec<String> = publica.iter().map(|b| b.to_string()).collect();
    println!(
        "chave pública (hex): {}\nCHAVE_PUBLICA = [{}]",
        hex(&publica),
        bytes.join(", ")
    );
    Ok(())
}

fn assinar_pasta(a: &[String]) -> Result<(), String> {
    let txt = std::fs::read_to_string(&a[1]).map_err(|e| format!("chave: {e}"))?;
    let chave: [u8; 32] = de_hex(&txt)
        .and_then(|b| b.try_into().ok())
        .ok_or("chave privada inválida")?;
    let modelo = Manifesto {
        nome: a[2].clone(),
        versao: a[3].clone(),
        contrato: eng_erp_complemento::CONTRATO,
        executavel: a[4].clone(),
        telas: a.get(5).map(|js| Telas {
            js: js.clone(),
            css: a.get(6).cloned(),
        }),
        arquivos: Default::default(),
    };
    let m = assinar(Path::new(&a[0]), &chave, &modelo).map_err(|e| e.to_string())?;
    println!(
        "assinado: {} {} ({} arquivos)",
        m.nome,
        m.versao,
        m.arquivos.len()
    );
    Ok(())
}

fn conferir_pasta(pasta: &str) -> Result<(), String> {
    let m = eng_erp_complemento::manifesto::conferir(
        Path::new(pasta),
        &eng_erp_complemento::CHAVE_PUBLICA,
        eng_erp_complemento::CONTRATO,
    )
    .map_err(|e| e.to_string())?;
    println!(
        "confere: {} {} ({} arquivos)",
        m.nome,
        m.versao,
        m.arquivos.len()
    );
    Ok(())
}
