//! Busca global: empresa, CNPJ, contato, oportunidade e proposta.

pub mod repositorio;

use crate::db::{padrao_like, so_digitos, Db};
use crate::erro::Resultado;
use serde::Serialize;
use ts_rs::TS;

/// Um resultado da busca: o tipo, o id e o que aparece na lista.
#[derive(Debug, Serialize, sqlx::FromRow, TS)]
pub struct ResultadoBusca {
    /// `empresa`, `contato`, `oportunidade` ou `proposta`.
    pub tipo: String,
    /// Identificador no banco.
    pub id: i64,
    /// O que aparece na lista.
    pub titulo: String,
    /// Detalhe (cliente, cidade, situação)
    pub subtitulo: Option<String>,
}

/// Busca o texto em tudo (até 5 por tipo); CNPJ também pelos números.
pub async fn buscar(db: &Db, texto: &str) -> Resultado<Vec<ResultadoBusca>> {
    let t = texto.trim();
    if t.chars().count() < 2 {
        return Ok(vec![]);
    }
    let p = padrao_like(t);
    // CNPJ pode ter letras (alfanumérico): só considera quando o texto tem algum número
    let dig = if t.chars().any(|c| c.is_ascii_digit()) {
        crate::db::normalizar_cnpj(t)
    } else {
        so_digitos(t)
    };
    let cnpj = if dig.len() >= 4 {
        format!("%{dig}%")
    } else {
        // padrão que nunca casa (o PostgreSQL não aceita o byte 0 em texto)
        "\u{1}".into()
    };
    repositorio::buscar(db, &p, &cnpj).await
}
