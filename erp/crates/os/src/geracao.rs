//! De onde as OS nascem além da avulsa em branco:
//!
//! - [`gerar`]: o cronograma dos contratos recorrentes ativos (ver [`crate::agenda`]) até 30 dias
//!   à frente, e o cancelamento das OS abertas de contrato que terminou. Roda sozinho uma vez por
//!   dia com o programa aberto e pelo botão da tela; é idempotente (a mesma OS não sai duas vezes,
//!   nem a cancelada volta).
//! - [`do_contrato`]: o rascunho de uma OS a mais de um contrato (chamado, implantação).
//! - [`do_orcamento`]: o rascunho da OS do orçamento aceito sem contrato, com o valor a faturar.

use crate::agenda;
use crate::modelo::{Cancelamento, DadosOs, OrigemOs};
use crate::repositorio::Ordens;
use crate::servico::checklists;
use chrono::NaiveDate;
use eng_erp_contrato::modelo::{StatusContrato, TipoContrato};
use eng_erp_contrato::parcelas::primeiro_dia;
use eng_plataforma::banco::{auditar, proximo_codigo};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tempo::data_br;
use eng_sistema::db::{hoje, Db};
use serde::Serialize;
use ts_rs::TS;

/// Quantos dias à frente o cronograma gera as OS.
pub const HORIZONTE_DIAS: i64 = 30;

/// O que a geração fez.
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct Geracao {
    /// OS novas do cronograma.
    pub criadas: usize,
    /// OS abertas canceladas porque o contrato terminou.
    pub canceladas: usize,
}

/// Gera as OS do cronograma dos contratos recorrentes ativos até `hoje` + 30 dias (a partir do mês
/// em que cada contrato foi ativado) e cancela as abertas de contrato encerrado ou cancelado com
/// competência depois do mês do fim. Cada OS nova é gravada e auditada na sua transação.
pub async fn gerar(db: &Db, hoje: NaiveDate) -> Resultado<Geracao> {
    let mut g = Geracao::default();
    let ate = hoje + chrono::Duration::days(HORIZONTE_DIAS);
    for r in eng_erp_contrato::servico::listar(db, None, Some("ativo"), None).await? {
        if r.tipo != TipoContrato::Recorrente {
            continue;
        }
        let c = eng_erp_contrato::servico::ver(db, r.id).await?;
        let desde = c.ativado_em.map(|a| a.date()).unwrap_or(hoje);
        for p in agenda::do_contrato(&c.dados, desde, ate) {
            if criar_do_periodo(db, r.id, &c.dados, &p).await? {
                g.criadas += 1;
            }
        }
    }
    for status in [StatusContrato::Encerrado, StatusContrato::Cancelado] {
        for r in eng_erp_contrato::servico::listar(db, None, Some(status.as_str()), None).await? {
            g.canceladas += cancelar_do_contrato(db, r.id).await?;
        }
    }
    Ok(g)
}

/// Grava a OS do período, se ainda não existe. Devolve se criou.
async fn criar_do_periodo(
    db: &Db,
    contrato_id: i64,
    c: &eng_erp_contrato::modelo::DadosContrato,
    p: &agenda::OsDoPeriodo,
) -> Resultado<bool> {
    let checklist = checklists(db, p.servico_id).await;
    let mut tx = db.begin().await?;
    if Ordens::existe_do_periodo(&mut tx, contrato_id, &p.chave, p.competencia).await? {
        return Ok(false);
    }
    let d = DadosOs {
        parceiro_id: c.parceiro_id,
        contato_id: c.contato_id,
        contrato_id: Some(contrato_id),
        titulo: p.titulo.clone(),
        descricao: p.detalhe.clone(),
        data_prevista: Some(p.data_prevista),
        checklist,
        ..Default::default()
    };
    let codigo = proximo_codigo(&mut tx, "OS").await?;
    let id = Ordens::criar(
        &mut tx,
        &codigo,
        OrigemOs::Contrato,
        Some((&p.chave, p.competencia)),
        &d,
    )
    .await?;
    auditar::<(), _>(&mut tx, "os", id, "gerar", None, Some(&d)).await?;
    tx.commit().await?;
    Ok(true)
}

/// Cancela as OS abertas do contrato que terminou com competência depois do mês do fim.
async fn cancelar_do_contrato(db: &Db, contrato_id: i64) -> Resultado<usize> {
    let c = eng_erp_contrato::servico::ver(db, contrato_id).await?;
    let Some(fim) = c.encerramento.as_ref().and_then(|e| e.em) else {
        return Ok(0);
    };
    let mut tx = db.begin().await?;
    let ids = Ordens::abertas_do_contrato_depois(&mut tx, contrato_id, primeiro_dia(fim)).await?;
    let motivo = Cancelamento {
        motivo: format!(
            "Contrato {} {} em {}",
            c.codigo,
            if c.status == StatusContrato::Cancelado {
                "cancelado"
            } else {
                "encerrado"
            },
            data_br(fim)
        ),
        em: Some(hoje()),
    };
    for id in &ids {
        Ordens::cancelar(&mut tx, *id, &motivo).await?;
        auditar::<(), _>(&mut tx, "os", *id, "cancelar", None, Some(&motivo)).await?;
    }
    tx.commit().await?;
    Ok(ids.len())
}

/// O rascunho de uma OS a mais do contrato ativo: cliente, contato e o checklist de todos os serviços
/// do escopo (tire o que não for desta visita).
pub async fn do_contrato(db: &Db, contrato_id: i64) -> Resultado<DadosOs> {
    let c = eng_erp_contrato::servico::ver(db, contrato_id).await?;
    if c.status != StatusContrato::Ativo {
        return Err(Erro::Regra("OS só de contrato ativo".into()));
    }
    let servicos: Vec<i64> = c.dados.itens.iter().filter_map(|i| i.servico_id).collect();
    Ok(DadosOs {
        parceiro_id: c.dados.parceiro_id,
        contato_id: c.dados.contato_id,
        contrato_id: Some(contrato_id),
        titulo: c.dados.titulo.clone(),
        data_prevista: Some(hoje()),
        checklist: checklists(db, servicos).await,
        ..Default::default()
    })
}

/// O rascunho da OS do orçamento aceito: o escopo da opção aceita na descrição, o checklist dos
/// serviços do catálogo e o valor aceito a faturar quando concluir.
pub async fn do_orcamento(db: &Db, orcamento_id: i64) -> Resultado<DadosOs> {
    let o = eng_erp_orcamento::servico::ver(db, orcamento_id).await?;
    let aceite = o
        .aceite
        .as_ref()
        .ok_or_else(|| Erro::Regra("Só o orçamento aceito vira OS".into()))?;
    let opcao = o
        .dados
        .opcoes
        .get(aceite.opcao)
        .ok_or_else(|| Erro::Regra("A opção aceita não está no orçamento".into()))?;
    let escopo: Vec<String> = opcao
        .itens
        .iter()
        .map(|i| {
            format!(
                "• {} ({} {})",
                i.descricao,
                i.quantidade.normalize(),
                i.unidade.as_deref().unwrap_or("")
            )
        })
        .collect();
    let servicos: Vec<i64> = opcao.itens.iter().filter_map(|i| i.servico_id).collect();
    Ok(DadosOs {
        parceiro_id: o.dados.parceiro_id,
        contato_id: o.dados.contato_id,
        orcamento_id: Some(orcamento_id),
        titulo: o.dados.titulo.clone(),
        descricao: Some(format!(
            "Conforme a proposta {}:\n{}",
            o.codigo,
            escopo.join("\n")
        )),
        data_prevista: Some(hoje()),
        checklist: checklists(db, servicos).await,
        valor_a_faturar: aceite.valor.map(crate::modelo::dinheiro),
        ..Default::default()
    })
}
