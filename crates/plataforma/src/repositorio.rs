//! Repositório: o único lugar do SQL de uma entidade (etapa 5 da ADR 0022).
//!
//! Cada módulo é dividido em **modelo** (tipos e regras, sem banco), **repositório** (o SQL) e
//! **serviço** (abre a transação, carrega pelo repositório, aplica as regras, grava, audita e avisa
//! os eventos). O repositório de uma entidade é um tipo que implementa [`Repositorio`]: diz a tabela,
//! o `SELECT` que monta a entidade e o nome para as mensagens, e ganha pronto o que todo repositório
//! repete — buscar pelo id, travar o registro numa transação e arquivar.
//!
//! O resto do SQL da entidade (inserir, atualizar, listar com filtro) são métodos do mesmo tipo, no
//! arquivo `repositorio.rs` do módulo. A métrica `sql_fora_de_repositorio` conta o SQL que ainda está
//! fora desses arquivos.
//!
//! ```ignore
//! /// Todo o SQL dos títulos.
//! pub struct Titulos;
//!
//! impl Repositorio for Titulos {
//!     type Entidade = Titulo;
//!     const TABELA: &'static str = "titulo";
//!     const NOME: &'static str = "Título";
//!     const APELIDO: &'static str = "t";
//!     const SELECT: &'static str = "SELECT t.id, t.codigo, … FROM titulo t LEFT JOIN empresa e ON …";
//! }
//!
//! let t = Titulos::buscar(&db, 7).await?;          // erro "Título não encontrado" se não existe
//! let t = Titulos::travar(&mut tx, 7).await?;      // SELECT … FOR UPDATE OF t
//! ```

use crate::banco::{auditar_acao, Db, Tx};
use crate::erro::{Erro, Resultado};
use sqlx::postgres::PgRow;
use sqlx::FromRow;
use std::future::Future;

/// O repositório de uma entidade: a tabela, o `SELECT` que a monta e o que todo repositório faz.
pub trait Repositorio {
    /// A entidade como as telas a veem (uma linha do [`SELECT`](Repositorio::SELECT)).
    type Entidade: for<'r> FromRow<'r, PgRow> + Send + Unpin;

    /// A tabela principal (auditoria e arquivamento): `"titulo"`.
    const TABELA: &'static str;

    /// O nome da entidade nas mensagens (`"Título"` → "Título não encontrado").
    const NOME: &'static str;

    /// O apelido da tabela principal no `SELECT` (`"t"`), usado no `WHERE` e no `FOR UPDATE OF`.
    const APELIDO: &'static str;

    /// O `SELECT` que monta a entidade, com os `JOIN`s e sem `WHERE`.
    const SELECT: &'static str;

    /// A entidade `id`; erro [`Erro::NaoEncontrado`] se não existe.
    fn buscar(db: &Db, id: i64) -> impl Future<Output = Resultado<Self::Entidade>> + Send {
        async move {
            sqlx::query_as(&format!("{} WHERE {}.id=$1", Self::SELECT, Self::APELIDO))
                .bind(id)
                .fetch_optional(db)
                .await?
                .ok_or_else(|| Erro::NaoEncontrado(Self::NOME.into()))
        }
    }

    /// A entidade `id` travada para alteração até o fim da transação (`FOR UPDATE`): duas
    /// gravações ao mesmo tempo no mesmo registro esperam uma pela outra.
    fn travar<'a>(
        tx: &'a mut Tx<'_>,
        id: i64,
    ) -> impl Future<Output = Resultado<Self::Entidade>> + Send + 'a {
        async move {
            let sql = format!(
                "{} WHERE {apelido}.id=$1 FOR UPDATE OF {apelido}",
                Self::SELECT,
                apelido = Self::APELIDO
            );
            sqlx::query_as(&sql)
                .bind(id)
                .fetch_optional(&mut **tx)
                .await?
                .ok_or_else(|| Erro::NaoEncontrado(Self::NOME.into()))
        }
    }

    /// Arquiva o registro (nada é apagado: marca `arquivado_em`) e audita, numa transação própria;
    /// erro [`Erro::NaoEncontrado`] se não existe ou já estava arquivado.
    fn arquivar(db: &Db, id: i64) -> impl Future<Output = Resultado<()>> + Send {
        async move {
            let mut tx = db.begin().await?;
            let sql = format!(
                "UPDATE {} SET arquivado_em=LOCALTIMESTAMP(3) WHERE id=$1 AND arquivado_em IS NULL",
                Self::TABELA
            );
            let r = sqlx::query(&sql).bind(id).execute(&mut *tx).await?;
            if r.rows_affected() == 0 {
                return Err(Erro::NaoEncontrado(Self::NOME.into()));
            }
            auditar_acao(&mut tx, Self::TABELA, id, "arquivar").await?;
            tx.commit().await?;
            Ok(())
        }
    }
}
