//! O `JFObras.exe`: só liga o JF Obras (o programa inteiro está na biblioteca, `lib.rs`, que o Android também usa).

// sem a janela preta do console no Windows (na build de release)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    jf_obras_lib::run();
}
