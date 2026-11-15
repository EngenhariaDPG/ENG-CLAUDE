//! Saída da linha de comando: JSON ou texto (`mostrar`) e linhas que o instalador lê sem estragar os acentos.
//!
//! No terminal, o Rust escreve UTF-8 e o Windows mostra certo. Quando a saída vai para um cano
//! (o instalador NSIS lê com `nsExec::ExecToLog`), quem lê espera a página de código ANSI do
//! Windows (no Brasil, 1252): "versão" em UTF-8 aparecia como "versÃ£o". Então, no Windows e
//! fora do terminal, convertemos para a página ANSI antes de escrever.

use serde_json::Value;
use std::io::Write;

/// Mostra `v`: em JSON bonito com `--json` (para scripts), senão do jeito de `f` (tabela ou texto).
pub fn mostrar(json: bool, v: &Value, f: &dyn Fn(&Value)) {
    if json {
        println!("{}", serde_json::to_string_pretty(v).unwrap_or_default());
    } else {
        f(v)
    }
}

/// Escreve uma linha na saída padrão (como `println!`), com os acentos certos no instalador.
pub fn linha(texto: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(&codificar(texto, para_cano()));
    let _ = out.write_all(b"\r\n");
    let _ = out.flush();
}

fn para_cano() -> bool {
    use std::io::IsTerminal;
    cfg!(windows) && !std::io::stdout().is_terminal()
}

#[cfg(windows)]
fn codificar(texto: &str, ansi: bool) -> Vec<u8> {
    use windows_sys::Win32::Globalization::{WideCharToMultiByte, CP_ACP};
    if !ansi || texto.is_ascii() {
        return texto.as_bytes().to_vec();
    }
    // a seta não existe na página 1252 (viraria "?")
    let texto = texto.replace('→', "->");
    let largo: Vec<u16> = texto.encode_utf16().collect();
    unsafe {
        let n = WideCharToMultiByte(
            CP_ACP,
            0,
            largo.as_ptr(),
            largo.len() as i32,
            std::ptr::null_mut(),
            0,
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        if n <= 0 {
            return texto.as_bytes().to_vec();
        }
        let mut buf = vec![0u8; n as usize];
        WideCharToMultiByte(
            CP_ACP,
            0,
            largo.as_ptr(),
            largo.len() as i32,
            buf.as_mut_ptr(),
            n,
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        buf
    }
}

#[cfg(not(windows))]
fn codificar(texto: &str, _ansi: bool) -> Vec<u8> {
    texto.as_bytes().to_vec()
}
