//! Parâmetros do sistema: valores simples por chave (cursores das tarefas, marcas de "já feito"),
//! guardados na tabela `parametro`. Só este módulo grava nela.

pub mod repositorio;

pub use repositorio::Parametros;

use crate::db::Db;
use eng_plataforma::erro::Resultado;

/// O valor da chave, se gravado.
pub async fn ler(db: &Db, chave: &str) -> Resultado<Option<String>> {
    Parametros::ler(db, chave).await
}

/// Grava (ou troca) o valor da chave.
pub async fn gravar(db: &Db, chave: &str, valor: &str) -> Resultado<()> {
    Parametros::gravar(db, chave, valor).await
}

/// Grava a chave só se ainda não existe; devolve se gravou (a primeira vez de algo).
pub async fn gravar_se_novo(db: &Db, chave: &str, valor: &str) -> Resultado<bool> {
    Parametros::gravar_se_novo(db, chave, valor).await
}

/// Soma `n` ao contador da chave (começa do zero) e devolve o total.
pub async fn somar(db: &Db, chave: &str, n: i64) -> Resultado<i64> {
    Parametros::somar(db, chave, n).await
}
