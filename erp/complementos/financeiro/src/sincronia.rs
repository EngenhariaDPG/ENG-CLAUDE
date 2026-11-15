//! O que vem de fora dos títulos lançados à mão (ADR 0041, item 4):
//!
//! - [`sincronizar`]: as origens que o ERP manda cobrar (parcelas e OS a faturar) viram títulos a
//!   receber pela chave; os de origem cancelada são cancelados; o que já tem baixa não muda;
//! - [`situacao_origens`]: o ERP pergunta o que já foi recebido;
//! - [`gerar_recorrencias`]: as despesas fixas viram títulos a pagar até 30 dias à frente.
//!
//! Tudo é idempotente: rodar de novo não duplica nada.

use crate::fluxo;
use crate::modelo::{self, DadosTitulo, Motivo, TipoTitulo};
use crate::repositorio::cadastros::Cadastros;
use crate::repositorio::titulos::{Titulo, Titulos};
use chrono::NaiveDate;
use eng_erp_complemento::origem::{
    FinanceiroProjeto, Origem, ResultadoSincronizacao, Sincronizacao, SituacaoOrigem,
    TituloDoProjeto,
};
use eng_plataforma::banco::{auditar, proximo_codigo, Db, Tx};
use eng_plataforma::erro::Resultado;
use rust_decimal::Decimal;

/// O título a receber de uma origem do ERP.
fn titulo_da_origem(o: &Origem, categoria: Option<i64>) -> DadosTitulo {
    DadosTitulo {
        tipo: TipoTitulo::Receber,
        pessoa: o.cliente.nome.clone(),
        pessoa_documento: o.cliente.documento.clone(),
        descricao: o.descricao.chars().take(250).collect(),
        categoria_id: categoria,
        // o mês do serviço quando o ERP manda (0.7); senão, o do vencimento
        competencia: Some(modelo::mes(o.competencia.unwrap_or(o.vencimento))),
        vencimento: Some(o.vencimento),
        valor: modelo::dinheiro(o.valor),
        retencoes: modelo::dinheiro(o.valor * o.retencoes_percentual / Decimal::ONE_HUNDRED),
        ..Default::default()
    }
}

/// Mudou o que vem do ERP (valor, vencimento, competência, descrição, retenções, cliente)?
fn mudou(t: &Titulo, d: &DadosTitulo) -> bool {
    t.valor != d.valor
        || t.retencoes != d.retencoes
        || Some(t.vencimento) != d.vencimento
        || Some(t.competencia) != d.competencia
        || t.descricao != d.descricao
        || t.pessoa != d.pessoa
}

/// Cria ou acerta o título de uma origem. Devolve (criou, acertou).
async fn uma_origem(
    tx: &mut Tx<'_>,
    o: &Origem,
    categoria: Option<i64>,
) -> Resultado<(bool, bool)> {
    let novo = titulo_da_origem(o, categoria);
    let novo = match modelo::conferir_titulo(novo) {
        Ok(d) => d,
        Err(e) => {
            tracing::warn!("origem {} ignorada: {e}", o.chave);
            return Ok((false, false));
        }
    };
    match Titulos::da_origem(tx, &o.chave).await? {
        None => {
            let codigo = proximo_codigo(tx, "REC").await?;
            let id =
                Titulos::criar(tx, &codigo, Some((&o.chave, Some(&o.referencia))), &novo).await?;
            auditar::<(), _>(tx, "titulo", id, "criar", None, Some(&o)).await?;
            Ok((true, false))
        }
        // o que já tem baixa ou foi cancelado fica como está
        Some(t) if t.status == "aberto" && mudou(&t, &novo) => {
            let antes = t.dados()?;
            let d = DadosTitulo {
                categoria_id: t.categoria_id,
                documento_fiscal: t.documento_fiscal.clone(),
                observacoes: t.observacoes.clone(),
                ..novo
            };
            Titulos::atualizar(tx, t.id, &d).await?;
            auditar(tx, "titulo", t.id, "sincronizar", Some(&antes), Some(&d)).await?;
            Ok((false, true))
        }
        Some(_) => Ok((false, false)),
    }
}

/// Recebe as origens do ERP: cria ou acerta os títulos e cancela os de origem cancelada (só os
/// abertos, sem baixa). Gera também as despesas fixas.
pub async fn sincronizar(
    db: &Db,
    s: Sincronizacao,
    hoje: NaiveDate,
) -> Resultado<ResultadoSincronizacao> {
    let mut r = ResultadoSincronizacao::default();
    let mut tx = db.begin().await?;
    let categoria = Cadastros::categoria_servicos(&mut tx).await?;
    for o in &s.origens {
        let (criou, acertou) = uma_origem(&mut tx, o, categoria).await?;
        r.criados += usize::from(criou);
        r.atualizados += usize::from(acertou);
    }
    let motivo = Motivo {
        motivo: "Cancelado no Eng ERP".into(),
        em: Some(hoje),
    };
    for chave in &s.canceladas {
        if let Some(t) = Titulos::da_origem(&mut tx, chave).await? {
            if t.status == "aberto" {
                Titulos::cancelar(&mut tx, t.id, &motivo).await?;
                auditar::<(), _>(&mut tx, "titulo", t.id, "cancelar", None, Some(&motivo)).await?;
                r.cancelados += 1;
            }
        }
    }
    tx.commit().await?;
    gerar_recorrencias(db, hoje).await?;
    Ok(r)
}

/// A situação das origens pedidas (as que não têm título ficam de fora).
pub async fn situacao_origens(db: &Db, chaves: &[String]) -> Resultado<Vec<SituacaoOrigem>> {
    Ok(Titulos::situacao_origens(db, chaves)
        .await?
        .into_iter()
        .map(|(chave, status, recebido, recebido_em)| SituacaoOrigem {
            chave,
            status,
            recebido,
            recebido_em,
        })
        .collect())
}

/// O financeiro do projeto (1.3): os títulos lançados nele e os das origens dele (as chaves das
/// parcelas dos contratos e das OS do projeto, que o ERP manda).
pub async fn do_projeto(
    db: &Db,
    projeto_id: i64,
    chaves: &[String],
) -> Resultado<FinanceiroProjeto> {
    let l = Titulos::do_projeto(db, projeto_id, chaves).await?;
    Ok(FinanceiroProjeto::de(
        l.into_iter()
            .map(|t| TituloDoProjeto {
                id: t.id,
                valor: t.valor - t.retencoes,
                codigo: t.codigo,
                tipo: t.tipo,
                status: t.status,
                descricao: t.descricao,
                pessoa: t.pessoa,
                vencimento: t.vencimento,
                quitado: t.quitado,
                origem: t.origem,
            })
            .collect(),
    ))
}

/// Gera os títulos a pagar das despesas fixas que vencem até 30 dias à frente (chave
/// `recorrencia:<id>:<AAAA-MM>`: um por mês). Devolve quantos criou.
pub async fn gerar_recorrencias(db: &Db, hoje: NaiveDate) -> Resultado<usize> {
    let ate = hoje + chrono::Duration::days(30);
    let mut n = 0;
    for r in Cadastros::recorrencias(db).await? {
        for (comp, venc) in fluxo::meses_da_recorrencia(r.inicio, r.fim, r.dia_vencimento, ate) {
            let chave = format!("recorrencia:{}:{}", r.id, comp.format("%Y-%m"));
            let mut tx = db.begin().await?;
            if Titulos::da_origem(&mut tx, &chave).await?.is_some() {
                continue;
            }
            let d = DadosTitulo {
                tipo: TipoTitulo::Pagar,
                pessoa: r.pessoa.clone().unwrap_or_else(|| r.descricao.clone()),
                descricao: format!("{} — {}", r.descricao, comp.format("%m/%Y")),
                categoria_id: r.categoria_id,
                competencia: Some(comp),
                vencimento: Some(venc),
                valor: r.valor,
                ..Default::default()
            };
            let codigo = proximo_codigo(&mut tx, "PAG").await?;
            let id = Titulos::criar(&mut tx, &codigo, Some((&chave, None)), &d).await?;
            auditar::<(), _>(&mut tx, "titulo", id, "criar", None, Some(&d)).await?;
            tx.commit().await?;
            n += 1;
        }
    }
    Ok(n)
}
