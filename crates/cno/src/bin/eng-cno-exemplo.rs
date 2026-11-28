//! Grava o `cno.zip` de exemplo (dados fictícios) para o ponta a ponta da fase 9 (`tools/ponta_a_ponta/fase9.py`).
//! Uso: `eng-cno-exemplo <caminho do zip>`.

fn main() {
    let Some(caminho) = std::env::args().nth(1) else {
        eprintln!("uso: eng-cno-exemplo <caminho do zip>");
        std::process::exit(2);
    };
    if let Err(e) = eng_cno::exemplo::gravar(
        std::path::Path::new(&caminho),
        &eng_cno::exemplo::obras_padrao(),
    ) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
