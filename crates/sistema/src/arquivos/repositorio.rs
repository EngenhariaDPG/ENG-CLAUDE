//! Registro no banco dos arquivos do cofre: um registro por conteúdo (sha256). A tabela era do
//! módulo Documentos e passou para a plataforma na 2.22 (ADR 0025), com o comprovante do aceite.

use super::Guardado;
use crate::db::Tx;
use eng_plataforma::erro::Resultado;

/// Os arquivos do cofre registrados no banco (`plataforma.arquivo`).
pub struct Arquivos;

impl Arquivos {
    /// Registra um arquivo já guardado no cofre; o mesmo conteúdo devolve o mesmo id.
    pub async fn registrar(tx: &mut Tx<'_>, g: &Guardado) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO arquivo (sha256, tamanho, extensao) VALUES ($1,$2,$3) \
             ON CONFLICT (sha256) DO UPDATE SET sha256=EXCLUDED.sha256 RETURNING id",
        )
        .bind(&g.sha256)
        .bind(g.tamanho as i64)
        .bind(&g.extensao)
        .fetch_one(&mut **tx)
        .await?)
    }
}
