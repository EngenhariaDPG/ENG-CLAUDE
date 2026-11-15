//! Tarefas do comercial: follow-up e validade das propostas, próximo serviço, próxima atividade marcada e cliente que procurou.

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

/// Follow-up de propostas enviadas (D+3, D+7, D+15)
pub(super) async fn followup_propostas(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    let h = g.hoje;
    let cfg = g.cfg;
    let props = LeiturasDaVarredura::propostas_enviadas(tx).await?;
    for (pid, cod, enviada, op, emp, nome, total) in props {
        let base = enviada.date();
        let passos: Vec<(i64, NaiveDate)> = cfg
            .followup_dias
            .iter()
            .map(|n| (*n, base + Duration::days(*n)))
            .collect();
        // passos já vencidos: só o mais recente (não inunda a agenda com atrasos antigos)
        let ultimo_passado = passos.iter().filter(|(_, d)| *d < h).map(|(n, _)| *n).max();
        for (i, (n, d)) in passos.iter().enumerate() {
            if *d < h && Some(*n) != ultimo_passado {
                continue;
            }
            g.criar(
                tx,
                NovaTarefa {
                    tipo: "followup_proposta".into(),
                    titulo: format!("{}º follow-up {cod} — {}", i + 1, nome_curto(&nome)),
                    descricao: Some(format!(
                        "Proposta de R$ {} enviada em {}. Pergunte se ficou alguma dúvida e qual a previsão de decisão.",
                        eng_plataforma::dinheiro::valor(total),
                        data_br(base)
                    )),
                    data: *d,
                    origem_tipo: "proposta".into(),
                    origem_id: Some(pid),
                    empresa_id: Some(emp),
                    oportunidade_id: Some(op),
                    chave_unica: Some(format!("followup:{pid}:{n}")),
                    ..Default::default()
                },
            )
            .await?;
        }
    }
    Ok(())
}

/// Propostas que venceram nos últimos 30 dias com a oportunidade ainda aberta
pub(super) async fn propostas_vencidas(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    let h = g.hoje;
    let vencidas = LeiturasDaVarredura::propostas_expiradas(tx).await?;
    for (pid, cod, op, emp, nome, validade) in vencidas {
        g.criar(
            tx,
            NovaTarefa {
                tipo: "proposta_vencida".into(),
                titulo: format!("{cod} venceu — {}", nome_curto(&nome)),
                descricao: Some(format!(
                    "Validade terminou{}. Faça uma revisão com nova validade ou marque a oportunidade como perdida (com o motivo).",
                    validade.map(|v| format!(" em {}", data_br(v))).unwrap_or_default()
                )),
                data: h,
                origem_tipo: "proposta".into(),
                origem_id: Some(pid),
                empresa_id: Some(emp),
                oportunidade_id: Some(op),
                chave_unica: Some(format!("proposta_vencida:{pid}")),
                ..Default::default()
            },
        )
        .await?;
    }
    Ok(())
}

/// Próxima atividade marcada na oportunidade
pub(super) async fn proxima_atividade(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    let h = g.hoje;
    let ops = LeiturasDaVarredura::proximas_atividades(tx, h + Duration::days(7)).await?;
    for (id, cod, titulo, emp, d) in ops {
        g.criar(
            tx,
            NovaTarefa {
                tipo: "proxima_atividade".into(),
                titulo: format!("Próximo passo {cod}: {}", curto(&titulo, 40)),
                data: d,
                origem_tipo: "oportunidade".into(),
                origem_id: Some(id),
                empresa_id: Some(emp),
                oportunidade_id: Some(id),
                contexto: Some(json!({ "data": d })),
                chave_unica: Some(format!("op_atividade:{id}:{d}")),
                ..Default::default()
            },
        )
        .await?;
    }
    Ok(())
}

/// Cliente procurou (caso a oportunidade tenha vindo por importação/CLI)
pub(super) async fn cliente_procurou(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    let h = g.hoje;
    let procura = LeiturasDaVarredura::procuras_recentes(tx).await?;
    for (id, cod, titulo, emp) in procura {
        g.criar(
            tx,
            NovaTarefa {
                tipo: "responder_procura".into(),
                titulo: format!("Responder {cod} (até 2 h): {}", curto(&titulo, 36)),
                data: h,
                prioridade: 1,
                origem_tipo: "oportunidade".into(),
                origem_id: Some(id),
                empresa_id: Some(emp),
                oportunidade_id: Some(id),
                chave_unica: Some(format!("responder_procura:{id}")),
                ..Default::default()
            },
        )
        .await?;
    }
    Ok(())
}

/// Checklist de início (ADR 0034): enquanto houver passo aberto na proposta aceita, uma tarefa
/// lembra o que falta, com a mensagem para pedir ao cliente o que depende dele.
pub(super) async fn inicio_das_vendas(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    let pendentes = LeiturasDaVarredura::inicios_pendentes(tx).await?;
    for (pid, cod, op, emp, nome, aceite, passos, para_cliente) in pendentes {
        g.criar(
            tx,
            NovaTarefa {
                tipo: "inicio_venda".into(),
                titulo: format!("Preparar o início {cod} — {}", nome_curto(&nome)),
                descricao: Some(format!(
                    "Aceita em {}. Quando foi criada, faltava:\n{passos}\nMarque cada passo no quadro \"Para começar\" da proposta; a tarefa fecha sozinha quando tudo estiver feito.",
                    data_br(aceite)
                )),
                data: aceite + Duration::days(1),
                prioridade: 1,
                origem_tipo: "proposta".into(),
                origem_id: Some(pid),
                empresa_id: Some(emp),
                oportunidade_id: Some(op),
                contexto: Some(
                    serde_json::json!({ "pendencias": para_cliente.unwrap_or_default() }),
                ),
                chave_unica: Some(format!("inicio:{pid}")),
                ..Default::default()
            },
        )
        .await?;
    }
    Ok(())
}
