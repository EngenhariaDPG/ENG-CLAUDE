//! Calendário de dias úteis: feriados nacionais (fixos e os que dependem da Páscoa) e os feriados
//! locais cadastrados pelo escritório. Prazos em dias úteis da agenda, dos contratos e das
//! obrigações contam por aqui.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | Páscoa, feriados nacionais, [`Calendario`] (a conta dos dias úteis) |
//! | repositório | [`repositorio`] | o SQL dos feriados locais ([`FeriadosLocais`]) |
//! | serviço | este arquivo | carregar o calendário, listar, salvar e remover feriados |

pub mod modelo;
pub mod repositorio;

pub use modelo::{feriados_nacionais, pascoa, Calendario, Feriado, Feriados};
pub use repositorio::FeriadosLocais;

use chrono::{Datelike, NaiveDate};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::{auditar, hoje, obrigatorio, Db};
use serde_json::json;

impl Calendario {
    /// O calendário com os feriados locais do banco.
    pub async fn carregar(db: &Db) -> Resultado<Calendario> {
        Ok(Calendario::com_locais(FeriadosLocais::datas(db).await?))
    }
}

/// Os feriados do ano (o atual, se vazio): nacionais e locais.
pub async fn feriados(db: &Db, ano: Option<i32>) -> Resultado<Feriados> {
    let ano = ano.unwrap_or_else(|| hoje().year());
    Ok(Feriados {
        nacionais: feriados_nacionais(ano)
            .into_iter()
            .map(|(data, nome)| Feriado {
                data,
                nome: nome.into(),
            })
            .collect(),
        locais: FeriadosLocais::do_ano(db, ano).await?,
    })
}

/// Cadastra (ou renomeia) um feriado local.
pub async fn feriado_salvar(db: &Db, data: NaiveDate, nome: String) -> Resultado<()> {
    let nome = obrigatorio("nome", "Nome", &nome)?;
    let mut tx = db.begin().await?;
    FeriadosLocais::gravar(&mut tx, data, &nome).await?;
    // a tabela não tem id: a data vai nos dados da auditoria
    let novo = json!({ "data": data, "nome": nome });
    auditar(&mut tx, "feriado", 0, "salvar", None::<&()>, Some(&novo)).await?;
    tx.commit().await?;
    Ok(())
}

/// Tira um feriado local.
pub async fn feriado_remover(db: &Db, data: NaiveDate) -> Resultado<()> {
    let mut tx = db.begin().await?;
    FeriadosLocais::remover(&mut tx, data).await?;
    let antigo = json!({ "data": data });
    auditar(&mut tx, "feriado", 0, "remover", Some(&antigo), None::<&()>).await?;
    tx.commit().await?;
    Ok(())
}
