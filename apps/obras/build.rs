//! Build do Tauri: gera o contexto da janela (configuração, ícones e permissões) a partir do `tauri.conf.json`.
//!
//! Também grava a validade da cópia (pedido do Denys em 17/12): `JF_OBRAS_COMPILADO` (agora, ou `JF_OBRAS_BUILD`
//! em segundos desde 1970) e `JF_OBRAS_ATE` (mais `JF_OBRAS_DIAS` dias, 90 se não vier). O
//! `scripts/build-obras-windows.sh` passa `JF_OBRAS_BUILD` a cada build, para a data não ficar presa na anterior.

use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    println!("cargo:rerun-if-env-changed=JF_OBRAS_BUILD");
    println!("cargo:rerun-if-env-changed=JF_OBRAS_DIAS");
    let agora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let compilado = std::env::var("JF_OBRAS_BUILD")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(agora);
    let dias = std::env::var("JF_OBRAS_DIAS")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(90);
    println!("cargo:rustc-env=JF_OBRAS_COMPILADO={compilado}");
    println!("cargo:rustc-env=JF_OBRAS_ATE={}", compilado + dias * 86_400);
    tauri_build::build()
}
