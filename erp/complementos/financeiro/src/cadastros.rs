//! O serviço das contas, das categorias e das despesas fixas: listar, gravar e arquivar, cada
//! gravação auditada.

use crate::modelo::{self, DadosCategoria, DadosConta, DadosRecorrencia};
use crate::repositorio::cadastros::{Cadastros, Categoria, Conta, Recorrencia};
use chrono::NaiveDate;
use eng_plataforma::banco::{auditar, auditar_acao, Db};
use eng_plataforma::erro::Resultado;

/// As contas com o saldo de agora.
pub async fn contas(db: &Db) -> Resultado<Vec<Conta>> {
    Cadastros::contas(db).await
}

/// Cria ou grava uma conta.
pub async fn salvar_conta(
    db: &Db,
    id: Option<i64>,
    d: DadosConta,
    hoje: NaiveDate,
) -> Resultado<Vec<Conta>> {
    let d = modelo::conferir_conta(d, hoje)?;
    let mut tx = db.begin().await?;
    let id = Cadastros::salvar_conta(&mut tx, id, &d).await?;
    auditar::<(), _>(&mut tx, "conta", id, "salvar", None, Some(&d)).await?;
    tx.commit().await?;
    contas(db).await
}

/// Arquiva um cadastro (`conta`, `categoria` ou `recorrencia`).
pub async fn arquivar(db: &Db, tabela: &'static str, id: i64) -> Resultado<()> {
    let mut tx = db.begin().await?;
    Cadastros::arquivar(&mut tx, tabela, id).await?;
    auditar_acao(&mut tx, tabela, id, "arquivar").await?;
    tx.commit().await?;
    Ok(())
}

/// As categorias.
pub async fn categorias(db: &Db) -> Resultado<Vec<Categoria>> {
    Cadastros::categorias(db).await
}

/// Cria ou grava uma categoria.
pub async fn salvar_categoria(
    db: &Db,
    id: Option<i64>,
    d: DadosCategoria,
) -> Resultado<Vec<Categoria>> {
    let d = modelo::conferir_categoria(d)?;
    let mut tx = db.begin().await?;
    let id = Cadastros::salvar_categoria(&mut tx, id, &d).await?;
    auditar::<(), _>(&mut tx, "categoria", id, "salvar", None, Some(&d)).await?;
    tx.commit().await?;
    categorias(db).await
}

/// As despesas fixas.
pub async fn recorrencias(db: &Db) -> Resultado<Vec<Recorrencia>> {
    Cadastros::recorrencias(db).await
}

/// Cria ou grava uma despesa fixa e já gera os títulos que vencem até 30 dias à frente.
pub async fn salvar_recorrencia(
    db: &Db,
    id: Option<i64>,
    d: DadosRecorrencia,
    hoje: NaiveDate,
) -> Resultado<Vec<Recorrencia>> {
    let d = modelo::conferir_recorrencia(d)?;
    let mut tx = db.begin().await?;
    let id = Cadastros::salvar_recorrencia(&mut tx, id, &d).await?;
    auditar::<(), _>(&mut tx, "recorrencia", id, "salvar", None, Some(&d)).await?;
    tx.commit().await?;
    crate::sincronia::gerar_recorrencias(db, hoje).await?;
    recorrencias(db).await
}
