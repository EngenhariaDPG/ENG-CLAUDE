//! Abrir um link ou uma pasta no programa padrão do computador (navegador, WhatsApp, e-mail,
//! Explorador). Comum aos dois produtos (ADR 0040): o Comercial e o ERP só repassam o comando.

use eng_plataforma::erro::{Erro, Resultado};

/// Abre um link no programa padrão do Windows (navegador, WhatsApp, e-mail).
pub fn link(url: &str) -> Resultado<()> {
    let ok = ["https://", "http://", "mailto:", "tel:"]
        .iter()
        .any(|p| url.to_lowercase().starts_with(p));
    if !ok || url.contains('\n') {
        return Err(Erro::validacao("url", "Link inválido"));
    }
    #[cfg(windows)]
    let r = {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(0x0800_0000)
            .spawn()
    };
    #[cfg(not(windows))]
    let r = std::process::Command::new("xdg-open").arg(url).spawn();
    r.map(|_| ())
        .map_err(|e| Erro::Regra(format!("Não consegui abrir o link: {e}")))
}

/// Abre uma pasta (ou mostra um arquivo) no Explorador.
pub fn pasta(caminho: &str) -> Resultado<()> {
    let p = std::path::Path::new(caminho);
    if !p.exists() {
        return Err(Erro::validacao("caminho", "Pasta não encontrada"));
    }
    #[cfg(windows)]
    let r = {
        use std::os::windows::process::CommandExt;
        let mut c = std::process::Command::new("explorer");
        if p.is_file() {
            c.arg(format!("/select,{}", p.display()));
        } else {
            c.arg(p);
        }
        c.creation_flags(0x0800_0000).spawn()
    };
    #[cfg(not(windows))]
    let r = std::process::Command::new("xdg-open")
        .arg(if p.is_file() {
            p.parent().unwrap_or(p)
        } else {
            p
        })
        .spawn();
    r.map(|_| ())
        .map_err(|e| Erro::Regra(format!("Não consegui abrir a pasta: {e}")))
}

/// Extensões que nunca são abertas pelo Eng (programas e atalhos), mesmo que estejam no cofre.
const PERIGOSAS: &[&str] = &[
    "exe", "bat", "cmd", "com", "msi", "ps1", "vbs", "js", "scr", "lnk", "hta", "pif", "reg",
];

/// Abre um arquivo (a cópia preparada de um documento) no programa padrão do Windows: o PDF no
/// leitor, o DWG no programa de CAD, a foto no visualizador. Programas e atalhos são recusados.
pub fn arquivo(caminho: &str) -> Resultado<()> {
    let p = std::path::Path::new(caminho);
    if !p.is_file() {
        return Err(Erro::validacao("caminho", "Arquivo não encontrado"));
    }
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if PERIGOSAS.contains(&ext.as_str()) {
        return Err(Erro::validacao(
            "caminho",
            "Este tipo de arquivo não é aberto pelo Eng",
        ));
    }
    #[cfg(windows)]
    let r = {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", caminho])
            .creation_flags(0x0800_0000)
            .spawn()
    };
    #[cfg(not(windows))]
    let r = std::process::Command::new("xdg-open").arg(p).spawn();
    r.map(|_| ())
        .map_err(|e| Erro::Regra(format!("Não consegui abrir o arquivo: {e}")))
}
