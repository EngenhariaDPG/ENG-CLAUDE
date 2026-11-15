//! Tarefas da prospecção: primeiro contato dos leads aprovados, os toques da cadência para quem não
//! respondeu e pilotos vencidos.

use super::repositorio::LeiturasDaVarredura;
use super::{semana, Gerador};
use crate::agenda::NovaTarefa;
use crate::db::Tx;
use crate::erro::Resultado;
use eng_plataforma::tempo::data_br;

/// Leads com mensagens aprovadas: primeiro contato (uma tarefa por campanha por semana)
pub(super) async fn primeiro_contato(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    let h = g.hoje;
    let camp = LeiturasDaVarredura::campanhas_com_aprovados(tx).await?;
    for (id, cod, nome, n) in camp {
        g.criar(
            tx,
            NovaTarefa {
                tipo: "primeiro_contato".into(),
                titulo: format!("Primeiro contato: {n} lead(s) de {cod}"),
                descricao: Some(format!("Campanha {nome}. Abra a campanha, envie as mensagens e registre o resultado de cada contato.")),
                data: h,
                origem_tipo: "campanha".into(),
                origem_id: Some(id),
                chave_unica: Some(format!("contato_campanha:{id}:{}", semana(h))),
                ..Default::default()
            },
        )
        .await?;
    }
    Ok(())
}

/// Cadência (ADR 0035): para o lead contatado que não respondeu, o toque do dia da campanha
/// (WhatsApp, ligação ou e-mail). Um lead atrasado recebe só o toque mais recente; a tarefa do
/// toque anterior fecha sozinha quando a do seguinte nasce, e todas fecham quando o lead responde.
pub(super) async fn followup_leads(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    use eng_prospeccao::campanha::cadencia::{tipo_da_tarefa, toque_de_hoje};
    use eng_prospeccao::campanha::Canal;
    let h = g.hoje;
    for (id, nome, camp, quando, cadencia) in LeiturasDaVarredura::leads_sem_resposta(tx).await? {
        let Some((n, passo, data)) = toque_de_hoje(&cadencia.0, quando.date(), h) else {
            continue;
        };
        let nome = crate::cnpj::nome_curto(&nome);
        let (titulo, como) = match passo.canal {
            Canal::Ligacao => (
                format!("Ligar para {nome} ({n}º toque)"),
                "O roteiro (abertura, perguntas, objeções) já está pronto; registre o resultado em um clique.",
            ),
            Canal::Whatsapp => (
                format!("WhatsApp para {nome} ({n}º toque)"),
                "Uma mensagem curta, a mesma conversa do primeiro contato; o texto já vem pronto.",
            ),
            _ => (
                format!("E-mail para {nome} ({n}º toque)"),
                "Um lembrete curto na mesma conversa costuma dobrar as respostas; o texto já vem pronto.",
            ),
        };
        g.criar(
            tx,
            NovaTarefa {
                tipo: tipo_da_tarefa(passo.canal).into(),
                titulo,
                descricao: Some(format!(
                    "Sem resposta desde o primeiro contato em {}{}. {como}",
                    data_br(quando.date()),
                    camp.map(|c| format!(" (campanha {c})")).unwrap_or_default()
                )),
                data: data.max(h),
                origem_tipo: "lead".into(),
                origem_id: Some(id),
                lead_id: Some(id),
                contexto: Some(serde_json::json!({ "canal": passo.canal.as_str(), "toque": n })),
                chave_unica: Some(format!("cadencia:{id}:{n}")),
                ..Default::default()
            },
        )
        .await?;
    }
    Ok(())
}

/// Pilotos com prazo vencido: decidir
pub(super) async fn decidir_pilotos(g: &mut Gerador<'_>, tx: &mut Tx<'_>) -> Resultado<()> {
    let h = g.hoje;
    let pil = LeiturasDaVarredura::pilotos_no_prazo(tx).await?;
    for (id, cod, nome) in pil {
        g.criar(
            tx,
            NovaTarefa {
                tipo: "decidir_piloto".into(),
                titulo: format!("Decidir o piloto {cod}"),
                descricao: Some(format!(
                    "{nome}. O prazo terminou; veja o placar na tela da campanha."
                )),
                data: h,
                prioridade: 1,
                origem_tipo: "campanha".into(),
                origem_id: Some(id),
                chave_unica: Some(format!("piloto:{id}")),
                ..Default::default()
            },
        )
        .await?;
    }
    Ok(())
}
