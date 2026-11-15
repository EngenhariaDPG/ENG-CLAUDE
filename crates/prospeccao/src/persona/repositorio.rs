//! Repositório das personas: todo o SQL de `persona`.

use super::{DadosPersona, Persona};
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::Db;

/// Todo o SQL das personas.
pub struct Personas;

impl Repositorio for Personas {
    type Entidade = Persona;
    const TABELA: &'static str = "persona";
    const NOME: &'static str = "Persona";
    const APELIDO: &'static str = "p";
    const SELECT: &'static str = "SELECT p.id, p.nome, p.cargo, p.empresa, p.dores, p.ganhos, p.objecoes, p.como_falar, \
        p.canal_preferido, (SELECT COUNT(*) FROM campanha c WHERE c.persona_id=p.id AND c.arquivado_em IS NULL) AS campanhas, \
        p.arquivado_em FROM persona p";
}

impl Personas {
    /// Grava a persona nova (dados conferidos); devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, d: &DadosPersona) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO persona (nome, cargo, empresa, dores, ganhos, objecoes, como_falar, canal_preferido) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING id",
        )
        .bind(&d.nome)
        .bind(&d.cargo)
        .bind(&d.empresa)
        .bind(&d.dores)
        .bind(&d.ganhos)
        .bind(&d.objecoes)
        .bind(&d.como_falar)
        .bind(d.canal_preferido.map(|c| c.as_str()))
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca os dados da persona.
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, d: &DadosPersona) -> Resultado<()> {
        sqlx::query(
            "UPDATE persona SET nome=$1, cargo=$2, empresa=$3, dores=$4, ganhos=$5, objecoes=$6, como_falar=$7, \
             canal_preferido=$8 WHERE id=$9",
        )
        .bind(&d.nome)
        .bind(&d.cargo)
        .bind(&d.empresa)
        .bind(&d.dores)
        .bind(&d.ganhos)
        .bind(&d.objecoes)
        .bind(&d.como_falar)
        .bind(d.canal_preferido.map(|c| c.as_str()))
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// As personas (as ativas, ou também as arquivadas), por nome.
    pub async fn listar(db: &Db, incluir_arquivadas: bool) -> Resultado<Vec<Persona>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE ($1 OR p.arquivado_em IS NULL) ORDER BY p.arquivado_em NULLS FIRST, p.nome",
            Self::SELECT
        ))
        .bind(incluir_arquivadas)
        .fetch_all(db)
        .await?)
    }
}
