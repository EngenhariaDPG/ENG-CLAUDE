//! Painel do dia (a primeira tela do Eng): a agenda, as vendas que pedem atenção e os e-mails de
//! clientes esperando resposta.

use crate::crm::{self, Atividade, FiltroAtividade, Oportunidade};
use crate::db::{hoje, Db};
use crate::erro::Resultado;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Os totais do painel.
#[derive(Debug, Serialize, TS)]
pub struct Totais {
    /// Valor das oportunidades em aberto.
    #[ts(type = "string")]
    pub funil_aberto: Decimal,
    /// Valor das oportunidades em aberto pela probabilidade.
    #[ts(type = "string")]
    pub funil_ponderado: Decimal,
    /// Oportunidades em aberto.
    pub oportunidades_abertas: usize,
}

/// O painel do dia.
#[derive(Debug, Serialize, TS)]
pub struct PainelHoje {
    /// A data de hoje.
    pub hoje: NaiveDate,
    /// Atividades marcadas para hoje.
    pub atividades: Vec<Atividade>,
    /// Oportunidades com a próxima atividade vencida ou hoje.
    pub followups: Vec<Oportunidade>,
    /// Oportunidades em aberto sem próxima atividade.
    pub sem_followup: Vec<Oportunidade>,
    /// Respostas de clientes por e-mail esperando você conferir.
    pub emails_pendentes: Vec<crate::email::Resposta>,
    /// Propostas que expiraram agora (passaram para expiradas)
    pub propostas_expiradas_agora: u64,
    /// Os totais.
    pub totais: Totais,
    /// Tarefas do dia (agenda).
    pub agenda: crate::agenda::AgendaHoje,
    /// Obras novas do Cadastro Nacional de Obras desde a última vez que a lista foi aberta (fase 9, F9-R04).
    pub obras_cno_novas: i64,
}

/// O painel do dia.
pub async fn hoje_painel(db: &Db) -> Resultado<PainelHoje> {
    let hoje = hoje();
    let expiradas = crate::proposta::expirar_vencidas(db).await?;
    let atividades = crm::atividade_listar(
        db,
        FiltroAtividade {
            pendentes_ate: Some(hoje),
            limite: Some(100),
            ..Default::default()
        },
    )
    .await?;
    let funil = crm::funil(db).await?;
    let Funil {
        followups,
        sem_followup,
        aberto,
        ponderado,
        n_abertas,
    } = resumo_do_funil(funil, hoje);
    let mut emails_pendentes = crate::email::respostas(db, Some("pendente".into())).await?;
    emails_pendentes.truncate(20);
    Ok(PainelHoje {
        hoje,
        totais: Totais {
            funil_aberto: aberto,
            funil_ponderado: ponderado,
            oportunidades_abertas: n_abertas,
        },
        atividades,
        followups,
        sem_followup,
        emails_pendentes,
        propostas_expiradas_agora: expiradas,
        agenda: crate::agenda::agenda_hoje(db).await?,
        obras_cno_novas: eng_prospeccao::obras_cno::novas_para_ver(db).await?,
    })
}

/// O funil aberto resumido para o painel.
struct Funil {
    followups: Vec<Oportunidade>,
    sem_followup: Vec<Oportunidade>,
    aberto: Decimal,
    ponderado: Decimal,
    n_abertas: usize,
}

/// Soma o funil aberto e separa as oportunidades com retorno vencido e as sem retorno marcado.
fn resumo_do_funil(funil: Vec<crm::ColunaFunil>, hoje: NaiveDate) -> Funil {
    let mut followups = vec![];
    let mut sem_followup = vec![];
    let mut aberto = Decimal::ZERO;
    let mut ponderado = Decimal::ZERO;
    let mut n_abertas = 0;
    for col in funil.into_iter().filter(|c| c.estagio.aberto()) {
        aberto += col.total;
        ponderado += col.ponderado;
        n_abertas += col.quantidade;
        for o in col.itens {
            match o.proxima_atividade_em {
                None => sem_followup.push(o),
                Some(d) if d <= hoje => followups.push(o),
                _ => {}
            }
        }
    }
    followups.sort_by_key(|o| o.proxima_atividade_em);
    Funil {
        followups,
        sem_followup,
        aberto,
        ponderado,
        n_abertas,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn reais() {
        assert_eq!(
            eng_plataforma::dinheiro::valor(Decimal::new(123456780, 2)),
            "1.234.567,80"
        );
        assert_eq!(
            eng_plataforma::dinheiro::valor(Decimal::from(500)),
            "500,00"
        );
    }
}
