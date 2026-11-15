//! O serviço dos títulos: listar, ver, lançar à mão, dar baixa, estornar, cancelar, o painel e o
//! fluxo de caixa. Cada gravação numa transação, auditada.

use crate::fluxo::{self, MesFluxo, Movimento};
use crate::modelo::{self, DadosTitulo, Motivo, NovaBaixa, TipoTitulo};
use crate::repositorio::anexos::{Anexo, Anexos};
use crate::repositorio::cadastros::Cadastros;
use crate::repositorio::extrato::Extratos;
use crate::repositorio::titulos::{Baixa, Baixas, Filtro, Titulo, Titulos};
use chrono::NaiveDate;
use eng_plataforma::banco::{auditar, proximo_codigo, Db, Tx};
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Um título com as baixas e as contas dele.
#[derive(Debug, Clone, Serialize, TS)]
pub struct TituloCompleto {
    /// O título.
    pub titulo: Titulo,
    /// Valor − retenções.
    #[ts(type = "string")]
    pub liquido: Decimal,
    /// O que falta.
    #[ts(type = "string")]
    pub saldo: Decimal,
    /// Em aberto e com o vencimento já passado.
    pub vencido: bool,
    /// As baixas (as estornadas também).
    pub baixas: Vec<Baixa>,
    /// As notas e documentos anexados (Financeiro 1.1).
    pub anexos: Vec<Anexo>,
}

/// O resumo do financeiro.
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct Painel {
    /// A soma dos saldos das contas.
    #[ts(type = "string")]
    pub saldo_contas: Decimal,
    /// A receber já vencido.
    #[ts(type = "string")]
    pub receber_vencido: Decimal,
    /// A receber nos próximos 30 dias.
    #[ts(type = "string")]
    pub receber_30: Decimal,
    /// A pagar já vencido.
    #[ts(type = "string")]
    pub pagar_vencido: Decimal,
    /// A pagar nos próximos 30 dias.
    #[ts(type = "string")]
    pub pagar_30: Decimal,
    /// Quantas contas ativas (sem nenhuma, a baixa pede para cadastrar).
    pub contas: usize,
    /// Títulos atrasados que precisam de contato de cobrança hoje (Financeiro 1.1).
    pub cobrar_hoje: usize,
}

/// A lista de títulos.
pub async fn listar(db: &Db, f: &Filtro<'_>) -> Resultado<Vec<Titulo>> {
    Titulos::listar(db, f).await
}

/// O título completo.
pub async fn ver(db: &Db, id: i64, hoje: NaiveDate) -> Resultado<TituloCompleto> {
    let mut tx = db.begin().await?;
    let t = Titulos::travar(&mut tx, id).await?;
    tx.rollback().await?;
    let liquido = t.valor - t.retencoes;
    let saldo = modelo::dinheiro((liquido - t.quitado).max(Decimal::ZERO));
    let aberto = matches!(t.status.as_str(), "aberto" | "parcial");
    Ok(TituloCompleto {
        vencido: aberto && t.vencimento < hoje,
        liquido: modelo::dinheiro(liquido),
        saldo: if t.status == "cancelado" {
            Decimal::ZERO
        } else {
            saldo
        },
        baixas: Baixas::listar(db, id).await?,
        anexos: Anexos::listar(db, id).await?,
        titulo: t,
    })
}

/// O que muda numa edição: título lançado à mão e ainda sem baixa muda tudo (menos o tipo); o que
/// veio do ERP, ou já tem baixa, só muda a categoria, a nota fiscal, as observações e o projeto.
fn edicao(antes: DadosTitulo, novo: DadosTitulo, tudo: bool) -> DadosTitulo {
    if tudo {
        return DadosTitulo {
            tipo: antes.tipo,
            ..novo
        };
    }
    DadosTitulo {
        categoria_id: novo.categoria_id,
        documento_fiscal: novo.documento_fiscal,
        observacoes: novo.observacoes,
        projeto_id: novo.projeto_id,
        projeto: novo.projeto,
        ..antes
    }
}

/// Lança (sem `id`, com o próximo código REC/PAG) ou edita um título (ver [`edicao`]).
pub async fn salvar(
    db: &Db,
    id: Option<i64>,
    dados: DadosTitulo,
    hoje: NaiveDate,
) -> Resultado<TituloCompleto> {
    let mut tx = db.begin().await?;
    let id = match id {
        Some(id) => {
            let t = Titulos::travar(&mut tx, id).await?;
            if t.status == "cancelado" {
                return Err(Erro::Regra("O título está cancelado".into()));
            }
            let antes = t.dados()?;
            let tudo = t.origem.is_none() && t.status == "aberto";
            let d = modelo::conferir_titulo(edicao(antes.clone(), dados, tudo))?;
            Titulos::atualizar(&mut tx, id, &d).await?;
            auditar(&mut tx, "titulo", id, "editar", Some(&antes), Some(&d)).await?;
            id
        }
        None => {
            let d = modelo::conferir_titulo(dados)?;
            let prefixo = if d.tipo == TipoTitulo::Receber {
                "REC"
            } else {
                "PAG"
            };
            let codigo = proximo_codigo(&mut tx, prefixo).await?;
            let id = Titulos::criar(&mut tx, &codigo, None, &d).await?;
            auditar::<(), _>(&mut tx, "titulo", id, "criar", None, Some(&d)).await?;
            id
        }
    };
    tx.commit().await?;
    ver(db, id, hoje).await
}

/// Refaz o status do título pelas baixas que valem.
async fn recalcular(tx: &mut Tx<'_>, t: &Titulo) -> Resultado<()> {
    let baixas = Baixas::ativas(tx, t.id).await?;
    let (_, _, status) = modelo::situacao(t.valor, t.retencoes, &baixas);
    if status.as_str() != t.status {
        Titulos::mudar_status(tx, t.id, status).await?;
    }
    Ok(())
}

/// Dá baixa (total ou parcial) no título: vazia = o saldo inteiro, na conta padrão, hoje.
pub async fn baixar(db: &Db, id: i64, b: NovaBaixa, hoje: NaiveDate) -> Resultado<TituloCompleto> {
    let mut tx = db.begin().await?;
    baixar_tx(&mut tx, id, b, hoje).await?;
    tx.commit().await?;
    ver(db, id, hoje).await
}

/// A baixa dentro de uma transação (a conciliação usa junto com a ligação ao extrato). Devolve o
/// id da baixa.
pub async fn baixar_tx(tx: &mut Tx<'_>, id: i64, b: NovaBaixa, hoje: NaiveDate) -> Resultado<i64> {
    let t = Titulos::travar(tx, id).await?;
    if t.status == "cancelado" {
        return Err(Erro::Regra("O título está cancelado".into()));
    }
    let (_, saldo, _) = modelo::situacao(t.valor, t.retencoes, &Baixas::ativas(tx, id).await?);
    let b = modelo::conferir_baixa(b, saldo, hoje)?;
    let conta = match b.conta_id {
        Some(c) => c,
        None => Cadastros::conta_padrao(tx).await?.ok_or_else(|| {
            Erro::validacao("conta_id", "Cadastre uma conta (banco ou caixa) antes")
        })?,
    };
    if !Cadastros::conta_ativa(tx, conta).await? {
        return Err(Erro::validacao(
            "conta_id",
            "Essa conta não existe ou está arquivada",
        ));
    }
    let baixa = Baixas::inserir(tx, id, conta, &b).await?;
    recalcular(tx, &t).await?;
    auditar::<(), _>(tx, "baixa", baixa, "criar", None, Some(&b)).await?;
    Ok(baixa)
}

/// Estorna uma baixa (ela fica, marcada, com o motivo) e o título volta a ter saldo.
pub async fn estornar(
    db: &Db,
    baixa: i64,
    m: Motivo,
    hoje: NaiveDate,
) -> Resultado<TituloCompleto> {
    let m = modelo::conferir_motivo(m, hoje)?;
    let mut tx = db.begin().await?;
    let (titulo, estornada) = Baixas::travar(&mut tx, baixa).await?;
    if estornada {
        return Err(Erro::Regra("Essa baixa já foi estornada".into()));
    }
    let t = Titulos::travar(&mut tx, titulo).await?;
    Baixas::estornar(&mut tx, baixa, &m.motivo).await?;
    // o lançamento do extrato ligado a ela volta a pendente
    Extratos::soltar_baixa(&mut tx, baixa).await?;
    recalcular(&mut tx, &t).await?;
    auditar::<(), _>(&mut tx, "baixa", baixa, "estornar", None, Some(&m)).await?;
    tx.commit().await?;
    ver(db, titulo, hoje).await
}

/// Cancela o título com o motivo (com baixa que vale, estorne antes).
pub async fn cancelar(db: &Db, id: i64, m: Motivo, hoje: NaiveDate) -> Resultado<TituloCompleto> {
    let m = modelo::conferir_motivo(m, hoje)?;
    let mut tx = db.begin().await?;
    let t = Titulos::travar(&mut tx, id).await?;
    if t.status == "cancelado" {
        return Err(Erro::Regra("O título já está cancelado".into()));
    }
    if !Baixas::ativas(&mut tx, id).await?.is_empty() {
        return Err(Erro::Regra(
            "O título tem baixa: estorne antes de cancelar".into(),
        ));
    }
    Titulos::cancelar(&mut tx, id, &m).await?;
    auditar::<(), _>(&mut tx, "titulo", id, "cancelar", None, Some(&m)).await?;
    tx.commit().await?;
    ver(db, id, hoje).await
}

/// O resumo: saldo das contas, a receber e a pagar vencidos e dos próximos 30 dias.
pub async fn painel(db: &Db, hoje: NaiveDate) -> Resultado<Painel> {
    let contas = Cadastros::contas(db).await?;
    let mut p = Painel {
        saldo_contas: contas.iter().map(|c| c.saldo).sum(),
        contas: contas.len(),
        cobrar_hoje: crate::relatorios::servico::cobrar_hoje(db, hoje).await?,
        ..Default::default()
    };
    let limite = hoje + chrono::Duration::days(30);
    for (tipo, venc, saldo) in Titulos::em_aberto(db).await? {
        let alvo = match (tipo.as_str(), venc < hoje) {
            ("receber", true) => &mut p.receber_vencido,
            ("receber", false) if venc <= limite => &mut p.receber_30,
            ("pagar", true) => &mut p.pagar_vencido,
            ("pagar", false) if venc <= limite => &mut p.pagar_30,
            _ => continue,
        };
        *alvo += saldo;
    }
    for v in [
        &mut p.saldo_contas,
        &mut p.receber_vencido,
        &mut p.receber_30,
        &mut p.pagar_vencido,
        &mut p.pagar_30,
    ] {
        *v = modelo::dinheiro(*v);
    }
    Ok(p)
}

/// O fluxo de caixa de `meses` meses a partir do mês de `de` (ver [`fluxo::fluxo`]).
pub async fn fluxo(
    db: &Db,
    de: NaiveDate,
    meses: u32,
    hoje: NaiveDate,
) -> Resultado<Vec<MesFluxo>> {
    let contas = Cadastros::contas(db).await?;
    let saldo_inicial: Decimal = contas.iter().map(|c| c.saldo_inicial).sum();
    let mov = |tipo: &str, data: NaiveDate, v: Decimal| {
        let receber = tipo == TipoTitulo::Receber.as_str();
        Movimento {
            data,
            entrada: if receber { v } else { Decimal::ZERO },
            saida: if receber { Decimal::ZERO } else { v },
        }
    };
    let realizados: Vec<Movimento> = Baixas::realizadas(db)
        .await?
        .into_iter()
        .map(|(t, d, v)| mov(&t, d, v))
        .collect();
    let previstos: Vec<Movimento> = Titulos::em_aberto(db)
        .await?
        .into_iter()
        .map(|(t, d, v)| mov(&t, d, v))
        .collect();
    Ok(fluxo::fluxo(
        saldo_inicial,
        &realizados,
        &previstos,
        de,
        meses.clamp(1, 24),
        hoje,
    ))
}
