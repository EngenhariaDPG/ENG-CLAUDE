//! Agenda: tarefas que o Eng marca para o engenheiro.
//!
//! Premissa: nada cai no chão. O que o software não faz sozinho vira tarefa
//! com data. As tarefas automáticas nascem da varredura diária (no Eng Servidor),
//! que é idempotente (`chave_unica`) e fecha sozinha as que já foram resolvidas.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | a tarefa, os tipos, o resumo do dia e o evento [`TarefaConcluida`] |
//! | repositório | [`repositorio`] | o SQL das tarefas ([`Tarefas`]) e as leituras de apoio ([`ApoioAgenda`]) |
//! | serviço | este arquivo | planejar, criar, editar, concluir, adiar, descartar, listar, hoje |

pub mod modelo;
pub mod repositorio;

pub use modelo::{
    hoje, resumo_das_tarefas, rotulo_tipo, separar, AgendaHoje, DadosTarefa, EstadoTarefa,
    FiltroTarefa, NovaTarefa, Tarefa, TarefaConcluida, TIPOS,
};
pub use repositorio::{ApoioAgenda, Tarefas};

use crate::calendario::Calendario;
use chrono::{Duration, NaiveDate};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::{evento, Repositorio};
use eng_sistema::db::{auditar, auditar_acao, obrigatorio, opcional, Db, Tx};
use serde_json::json;

/// Escolhe o dia: nunca no passado, sempre dia útil e, para tarefas não urgentes,
/// respeitando o limite diário (empurra para o próximo dia útil com vaga).
pub async fn planejar(
    tx: &mut Tx<'_>,
    cal: &Calendario,
    data: NaiveDate,
    prioridade: i16,
    limite: u32,
) -> Resultado<NaiveDate> {
    let mut d = cal.proximo_util(data.max(hoje()));
    if prioridade <= 1 || limite == 0 {
        return Ok(d);
    }
    for _ in 0..60 {
        if Tarefas::automaticas_no_dia(tx, d).await? < limite as i64 {
            return Ok(d);
        }
        d = cal.somar_uteis(d, 1);
    }
    Ok(d)
}

/// Cria a tarefa dentro de uma transação (sem planejamento: usa a data pedida,
/// ajustada para hoje se estiver no passado). Devolve `None` se a chave já existia.
pub async fn criar_tx(tx: &mut Tx<'_>, t: NovaTarefa) -> Resultado<Option<i64>> {
    let data = t.data.max(hoje());
    inserir(tx, &t, data).await
}

/// Grava a tarefa na data já planejada (devolve `None` se a `chave_unica` já existia).
pub async fn inserir(tx: &mut Tx<'_>, t: &NovaTarefa, data: NaiveDate) -> Resultado<Option<i64>> {
    Tarefas::inserir(tx, t, data).await
}

/// Já existe tarefa com essa `chave_unica` (pendente ou não)?
pub async fn existe_chave(tx: &mut Tx<'_>, chave: &str) -> Resultado<bool> {
    Tarefas::existe_chave(tx, chave).await
}

/// A tarefa `id`.
pub async fn buscar(db: &Db, id: i64) -> Resultado<Tarefa> {
    Tarefas::buscar(db, id).await
}

/// Tarefa criada pelo engenheiro (ligada à empresa da oportunidade, se houver).
pub async fn criar(db: &Db, d: DadosTarefa) -> Resultado<Tarefa> {
    let titulo = obrigatorio("titulo", "Título", &d.titulo)?;
    let p = d.prioridade()?;
    let mut empresa_id = d.empresa_id;
    if let Some(o) = d.oportunidade_id {
        let e = ApoioAgenda::empresa_da_oportunidade(db, o)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Oportunidade".into()))?;
        empresa_id = Some(e);
    }
    let mut tx = db.begin().await?;
    let nova = NovaTarefa {
        titulo,
        descricao: opcional(&d.descricao),
        prioridade: p,
        empresa_id,
        oportunidade_id: d.oportunidade_id,
        criado_por: "engenheiro".into(),
        ..Default::default()
    };
    let id = inserir(&mut tx, &nova, d.data.unwrap_or_else(hoje))
        .await?
        .unwrap_or_default();
    auditar_acao(&mut tx, "tarefa", id, "criar").await?;
    tx.commit().await?;
    buscar(db, id).await
}

/// Edita título, descrição e, se vierem, data e prioridade.
pub async fn editar(db: &Db, id: i64, d: DadosTarefa) -> Resultado<Tarefa> {
    let antes = buscar(db, id).await?;
    let titulo = obrigatorio("titulo", "Título", &d.titulo)?;
    let descricao = opcional(&d.descricao);
    let mut tx = db.begin().await?;
    let prioridade = d.prioridade.map(|p| p.clamp(1, 3));
    Tarefas::atualizar(
        &mut tx,
        id,
        &titulo,
        descricao.as_deref(),
        d.data,
        prioridade,
    )
    .await?;
    auditar(&mut tx, "tarefa", id, "editar", Some(&antes), None::<&()>).await?;
    tx.commit().await?;
    buscar(db, id).await
}

/// Conclui a tarefa e avisa [`TarefaConcluida`]: o CRM registra a atividade na história da
/// empresa e, se for de uma obrigação, a ocorrência fica feita.
pub async fn concluir(db: &Db, id: i64, resultado: Option<String>) -> Resultado<Tarefa> {
    let t = buscar(db, id).await?;
    t.exigir_pendente()?;
    let resultado = opcional(&resultado);
    let mut tx = db.begin().await?;
    Tarefas::fechar(
        &mut tx,
        id,
        EstadoTarefa::Concluida.as_str(),
        resultado.as_deref(),
    )
    .await?;
    let e = TarefaConcluida {
        tarefa_id: id,
        tipo: t.tipo.clone(),
        origem_id: t.origem_id,
        empresa_id: t.empresa_id,
        oportunidade_id: t.oportunidade_id,
        descricao: format!(
            "{}{}",
            t.titulo,
            resultado
                .as_deref()
                .map(|r| format!(" — {r}"))
                .unwrap_or_default()
        ),
    };
    evento::avisar(&mut tx, &e).await?;
    auditar_acao(&mut tx, "tarefa", id, "concluir").await?;
    tx.commit().await?;
    buscar(db, id).await
}

/// Adia para a data pedida (ou o próximo dia útil).
pub async fn adiar(db: &Db, id: i64, para: Option<NaiveDate>) -> Resultado<Tarefa> {
    let t = buscar(db, id).await?;
    t.exigir_pendente()?;
    let cal = Calendario::carregar(db).await?;
    let nova = match para {
        Some(d) if d <= hoje() => return Err(Erro::validacao("data", "Adie para uma data futura")),
        Some(d) => d,
        None => cal.somar_uteis(t.data.max(hoje()), 1),
    };
    let mut tx = db.begin().await?;
    Tarefas::adiar(&mut tx, id, nova).await?;
    auditar(
        &mut tx,
        "tarefa",
        id,
        "adiar",
        Some(&json!({ "data": t.data })),
        Some(&json!({ "data": nova })),
    )
    .await?;
    tx.commit().await?;
    buscar(db, id).await
}

/// Descarta a tarefa (com o motivo); ela fica no histórico.
pub async fn descartar(db: &Db, id: i64, motivo: Option<String>) -> Resultado<Tarefa> {
    let t = buscar(db, id).await?;
    t.exigir_pendente()?;
    let motivo = opcional(&motivo);
    let mut tx = db.begin().await?;
    Tarefas::fechar(
        &mut tx,
        id,
        EstadoTarefa::Descartada.as_str(),
        motivo.as_deref(),
    )
    .await?;
    auditar_acao(&mut tx, "tarefa", id, "descartar").await?;
    tx.commit().await?;
    buscar(db, id).await
}

/// Descarta as tarefas pendentes que nasceram de um registro que deixou de existir (OS excluída,
/// por exemplo), dentro da transação de quem o excluiu.
pub async fn descartar_da_origem(
    tx: &mut Tx<'_>,
    origem_tipo: &str,
    origem_id: i64,
    motivo: &str,
) -> Resultado<u64> {
    Tarefas::descartar_da_origem(tx, origem_tipo, origem_id, motivo).await
}

/// Conclui as tarefas pendentes de um registro que foi resolvido por outro caminho (obrigação
/// marcada como feita, por exemplo), dentro da transação de quem o resolveu. Não avisa
/// [`TarefaConcluida`]: quem resolveu já registrou o que precisava.
pub async fn concluir_da_origem(
    tx: &mut Tx<'_>,
    origem_tipo: &str,
    origem_id: i64,
    resultado: &str,
) -> Resultado<u64> {
    Tarefas::concluir_da_origem(tx, origem_tipo, origem_id, resultado).await
}

/// Conclui as tarefas pendentes da lista (a varredura viu que a causa foi resolvida), com o
/// resultado; devolve quantas. Não avisa [`TarefaConcluida`] e audita como "resolver" (não como
/// "concluir"): ninguém concluiu à mão, então os fluxos de "tarefa concluída" não disparam.
pub async fn concluir_varias(db: &Db, ids: &[i64], resultado: &str) -> Resultado<u64> {
    if ids.is_empty() {
        return Ok(0);
    }
    let mut tx = db.begin().await?;
    let n = Tarefas::concluir_varias(&mut tx, ids, resultado).await?;
    for id in ids {
        auditar(
            &mut tx,
            "tarefa",
            *id,
            "resolver",
            None::<&()>,
            Some(&json!({ "resultado": resultado })),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(n)
}

/// Os modelos de mensagem das tarefas que o engenheiro personalizou (tipo, assunto, texto).
pub async fn modelos_de_tarefa(db: &Db) -> Resultado<Vec<(String, Option<String>, String)>> {
    Tarefas::modelos(db).await
}

/// Grava o modelo de mensagem personalizado do tipo de tarefa.
pub async fn modelo_de_tarefa_gravar(
    db: &Db,
    tipo: &str,
    assunto: Option<String>,
    texto: &str,
) -> Resultado<()> {
    Tarefas::gravar_modelo(db, tipo, assunto, texto).await
}

/// Volta ao modelo padrão do tipo de tarefa (a personalização sai).
pub async fn modelo_de_tarefa_restaurar(db: &Db, tipo: &str) -> Resultado<()> {
    Tarefas::restaurar_modelo(db, tipo).await
}

/// A lista de tarefas com filtro.
pub async fn listar(db: &Db, f: FiltroTarefa) -> Resultado<Vec<Tarefa>> {
    Tarefas::listar(db, &f).await
}

/// O que fazer hoje: atrasadas, de hoje e dos próximos 7 dias + resumo.
pub async fn agenda_hoje(db: &Db) -> Resultado<AgendaHoje> {
    let h = hoje();
    let cal = Calendario::carregar(db).await?;
    let pendentes = Tarefas::pendentes_ate(db, h + Duration::days(7)).await?;
    let concluidas_hoje = Tarefas::concluidas_hoje(db).await?;
    let (atrasadas, de_hoje, proximas) = separar(pendentes, h);
    let mut resumo = vec![resumo_das_tarefas(&atrasadas, &de_hoje)];
    let aprovados = ApoioAgenda::leads_aprovados(db).await?;
    if aprovados > 0 {
        resumo.push(format!(
            "{aprovados} lead(s) com mensagens aprovadas esperando o primeiro contato."
        ));
    }
    if !cal.util(h) {
        resumo.push(
            "Hoje não é dia útil: as tarefas automáticas foram para o próximo dia útil.".into(),
        );
    }
    Ok(AgendaHoje {
        hoje: h,
        dia_util: cal.util(h),
        atrasadas,
        de_hoje,
        proximas,
        concluidas_hoje,
        resumo,
    })
}
