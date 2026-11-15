//! O serviço da conciliação: importar o OFX de uma conta, mostrar cada lançamento pendente com as
//! sugestões e resolver cada um com um clique — dar baixa num título, ligar a uma baixa já lançada,
//! lançar um título novo já pago (a tarifa do banco) ou pôr de lado com o motivo. Tudo auditado e
//! nada apagado: desfazer volta o lançamento a pendente.

use super::{ofx, sugestao};
use crate::modelo::{self, DadosTitulo, FormaPagamento, Motivo, NovaBaixa, TipoTitulo};
use crate::repositorio::cadastros::{Cadastros, Conta};
use crate::repositorio::extrato::{CandidatoBaixa, CandidatoTitulo, Extratos, ItemExtrato};
use crate::repositorio::titulos::Titulos;
use crate::servico;
use base64::Engine;
use chrono::NaiveDate;
use eng_plataforma::banco::{auditar, auditar_acao, proximo_codigo, Db, Tx};
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// O tamanho máximo do arquivo OFX (5 MB).
const MAX_OFX: usize = 5 * 1024 * 1024;

/// O que a importação fez.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Importacao {
    /// Lançamentos novos.
    pub novos: usize,
    /// Os que já tinham sido importados (ficaram de fora).
    pub repetidos: usize,
    /// O período do arquivo.
    pub de: Option<NaiveDate>,
    /// Até.
    pub ate: Option<NaiveDate>,
    /// O saldo final que o banco informa.
    #[ts(type = "string | null")]
    pub saldo_final: Option<Decimal>,
}

/// Um lançamento pendente com o que ele pode ser.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ItemConciliacao {
    /// O lançamento.
    pub item: ItemExtrato,
    /// Títulos em aberto que batem.
    pub titulos: Vec<CandidatoTitulo>,
    /// Baixas já lançadas que batem.
    pub baixas: Vec<CandidatoBaixa>,
}

/// A conciliação de uma conta.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Conciliacao {
    /// A conta.
    pub conta: Conta,
    /// O saldo do último extrato importado e o dia dele.
    #[ts(type = "string | null")]
    pub saldo_extrato: Option<Decimal>,
    /// O dia do último extrato.
    pub extrato_ate: Option<NaiveDate>,
    /// Os pendentes, com as sugestões.
    pub pendentes: Vec<ItemConciliacao>,
    /// Os últimos resolvidos (conciliados ou postos de lado).
    pub resolvidos: Vec<ItemExtrato>,
}

/// Um título novo a partir do lançamento (já pago por ele).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct NovoDoExtrato {
    /// Cliente ou fornecedor (vazio = a descrição do banco).
    pub pessoa: Option<String>,
    /// O que é (vazio = a descrição do banco).
    pub descricao: Option<String>,
    /// A categoria.
    pub categoria_id: Option<i64>,
}

/// Importa o OFX (`conteudo` em base64) na conta.
pub async fn importar(
    db: &Db,
    conta_id: i64,
    arquivo: &str,
    conteudo: &str,
) -> Resultado<Importacao> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(conteudo.trim())
        .map_err(|_| Erro::validacao("arquivo", "Não consegui ler o arquivo"))?;
    if bytes.len() > MAX_OFX {
        return Err(Erro::validacao("arquivo", "O arquivo passa de 5 MB"));
    }
    if !Extratos::conta_ativa(db, conta_id).await? {
        return Err(Erro::validacao("conta_id", "Escolha a conta do extrato"));
    }
    let e = ofx::ler(&bytes)?;
    if e.lancamentos.is_empty() {
        return Err(Erro::validacao("arquivo", "O extrato não tem lançamentos"));
    }
    let nome: String = arquivo.chars().take(200).collect();
    let mut tx = db.begin().await?;
    let (id, novos, repetidos) = Extratos::importar(&mut tx, conta_id, &nome, &e).await?;
    let resumo = serde_json::json!({ "arquivo": nome, "novos": novos, "repetidos": repetidos });
    auditar::<(), _>(&mut tx, "extrato", id, "importar", None, Some(&resumo)).await?;
    tx.commit().await?;
    Ok(Importacao {
        novos,
        repetidos,
        de: e.de,
        ate: e.ate,
        saldo_final: e.saldo_final,
    })
}

/// A conciliação da conta: os pendentes com as sugestões e os últimos resolvidos.
pub async fn conciliacao(db: &Db, conta_id: i64) -> Resultado<Conciliacao> {
    let conta = Cadastros::contas(db)
        .await?
        .into_iter()
        .find(|c| c.id == conta_id)
        .ok_or_else(|| Erro::NaoEncontrado("Conta".into()))?;
    let (ate, saldo) = Extratos::ultimo(db, conta_id).await?;
    let abertos = Extratos::titulos_abertos(db).await?;
    let soltas = Extratos::baixas_soltas(db, conta_id).await?;
    let (pendentes, resolvidos): (Vec<ItemExtrato>, Vec<ItemExtrato>) =
        Extratos::itens(db, conta_id)
            .await?
            .into_iter()
            .partition(|i| i.baixa_id.is_none() && i.ignorado_em.is_none());
    let pendentes = pendentes
        .into_iter()
        .map(|i| ItemConciliacao {
            titulos: sugestao::titulos(i.data, i.valor, &abertos),
            baixas: sugestao::baixas(i.data, i.valor, &soltas),
            item: i,
        })
        .collect();
    Ok(Conciliacao {
        conta,
        saldo_extrato: saldo,
        extrato_ate: ate,
        pendentes,
        resolvidos,
    })
}

/// O lançamento pendente `id`, travado (erro se já foi resolvido).
async fn pendente(tx: &mut Tx<'_>, id: i64) -> Resultado<ItemExtrato> {
    let i = Extratos::travar(tx, id).await?;
    if i.baixa_id.is_some() || i.ignorado_em.is_some() {
        return Err(Erro::Regra(
            "Esse lançamento já foi resolvido: desfaça antes".into(),
        ));
    }
    Ok(i)
}

/// A baixa que o lançamento dá no título: o saldo (o que passar dele vira juros), no dia e na
/// conta do extrato.
async fn baixa_do_item(
    tx: &mut Tx<'_>,
    i: &ItemExtrato,
    titulo: i64,
    hoje: NaiveDate,
) -> Resultado<i64> {
    let t = Titulos::travar(tx, titulo).await?;
    if t.tipo != sugestao::lado(i.valor) {
        let lado = if i.valor > Decimal::ZERO {
            "uma entrada"
        } else {
            "uma saída"
        };
        return Err(Erro::Regra(format!(
            "O lançamento é {lado}: escolha um título do outro lado"
        )));
    }
    let saldo = t.valor - t.retencoes - t.quitado;
    let total = i.valor.abs();
    let b = NovaBaixa {
        conta_id: Some(i.conta_id),
        data: Some(i.data),
        valor: Some(total.min(saldo)),
        juros: (total - saldo).max(Decimal::ZERO),
        forma: FormaPagamento::Transferencia,
        obs: Some(format!("Pelo extrato: {}", i.descricao)),
        ..Default::default()
    };
    servico::baixar_tx(tx, titulo, b, hoje.max(i.data)).await
}

/// Dá baixa no título pelo lançamento e liga os dois.
pub async fn com_titulo(
    db: &Db,
    item: i64,
    titulo: i64,
    hoje: NaiveDate,
) -> Resultado<Conciliacao> {
    let mut tx = db.begin().await?;
    let i = pendente(&mut tx, item).await?;
    let baixa = baixa_do_item(&mut tx, &i, titulo, hoje).await?;
    Extratos::ligar(&mut tx, item, baixa).await?;
    auditar::<(), _>(
        &mut tx,
        "extrato_item",
        item,
        "conciliar",
        None,
        Some(&baixa),
    )
    .await?;
    tx.commit().await?;
    conciliacao(db, i.conta_id).await
}

/// Liga o lançamento a uma baixa já lançada (da mesma conta e ainda sem lançamento).
pub async fn com_baixa(db: &Db, item: i64, baixa: i64) -> Resultado<Conciliacao> {
    let mut tx = db.begin().await?;
    let i = pendente(&mut tx, item).await?;
    if !Extratos::baixa_livre(&mut tx, baixa, i.conta_id).await? {
        return Err(Erro::Regra(
            "Essa baixa é de outra conta, foi estornada ou já está ligada".into(),
        ));
    }
    Extratos::ligar(&mut tx, item, baixa).await?;
    auditar::<(), _>(
        &mut tx,
        "extrato_item",
        item,
        "conciliar",
        None,
        Some(&baixa),
    )
    .await?;
    tx.commit().await?;
    conciliacao(db, i.conta_id).await
}

/// Lança um título novo (a receber se entrou, a pagar se saiu) já pago pelo lançamento.
pub async fn com_novo(
    db: &Db,
    item: i64,
    n: NovoDoExtrato,
    hoje: NaiveDate,
) -> Resultado<Conciliacao> {
    let mut tx = db.begin().await?;
    let i = pendente(&mut tx, item).await?;
    let receber = i.valor > Decimal::ZERO;
    let texto = |v: Option<String>| {
        v.filter(|x| !x.trim().is_empty())
            .unwrap_or_else(|| i.descricao.clone())
    };
    let d = modelo::conferir_titulo(DadosTitulo {
        tipo: if receber {
            TipoTitulo::Receber
        } else {
            TipoTitulo::Pagar
        },
        pessoa: texto(n.pessoa),
        descricao: texto(n.descricao),
        categoria_id: n.categoria_id,
        vencimento: Some(i.data),
        valor: i.valor.abs(),
        ..Default::default()
    })?;
    let codigo = proximo_codigo(&mut tx, if receber { "REC" } else { "PAG" }).await?;
    let titulo = Titulos::criar(&mut tx, &codigo, None, &d).await?;
    auditar::<(), _>(&mut tx, "titulo", titulo, "criar", None, Some(&d)).await?;
    let baixa = baixa_do_item(&mut tx, &i, titulo, hoje).await?;
    Extratos::ligar(&mut tx, item, baixa).await?;
    auditar::<(), _>(
        &mut tx,
        "extrato_item",
        item,
        "conciliar",
        None,
        Some(&baixa),
    )
    .await?;
    tx.commit().await?;
    conciliacao(db, i.conta_id).await
}

/// Põe o lançamento de lado (transferência entre contas suas, por exemplo), com o motivo.
pub async fn ignorar(db: &Db, item: i64, m: Motivo, hoje: NaiveDate) -> Resultado<Conciliacao> {
    let m = modelo::conferir_motivo(m, hoje)?;
    let mut tx = db.begin().await?;
    let i = pendente(&mut tx, item).await?;
    Extratos::ignorar(&mut tx, item, &m.motivo).await?;
    auditar::<(), _>(&mut tx, "extrato_item", item, "ignorar", None, Some(&m)).await?;
    tx.commit().await?;
    conciliacao(db, i.conta_id).await
}

/// Volta o lançamento a pendente. A baixa que ele tinha continua valendo (estorne no título, se
/// estava errada).
pub async fn desfazer(db: &Db, item: i64) -> Resultado<Conciliacao> {
    let mut tx = db.begin().await?;
    let i = Extratos::travar(&mut tx, item).await?;
    Extratos::soltar(&mut tx, item).await?;
    auditar_acao(&mut tx, "extrato_item", item, "desfazer").await?;
    tx.commit().await?;
    conciliacao(db, i.conta_id).await
}
