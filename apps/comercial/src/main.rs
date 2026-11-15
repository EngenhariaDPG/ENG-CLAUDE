//! Eng (o Eng Comercial) — clientes, vendas e prospecção: painel do dia, empresas, contatos, agenda, funil,
//! propostas, campanhas e e-mail. É o `Eng.exe` que o atalho "Eng" abre (ADR 0025); fala com o Eng Servidor
//! (ver `eng-shell`).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    eng_shell::rodar("comercial", tauri::generate_context!());
}
