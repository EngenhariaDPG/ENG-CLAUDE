//! O serviço dos relatórios: o DRE de um mês com os números do banco, a lista de cobrança e o
//! registro de cada contato (com o próximo combinado, que é a "tarefa" de cobrar de novo).

use super::cobranca::{self, Devedor};
use super::dre::{self, Dre};
use crate::modelo::mes;
use crate::repositorio::relatorios::{ContatoCobranca, Relatorios};
use chrono::{Datelike, NaiveDate};
use eng_plataforma::banco::{auditar, Db};
use eng_plataforma::campos::opcional;
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Um contato de cobrança a registrar.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct NovoContato {
    /// Os títulos cobrados.
    pub titulos: Vec<i64>,
    /// `whatsapp`, `email`, `telefone` ou `outro`.
    pub canal: String,
    /// O que ficou combinado.
    pub obs: Option<String>,
    /// Quando cobrar de novo.
    pub proximo_contato: Option<NaiveDate>,
}

/// O DRE do mês de `m` pela `base` (`competencia` ou `caixa`).
pub async fn dre(db: &Db, m: NaiveDate, base: &str) -> Resultado<Dre> {
    let m = mes(m);
    let jan = NaiveDate::from_ymd_opt(m.year(), 1, 1).unwrap_or(m);
    let movimentos = match base {
        "caixa" => Relatorios::dre_caixa(db, jan, m).await?,
        _ => Relatorios::dre_competencia(db, jan, m).await?,
    };
    let base = if base == "caixa" {
        "caixa"
    } else {
        "competencia"
    };
    Ok(dre::montar(m, base, &movimentos))
}

/// Os clientes com títulos atrasados.
pub async fn cobranca(db: &Db, hoje: NaiveDate) -> Resultado<Vec<Devedor>> {
    Ok(cobranca::devedores(
        Relatorios::atrasados(db, hoje).await?,
        hoje,
    ))
}

/// Quantos títulos atrasados precisam de contato hoje (para o resumo).
pub async fn cobrar_hoje(db: &Db, hoje: NaiveDate) -> Resultado<usize> {
    Ok(Relatorios::atrasados(db, hoje)
        .await?
        .iter()
        .filter(|a| cobranca::precisa_hoje(a, hoje))
        .count())
}

/// Registra o contato em cada título cobrado (a receber e em aberto).
pub async fn registrar(db: &Db, c: NovoContato, hoje: NaiveDate) -> Resultado<Vec<Devedor>> {
    if !["whatsapp", "email", "telefone", "outro"].contains(&c.canal.as_str()) {
        return Err(Erro::validacao("canal", "Escolha por onde cobrou"));
    }
    if c.titulos.is_empty() {
        return Err(Erro::validacao("titulos", "Escolha o que foi cobrado"));
    }
    if c.proximo_contato.is_some_and(|p| p < hoje) {
        return Err(Erro::validacao(
            "proximo_contato",
            "O próximo contato é de hoje em diante",
        ));
    }
    let obs = opcional(&c.obs);
    let mut tx = db.begin().await?;
    for t in &c.titulos {
        if !Relatorios::cobravel(&mut tx, *t).await? {
            return Err(Erro::Regra("Um dos títulos não está mais em aberto".into()));
        }
        let id = Relatorios::registrar_cobranca(
            &mut tx,
            *t,
            &c.canal,
            obs.as_deref(),
            c.proximo_contato,
        )
        .await?;
        auditar::<(), _>(&mut tx, "cobranca", id, "registrar", None, Some(&c)).await?;
    }
    tx.commit().await?;
    cobranca(db, hoje).await
}

/// Os contatos de cobrança de um título.
pub async fn contatos(db: &Db, titulo: i64) -> Resultado<Vec<ContatoCobranca>> {
    Relatorios::contatos(db, titulo).await
}
