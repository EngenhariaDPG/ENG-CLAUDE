//! Os dados da própria empresa (registro único, `cadastro.empresa`).
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | [`Empresa`], [`RegimeTributario`] e a conferência dos dados |
//! | repositório | [`repositorio`] | o SQL da tabela ([`RepositorioEmpresa`]) |
//! | serviço | este arquivo | ler e salvar (conferido e auditado) |

pub mod modelo;
pub mod repositorio;

pub use modelo::{conferir, Empresa, RegimeTributario};
pub use repositorio::RepositorioEmpresa;

use eng_plataforma::banco::auditar;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;

/// Os dados da empresa (com os campos vazios enquanto ninguém preencheu).
pub async fn ver(db: &Db) -> Resultado<Empresa> {
    RepositorioEmpresa::ler(db).await
}

/// Confere e grava os dados da empresa, com a auditoria (antes e depois) na mesma transação.
/// Devolve os dados como ficaram no banco.
pub async fn salvar(db: &Db, dados: Empresa) -> Resultado<Empresa> {
    let conferidos = conferir(dados)?;
    let mut tx = db.begin().await?;
    let antes = RepositorioEmpresa::travar(&mut tx).await?;
    RepositorioEmpresa::gravar(&mut tx, &conferidos).await?;
    let depois = RepositorioEmpresa::travar(&mut tx).await?;
    auditar(&mut tx, "empresa", 1, "editar", Some(&antes), Some(&depois)).await?;
    tx.commit().await?;
    Ok(depois)
}
