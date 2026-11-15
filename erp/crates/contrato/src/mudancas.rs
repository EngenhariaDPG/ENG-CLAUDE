//! As mudanças do contrato ativo, cada uma numa transação: registra a alteração no histórico, mexe
//! nas parcelas previstas, grava o contrato novo e audita. As regras de cada pedido estão em
//! [`crate::alteracao`]; as das parcelas, em [`crate::parcelas`].
//!
//! | Mudança | O que acontece com as parcelas previstas |
//! | --- | --- |
//! | aditivo de valor | as do período a partir do mês de "a partir de" ficam com o valor novo |
//! | aditivo de valor a mais | uma parcela nova ("Aditivo nº N") |
//! | aditivo de prazo | fim mais tarde: as do período que faltam; mais cedo: as que sobram são canceladas |
//! | reajuste | as do período a partir da data-base sobem (ou descem) o %; a data-base anda um ano |
//! | renovação | as do período novo, pelo valor (reajustado, se pedir) |
//! | encerrar / cancelar | ver [`crate::parcelas::ao_terminar`] |

use crate::alteracao::{self, Acao, Aditivo, Encerramento, Reajuste, Renovacao, TipoAlteracao};
use crate::modelo::{self, DadosContrato, StatusContrato, TipoContrato};
use crate::parcelas::{self, Destino, NovaParcela, Parcela};
use crate::repositorio::{Alteracoes, Contratos, NovaAlteracao, Parcelas};
use crate::servico::{self, ContratoCompleto};
use chrono::NaiveDate;
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::Resultado;
use eng_plataforma::tempo::data_br;
use eng_plataforma::Tx;
use eng_sistema::db::{hoje, Db};
use rust_decimal::Decimal;

/// O pedido como JSON para o histórico (os pedidos são structs simples: sempre viram JSON).
fn json<T: serde::Serialize>(v: &T) -> serde_json::Value {
    serde_json::to_value(v).unwrap_or_default()
}

/// 4.68 → "4,68".
fn pct(p: Decimal) -> String {
    p.normalize().to_string().replace('.', ",")
}

/// Trava o contrato ativo: devolve a transação, os dados de agora e as parcelas.
async fn abrir(db: &Db, id: i64) -> Resultado<(Tx<'static>, DadosContrato, Vec<Parcela>)> {
    let mut tx = db.begin().await?;
    let l = Contratos::travar(&mut tx, id).await?;
    alteracao::permite(l.status()?, Acao::Alterar)?;
    let d = l.dados()?;
    let lista = Parcelas::listar_tx(&mut tx, id).await?;
    Ok((tx, d, lista))
}

/// Grava o contrato novo, audita e devolve o completo.
async fn fechar(
    db: &Db,
    mut tx: Tx<'_>,
    id: i64,
    acao: &str,
    antes: &DadosContrato,
    depois: &DadosContrato,
) -> Resultado<ContratoCompleto> {
    Contratos::atualizar(&mut tx, id, depois).await?;
    auditar(&mut tx, "contrato", id, acao, Some(antes), Some(depois)).await?;
    tx.commit().await?;
    servico::ver(db, id).await
}

/// Gera as parcelas do período que faltam até o fim (depois da última que existe).
async fn completar_periodo(
    tx: &mut Tx<'_>,
    id: i64,
    d: &DadosContrato,
    lista: &[Parcela],
    origem: &str,
    alteracao_id: i64,
) -> Resultado<()> {
    let novas = parcelas::do_periodo_ate_o_fim(d, parcelas::ultima_competencia(lista));
    for p in &novas {
        Parcelas::inserir(tx, id, p, origem, Some(alteracao_id)).await?;
    }
    Ok(())
}

/// Registra um aditivo: valor do período, valor a mais, fim e escopo (ver a tabela no topo).
pub async fn aditivo(db: &Db, id: i64, pedido: Aditivo) -> Resultado<ContratoCompleto> {
    let (mut tx, antes, lista) = abrir(db, id).await?;
    let a = alteracao::conferir_aditivo(pedido, &antes, hoje())?;
    let depois = modelo::conferir(alteracao::com_aditivo(&antes, &a))?;
    let a_partir = a.a_partir_de.unwrap_or_else(hoje);
    let (alt, numero) = Alteracoes::inserir(
        &mut tx,
        id,
        NovaAlteracao {
            tipo: TipoAlteracao::Aditivo,
            data: a.data.unwrap_or_else(hoje),
            a_partir_de: a_partir,
            descricao: &a.descricao,
            dados: json(&a),
            antes: &antes,
            depois: &depois,
        },
    )
    .await?;
    if let Some(v) = a.novo_valor_periodo {
        for p in parcelas::do_periodo_desde(&lista, a_partir) {
            Parcelas::mudar_valor(&mut tx, p.id, v).await?;
        }
    }
    if a.novo_fim.is_some() && depois.tipo == TipoContrato::Recorrente {
        if let (Some(i), Some(f)) = (depois.inicio, depois.fim) {
            let grade = parcelas::competencias(i, f, depois.periodicidade_meses);
            for p in parcelas::fora_da_vigencia(&lista, &grade) {
                Parcelas::cancelar(&mut tx, p).await?;
            }
        }
        completar_periodo(&mut tx, id, &depois, &lista, "aditivo", alt).await?;
    }
    if let Some(v) = a.valor_adicional {
        let extra = NovaParcela {
            descricao: format!("Aditivo nº {numero} — {}", depois.titulo),
            competencia: None,
            vencimento: a.vencimento_adicional,
            valor: v,
        };
        Parcelas::inserir(&mut tx, id, &extra, "aditivo", Some(alt)).await?;
    }
    fechar(db, tx, id, "aditivo", &antes, &depois).await
}

/// Aplica o reajuste pelo índice: o valor do período e as parcelas previstas a partir da data-base
/// mudam o %; a próxima data-base fica um ano depois.
pub async fn reajustar(db: &Db, id: i64, pedido: Reajuste) -> Resultado<ContratoCompleto> {
    let (mut tx, antes, lista) = abrir(db, id).await?;
    let r = alteracao::conferir_reajuste(pedido, &antes, hoje())?;
    let desde = r.a_partir_de.unwrap_or_else(hoje);
    let indice = r.indice.unwrap_or(antes.indice_reajuste);
    let mut depois = antes.clone();
    depois.valor_periodo = antes
        .valor_periodo
        .map(|v| parcelas::reajustar(v, r.percentual));
    depois.proximo_reajuste = parcelas::somar_meses(desde, 12);
    let descricao = format!(
        "Reajuste de {}% pelo {} a partir de {}",
        pct(r.percentual),
        indice.rotulo(),
        data_br(desde)
    );
    Alteracoes::inserir(
        &mut tx,
        id,
        NovaAlteracao {
            tipo: TipoAlteracao::Reajuste,
            data: hoje(),
            a_partir_de: desde,
            descricao: &descricao,
            dados: json(&r),
            antes: &antes,
            depois: &depois,
        },
    )
    .await?;
    for p in parcelas::do_periodo_desde(&lista, desde) {
        Parcelas::mudar_valor(&mut tx, p.id, parcelas::reajustar(p.valor, r.percentual)).await?;
    }
    fechar(db, tx, id, "reajustar", &antes, &depois).await
}

/// Renova: o fim anda (12 meses, se não disser), as parcelas do período novo são geradas e, com
/// reajuste junto, saem pelo valor reajustado (a data-base passa a ser o começo do período novo + 1 ano).
pub async fn renovar(db: &Db, id: i64, pedido: Renovacao) -> Resultado<ContratoCompleto> {
    let (mut tx, antes, lista) = abrir(db, id).await?;
    let r = alteracao::conferir_renovacao(pedido, &antes)?;
    let comeco = antes.fim.and_then(|f| f.succ_opt()).unwrap_or_else(hoje);
    let mut depois = antes.clone();
    depois.fim = r.novo_fim;
    let mut descricao = format!(
        "Renovação até {}",
        r.novo_fim.map(data_br).unwrap_or_default()
    );
    if let Some(p) = r.reajuste {
        depois.valor_periodo = antes.valor_periodo.map(|v| parcelas::reajustar(v, p));
        depois.proximo_reajuste = parcelas::somar_meses(comeco, 12);
        descricao.push_str(&format!(" com reajuste de {}%", pct(p)));
    }
    let (alt, _) = Alteracoes::inserir(
        &mut tx,
        id,
        NovaAlteracao {
            tipo: TipoAlteracao::Renovacao,
            data: hoje(),
            a_partir_de: comeco,
            descricao: &descricao,
            dados: json(&r),
            antes: &antes,
            depois: &depois,
        },
    )
    .await?;
    completar_periodo(&mut tx, id, &depois, &lista, "renovacao", alt).await?;
    fechar(db, tx, id, "renovar", &antes, &depois).await
}

/// Encerra ou cancela o contrato ativo, com o motivo; as parcelas previstas seguem
/// [`parcelas::ao_terminar`].
pub async fn terminar(db: &Db, id: i64, pedido: Encerramento) -> Resultado<ContratoCompleto> {
    let mut tx = db.begin().await?;
    let l = Contratos::travar(&mut tx, id).await?;
    alteracao::permite(l.status()?, Acao::Terminar)?;
    let e = alteracao::conferir_encerramento(pedido, hoje())?;
    let em: NaiveDate = e.em.unwrap_or_else(hoje);
    let cancelado = e.status == StatusContrato::Cancelado;
    let lista = Parcelas::listar_tx(&mut tx, id).await?;
    for (p, destino) in parcelas::ao_terminar(&lista, cancelado, em) {
        match destino {
            Destino::Cancelar => Parcelas::cancelar(&mut tx, p).await?,
            Destino::Vencer(d) => Parcelas::vencer(&mut tx, p, d).await?,
        }
    }
    Contratos::terminar(&mut tx, id, &e).await?;
    let acao = if cancelado { "cancelar" } else { "encerrar" };
    auditar::<(), _>(&mut tx, "contrato", id, acao, None, Some(&e)).await?;
    tx.commit().await?;
    servico::ver(db, id).await
}
