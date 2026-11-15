//! (Também a persona da campanha, ADR 0038: `definir_persona`.)
//! Cadência de vários toques (ADR 0035): depois do primeiro contato, os toques seguintes da campanha
//! (dia e canal). A agenda puxa o toque do dia enquanto o lead não responde; a resposta (pelo e-mail
//! lido ou registrada por você) para a sequência.

use super::modelo::{Campanha, Canal};
use super::repositorio::Campanhas;
use super::{buscar, CampanhaVer};
use chrono::{Duration, NaiveDate};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{auditar, Db};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Um toque da cadência: quantos dias depois do primeiro contato e por qual canal.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq)]
pub struct PassoCadencia {
    /// Dias depois do primeiro contato (1 a 90).
    pub dia: i32,
    /// E-mail, WhatsApp ou ligação.
    pub canal: Canal,
}

/// A cadência padrão: WhatsApp no dia 3, ligação no dia 7, último e-mail no dia 14.
pub fn padrao() -> Vec<PassoCadencia> {
    vec![
        PassoCadencia {
            dia: 3,
            canal: Canal::Whatsapp,
        },
        PassoCadencia {
            dia: 7,
            canal: Canal::Ligacao,
        },
        PassoCadencia {
            dia: 14,
            canal: Canal::Email,
        },
    ]
}

/// Até seis toques, em dias crescentes de 1 a 90, por e-mail, WhatsApp ou ligação. Lista vazia
/// = sem toques depois do primeiro contato.
pub fn validar(l: &[PassoCadencia]) -> Resultado<Vec<PassoCadencia>> {
    if l.len() > 6 {
        return Err(Erro::validacao("cadencia", "No máximo seis toques"));
    }
    let mut antes = 0;
    for p in l {
        if !(1..=90).contains(&p.dia) {
            return Err(Erro::validacao(
                "cadencia",
                "Os toques vão do dia 1 ao dia 90",
            ));
        }
        if p.dia <= antes {
            return Err(Erro::validacao(
                "cadencia",
                "Cada toque vem depois do anterior (dias crescentes)",
            ));
        }
        if p.canal == Canal::Visita {
            return Err(Erro::validacao(
                "cadencia",
                "Toque por e-mail, WhatsApp ou ligação (visita se combina na conversa)",
            ));
        }
        antes = p.dia;
    }
    Ok(l.to_vec())
}

/// O toque que vale hoje: o mais recente cuja data já chegou (um lead atrasado recebe uma tarefa
/// só). Devolve o número do toque (1, 2…), o passo e a data.
pub fn toque_de_hoje(
    l: &[PassoCadencia],
    primeiro_contato: NaiveDate,
    hoje: NaiveDate,
) -> Option<(usize, PassoCadencia, NaiveDate)> {
    l.iter()
        .enumerate()
        .map(|(i, p)| (i + 1, *p, primeiro_contato + Duration::days(p.dia.into())))
        .rfind(|(_, _, d)| *d <= hoje)
}

/// O tipo da tarefa do toque: ligação tem roteiro; e-mail e WhatsApp, mensagem pronta.
pub fn tipo_da_tarefa(c: Canal) -> &'static str {
    match c {
        Canal::Ligacao => "ligar_lead",
        _ => "followup_lead",
    }
}

/// Grava a cadência da campanha.
pub async fn salvar(db: &Db, id: i64, l: Vec<PassoCadencia>) -> Resultado<CampanhaVer> {
    let l = validar(&l)?;
    let antes: Campanha = buscar(db, id).await?;
    let mut tx = db.begin().await?;
    Campanhas::gravar_cadencia(&mut tx, id, &l).await?;
    auditar(
        &mut tx,
        "campanha",
        id,
        "cadencia",
        Some(&antes.cadencia.0),
        Some(&l),
    )
    .await?;
    tx.commit().await?;
    super::ver(db, id).await
}

/// Liga a campanha a uma persona (ou desliga, com `None`), auditado. A IA e o roteiro de ligação
/// passam a usar a persona.
pub async fn definir_persona(db: &Db, id: i64, persona_id: Option<i64>) -> Resultado<CampanhaVer> {
    if let Some(p) = persona_id {
        let p = crate::persona::buscar(db, p).await?;
        if p.arquivado_em.is_some() {
            return Err(Erro::Regra("Essa persona está arquivada".into()));
        }
    }
    let antes: Campanha = buscar(db, id).await?;
    let mut tx = db.begin().await?;
    Campanhas::gravar_persona(&mut tx, id, persona_id).await?;
    auditar(
        &mut tx,
        "campanha",
        id,
        "persona",
        Some(&antes.persona_id),
        Some(&persona_id),
    )
    .await?;
    tx.commit().await?;
    super::ver(db, id).await
}

#[cfg(test)]
mod testes {
    use super::*;

    fn p(dia: i32, canal: Canal) -> PassoCadencia {
        PassoCadencia { dia, canal }
    }

    #[test]
    fn cadencia_valida_e_toque_do_dia() {
        assert!(validar(&padrao()).is_ok());
        assert!(validar(&[]).unwrap().is_empty());
        assert!(validar(&[p(0, Canal::Email)]).is_err());
        assert!(validar(&[p(5, Canal::Email), p(5, Canal::Whatsapp)]).is_err());
        assert!(validar(&[p(5, Canal::Visita)]).is_err());
        assert!(validar(&[p(91, Canal::Email)]).is_err());
        let d = |dia| NaiveDate::from_ymd_opt(2026, 11, dia).unwrap();
        let l = padrao();
        assert_eq!(toque_de_hoje(&l, d(1), d(3)), None);
        assert_eq!(toque_de_hoje(&l, d(1), d(4)).map(|x| x.0), Some(1));
        // atrasado: só o toque mais recente
        let (n, passo, data) = toque_de_hoje(&l, d(1), d(20)).unwrap();
        assert_eq!((n, passo.canal, data), (3, Canal::Email, d(15)));
        assert_eq!(tipo_da_tarefa(Canal::Ligacao), "ligar_lead");
        assert_eq!(tipo_da_tarefa(Canal::Whatsapp), "followup_lead");
    }
}
