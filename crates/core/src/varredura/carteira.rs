//! Tarefas da carteira (ADR 0030): renovação antes do vencimento, pedido de avaliação e de
//! indicação depois da entrega, serviços relacionados para oferecer e o agradecimento ao parceiro
//! cuja indicação virou venda (ADR 0033).

use super::curto;
use super::repositorio::LeiturasDaVarredura;
use super::Gerador;
use crate::agenda::NovaTarefa;
use crate::cnpj::nome_curto;
use crate::db::Tx;
use crate::erro::Resultado;
use chrono::{Duration, NaiveDate};
use eng_plataforma::tempo::data_br;
use serde_json::json;

/// Renovação: `renovacao_dias` antes do vencimento (60 e 30 dias), só o passo mais recente que
/// já passou. Some quando a renovação é aberta, o item é renovado ou o cliente não renova.
pub(super) async fn renovacoes(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    let h = g.hoje;
    let maior = g.cfg.renovacao_dias.iter().copied().max().unwrap_or(60);
    let itens = LeiturasDaVarredura::itens_vencendo(tx, h + Duration::days(maior)).await?;
    for (id, descricao, vence, op, emp, nome, valor) in itens {
        let passos: Vec<(i64, NaiveDate)> = g
            .cfg
            .renovacao_dias
            .iter()
            .map(|n| (*n, vence - Duration::days(*n)))
            .collect();
        // o passo de hoje ou o último que já passou (um item vencido gera uma tarefa só)
        let Some((n, data)) = passos
            .iter()
            .filter(|(_, d)| *d <= h)
            .max_by_key(|(_, d)| *d)
            .copied()
        else {
            continue;
        };
        let venceu = vence < h;
        g.criar(
            tx,
            NovaTarefa {
                tipo: "renovacao".into(),
                titulo: format!(
                    "Renovar {} — {}{}",
                    curto(&descricao, 30),
                    nome_curto(&nome),
                    if venceu { " (vencida)" } else { "" }
                ),
                descricao: Some(format!(
                    "Venda de R$ {}. Mande a mensagem e, se o cliente topar, abra a renovação na Carteira (vira oportunidade no funil).",
                    eng_plataforma::dinheiro::valor(valor)
                )),
                data: data.max(h),
                prioridade: if venceu { 1 } else { 2 },
                origem_tipo: "carteira".into(),
                origem_id: Some(id),
                empresa_id: Some(emp),
                oportunidade_id: Some(op),
                contexto: Some(json!({ "vencimento": data_br(vence), "servico": descricao })),
                chave_unica: Some(format!("renovacao:{id}:{n}")),
                ..Default::default()
            },
        )
        .await?;
    }
    Ok(())
}

/// Pós-entrega: `indicacao_dias` depois da entrega, pedir a avaliação e uma indicação. Some quando
/// a avaliação é registrada ou o pedido de indicação é anotado.
pub(super) async fn pos_entrega(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    let h = g.hoje;
    let ate = h - Duration::days(g.cfg.indicacao_dias.max(0));
    let itens = LeiturasDaVarredura::entregues_sem_pos_venda(tx, ate).await?;
    for (id, descricao, entregue, op, emp, nome) in itens {
        g.criar(
            tx,
            NovaTarefa {
                tipo: "pedir_indicacao".into(),
                titulo: format!("Pedir avaliação — {}", nome_curto(&nome)),
                descricao: Some(format!(
                    "Entregue em {}. Pergunte a nota de 0 a 10 e se conhece outra empresa que precise do serviço; registre na Carteira.",
                    data_br(entregue)
                )),
                data: (entregue + Duration::days(g.cfg.indicacao_dias.max(0))).max(h),
                origem_tipo: "carteira".into(),
                origem_id: Some(id),
                empresa_id: Some(emp),
                oportunidade_id: Some(op),
                contexto: Some(json!({ "servico": descricao })),
                chave_unica: Some(format!("pos_entrega:{id}")),
                ..Default::default()
            },
        )
        .await?;
    }
    Ok(())
}

/// Serviços relacionados: `relacionado_dias` depois da entrega, oferecer o que o catálogo liga ao
/// serviço comprado e que o cliente ainda não tem (uma tarefa por cliente e serviço).
pub(super) async fn relacionados(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    let h = g.hoje;
    let ate = h - Duration::days(g.cfg.relacionado_dias.max(0));
    let ofertas = LeiturasDaVarredura::ofertas_da_carteira(tx, ate).await?;
    for (emp, nome, servico_id, servico, porque) in ofertas {
        g.criar(
            tx,
            NovaTarefa {
                tipo: "proximo_servico".into(),
                titulo: format!("Oferecer {} — {}", curto(&servico, 30), nome_curto(&nome)),
                descricao: Some(format!(
                    "Comprou {porque}; {servico} costuma vir junto. Se fizer sentido, crie a oportunidade pela Carteira."
                )),
                data: h,
                origem_tipo: "servico".into(),
                origem_id: Some(servico_id),
                empresa_id: Some(emp),
                contexto: Some(json!({ "servicos": servico })),
                chave_unica: Some(format!("relacionado:{emp}:{servico_id}")),
                ..Default::default()
            },
        )
        .await?;
    }
    Ok(())
}

/// Indicação que virou venda: agradecer o parceiro (com a mensagem pronta).
pub(super) async fn agradecer_parceiros(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    let h = g.hoje;
    for (op, codigo, emp, parceiro, nome, valor) in
        LeiturasDaVarredura::indicacoes_ganhas(tx).await?
    {
        g.criar(
            tx,
            NovaTarefa {
                tipo: "agradecer_parceiro".into(),
                titulo: format!("Agradecer indicação — {}", nome_curto(&nome)),
                descricao: Some(format!(
                    "A indicação virou venda ({codigo}) de R$ {}. Agradeça e, se houver comissão combinada, acerte (Parceiros).",
                    eng_plataforma::dinheiro::valor(valor)
                )),
                data: h,
                origem_tipo: "parceiro".into(),
                origem_id: Some(parceiro),
                empresa_id: Some(emp),
                oportunidade_id: Some(op),
                chave_unica: Some(format!("agradecer:{op}")),
                ..Default::default()
            },
        )
        .await?;
    }
    Ok(())
}
