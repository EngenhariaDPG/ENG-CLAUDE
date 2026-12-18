//! [F26-R06] A sondagem das bases públicas para o relatório de funcionamento: cada base responde qual é o arquivo
//! mais novo no portal de origem, sem baixar o arquivo e sem mexer na cópia local. Assim o relatório mostra se o
//! endereço, o formato da listagem e a internet do computador ainda servem para importar.

use eng_plataforma::erro::{Erro, Resultado};

/// O que a base respondeu agora: a frase do arquivo mais novo, ou o erro em português.
pub async fn sondar(fonte: &str, ufs: &[String]) -> Resultado<String> {
    match fonte {
        "pgfn" => super::pgfn::sondar().await,
        "sif" => super::sif::sondar().await,
        "semad" => super::semad::sondar().await,
        "sancoes" => super::sancoes::sondar().await,
        "rntrc" => super::rntrc::sondar().await,
        "cadastur" => super::cadastur::sondar().await,
        "cnes_equip" => super::saude_equip::sondar().await,
        "ibama_ctf" => super::ibama::sondar(ufs).await,
        "inep_escolas" => super::escolas::sondar().await,
        "emprego" => super::emprego::sondar().await,
        "cat" => super::cat::sondar().await,
        outra => Err(Erro::Regra(format!("base desconhecida: {outra}"))),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F26-R06] Uma base que o Eng não conhece vira erro, não pânico.
    #[tokio::test]
    async fn f26_r06_base_desconhecida() {
        assert!(sondar("nenhuma", &[]).await.is_err());
    }
}
