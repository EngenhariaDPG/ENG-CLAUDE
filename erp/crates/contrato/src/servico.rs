//! O serviço do contrato: ler, montar a partir do orçamento, gravar o rascunho, ativar (gera as
//! parcelas), descartar e o documento. As mudanças do contrato ativo ficam em [`crate::mudancas`].

use crate::alteracao::{self, Acao, Encerramento};
use crate::documento::{self, DocumentoContrato};
use crate::modelo::{self, Avisos, DadosContrato, StatusContrato, TipoContrato};
use crate::origem;
use crate::parcelas::{self, NovaParcela, Parcela};
use crate::repositorio::{AlteracaoGravada, Alteracoes, Contratos, Linha, Parcelas};
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::banco::{auditar, auditar_acao, proximo_codigo};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{hoje, Db};
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// As contas das parcelas: o total, o líquido depois das retenções, o que já venceu e o que vem.
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct TotaisContrato {
    /// Soma das parcelas previstas (no rascunho, da prévia).
    #[ts(type = "string")]
    pub total: Decimal,
    /// O total menos as retenções na nota.
    #[ts(type = "string")]
    pub liquido: Decimal,
    /// Previstas com vencimento antes de hoje (a cobrar; o Financeiro dá baixa na 0.6).
    #[ts(type = "string")]
    pub vencido: Decimal,
    /// Previstas de hoje em diante (e as sem data).
    #[ts(type = "string")]
    pub a_vencer: Decimal,
    /// O valor aceito no orçamento de origem (para comparar com o total).
    #[ts(type = "string | null")]
    pub valor_aceite: Option<Decimal>,
}

/// O contrato como a tela o vê.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ContratoCompleto {
    /// Id.
    pub id: i64,
    /// Código (CTR-2026-0001).
    pub codigo: String,
    /// Status.
    pub status: StatusContrato,
    /// Os dados.
    pub dados: DadosContrato,
    /// Nome do cliente.
    pub parceiro_nome: String,
    /// Código do orçamento de origem.
    pub orcamento_codigo: Option<String>,
    /// Quando foi ativado.
    pub ativado_em: Option<NaiveDateTime>,
    /// Como terminou.
    pub encerramento: Option<Encerramento>,
    /// As parcelas gravadas (vazio no rascunho).
    pub parcelas: Vec<Parcela>,
    /// As parcelas que a ativação vai gerar (só no rascunho).
    pub previa: Vec<NovaParcela>,
    /// As contas.
    pub totais: TotaisContrato,
    /// O histórico de aditivos, reajustes e renovações.
    pub alteracoes: Vec<AlteracaoGravada>,
    /// O que pede atenção.
    pub avisos: Avisos,
}

/// Uma linha da lista de contratos.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ResumoContrato {
    /// Id.
    pub id: i64,
    /// Código.
    pub codigo: String,
    /// Título.
    pub titulo: String,
    /// Avulso ou recorrente.
    pub tipo: TipoContrato,
    /// Status.
    pub status: StatusContrato,
    /// Cliente.
    pub parceiro_nome: String,
    /// Id do cliente (a ficha do cliente filtra por ele, F3-R04).
    pub parceiro_id: i64,
    /// Hoje.
    pub inicio: NaiveDate,
    /// Fim.
    pub fim: Option<NaiveDate>,
    /// Recorrente: o valor do período; avulso: o total combinado.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// O período, em meses (recorrente).
    pub periodicidade_meses: i16,
    /// O que pede atenção.
    pub avisos: Avisos,
}

/// O resumo do Hoje: contratos ativos e o que pede atenção.
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct Painel {
    /// Contratos ativos.
    pub ativos: usize,
    /// Recorrentes a renovar (perto do fim ou vencidos).
    pub a_renovar: usize,
    /// Com reajuste perto ou atrasado.
    pub a_reajustar: usize,
    /// Parcelas previstas já vencidas (a cobrar): quantas e quanto.
    pub vencidas: usize,
    /// Total das vencidas.
    #[ts(type = "string")]
    pub vencidas_valor: Decimal,
    /// Parcelas que vencem nos próximos 30 dias: quantas e quanto.
    pub proximas: usize,
    /// Total das próximas.
    #[ts(type = "string")]
    pub proximas_valor: Decimal,
}

/// O valor que representa o contrato na lista: o do período (recorrente) ou o total (avulso).
fn valor_de_lista(d: &DadosContrato) -> Decimal {
    match d.tipo {
        TipoContrato::Recorrente => d.valor_periodo.unwrap_or_default(),
        TipoContrato::Avulso => d.parcelas_avulsas.iter().map(|p| p.valor).sum(),
    }
}

/// A lista de contratos.
pub async fn listar(
    db: &Db,
    busca: Option<&str>,
    status: Option<&str>,
    orcamento_id: Option<i64>,
) -> Resultado<Vec<ResumoContrato>> {
    let hoje = hoje();
    let mut l = Vec::new();
    for c in Contratos::listar(db, busca, status, orcamento_id).await? {
        let d = c.dados()?;
        let status = c.status()?;
        l.push(ResumoContrato {
            id: c.id,
            codigo: c.codigo.clone(),
            titulo: d.titulo.clone(),
            tipo: d.tipo,
            status,
            parceiro_nome: c.parceiro_nome.clone(),
            parceiro_id: d.parceiro_id,
            inicio: d.inicio.unwrap_or(hoje),
            fim: d.fim,
            valor: valor_de_lista(&d),
            periodicidade_meses: d.periodicidade_meses,
            avisos: modelo::avisos(&d, status, hoje),
        });
    }
    Ok(l)
}

/// O resumo do Hoje.
pub async fn painel(db: &Db) -> Resultado<Painel> {
    let hoje = hoje();
    let ativos = listar(db, None, Some("ativo"), None).await?;
    let mut p = Painel {
        ativos: ativos.len(),
        a_renovar: ativos.iter().filter(|c| c.avisos.renovar).count(),
        a_reajustar: ativos.iter().filter(|c| c.avisos.reajustar).count(),
        ..Default::default()
    };
    for (_, _, valor, vencimento) in
        Parcelas::a_vencer(db, hoje + chrono::Duration::days(30)).await?
    {
        if vencimento < hoje {
            p.vencidas += 1;
            p.vencidas_valor += valor;
        } else {
            p.proximas += 1;
            p.proximas_valor += valor;
        }
    }
    p.vencidas_valor = parcelas::dinheiro(p.vencidas_valor);
    p.proximas_valor = parcelas::dinheiro(p.proximas_valor);
    Ok(p)
}

/// As contas das parcelas previstas (ou da prévia, no rascunho).
fn totais(
    d: &DadosContrato,
    parcelas: &[Parcela],
    previa: &[NovaParcela],
    hoje: NaiveDate,
) -> TotaisContrato {
    let previstas: Vec<(Decimal, Option<NaiveDate>)> = if parcelas.is_empty() {
        previa.iter().map(|p| (p.valor, p.vencimento)).collect()
    } else {
        parcelas
            .iter()
            .filter(|p| p.prevista())
            .map(|p| (p.valor, p.vencimento))
            .collect()
    };
    let mut t = TotaisContrato::default();
    for (valor, venc) in previstas {
        t.total += valor;
        if venc.is_some_and(|v| v < hoje) {
            t.vencido += valor;
        } else {
            t.a_vencer += valor;
        }
    }
    t.liquido = parcelas::liquido(t.total, &d.retencoes);
    t.total = parcelas::dinheiro(t.total);
    t.vencido = parcelas::dinheiro(t.vencido);
    t.a_vencer = parcelas::dinheiro(t.a_vencer);
    t
}

/// O valor aceito no orçamento de origem.
async fn valor_aceite(db: &Db, orcamento_id: Option<i64>) -> Option<Decimal> {
    let o = eng_erp_orcamento::servico::ver(db, orcamento_id?)
        .await
        .ok()?;
    o.aceite.and_then(|a| a.valor).map(parcelas::dinheiro)
}

/// Monta o contrato completo a partir da linha.
async fn completo(db: &Db, l: Linha) -> Resultado<ContratoCompleto> {
    let dados = l.dados()?;
    let status = l.status()?;
    let hoje = hoje();
    let parcelas = Parcelas::listar(db, l.id).await?;
    let previa = if status == StatusContrato::Rascunho {
        parcelas::gerar(&dados)
    } else {
        Vec::new()
    };
    let mut t = totais(&dados, &parcelas, &previa, hoje);
    t.valor_aceite = valor_aceite(db, dados.orcamento_id).await;
    Ok(ContratoCompleto {
        id: l.id,
        avisos: modelo::avisos(&dados, status, hoje),
        alteracoes: Alteracoes::listar(db, l.id).await?,
        encerramento: l.encerramento(),
        codigo: l.codigo,
        status,
        parceiro_nome: l.parceiro_nome,
        orcamento_codigo: l.orcamento_codigo,
        ativado_em: l.ativado_em,
        totais: t,
        parcelas,
        previa,
        dados,
    })
}

/// Lê um contrato (fora de transação).
pub(crate) async fn ler(db: &Db, id: i64) -> Resultado<Linha> {
    let mut tx = db.begin().await?;
    let l = Contratos::travar(&mut tx, id).await?;
    tx.rollback().await?;
    Ok(l)
}

/// O contrato completo.
pub async fn ver(db: &Db, id: i64) -> Resultado<ContratoCompleto> {
    completo(db, ler(db, id).await?).await
}

/// Um contrato novo em branco (mensal, vence dia 10 do mês seguinte, IPCA, aviso de 30 dias), com
/// início hoje.
pub fn novo() -> DadosContrato {
    DadosContrato {
        inicio: Some(hoje()),
        ..modelo::padrao()
    }
}

/// O rascunho a partir do orçamento aceito (não grava): escopo da opção aceita e pagamento sugerido.
/// Erro se o orçamento não foi aceito ou se já tem contrato valendo.
pub async fn do_orcamento(db: &Db, orcamento_id: i64) -> Resultado<DadosContrato> {
    if let Some((_, codigo)) = Contratos::do_orcamento(db, orcamento_id).await? {
        return Err(Erro::Regra(format!(
            "Esse orçamento já virou o contrato {codigo}"
        )));
    }
    let o = eng_erp_orcamento::servico::ver(db, orcamento_id).await?;
    let aceite = o
        .aceite
        .as_ref()
        .ok_or_else(|| Erro::Regra("Só o orçamento aceito vira contrato".into()))?;
    origem::do_orcamento(orcamento_id, &o.dados, &o.totais, aceite, hoje())
}

/// O cliente existe, está ativo, e o contato (se houver) é dele.
async fn conferir_cliente(db: &Db, d: &DadosContrato) -> Resultado<()> {
    let p = eng_erp_cadastro::parceiro::ver(db, d.parceiro_id).await?;
    if p.arquivado_em.is_some() {
        return Err(Erro::validacao(
            "parceiro_id",
            "Esse cliente está arquivado",
        ));
    }
    if let Some(c) = d.contato_id {
        if !p.dados.contatos.iter().any(|x| x.id == Some(c)) {
            return Err(Erro::validacao(
                "contato_id",
                "Esse contato não é deste cliente",
            ));
        }
    }
    Ok(())
}

/// Confere e grava o rascunho. Sem `id`, cria com o próximo código (CTR-ano-nº); com `id`, só o
/// rascunho se edita. Auditado com o antes e o depois.
pub async fn salvar(db: &Db, id: Option<i64>, dados: DadosContrato) -> Resultado<ContratoCompleto> {
    let d = modelo::conferir(dados)?;
    conferir_cliente(db, &d).await?;
    if let (None, Some(o)) = (id, d.orcamento_id) {
        if let Some((_, codigo)) = Contratos::do_orcamento(db, o).await? {
            return Err(Erro::Regra(format!(
                "Esse orçamento já virou o contrato {codigo}"
            )));
        }
    }
    let mut tx = db.begin().await?;
    let id = match id {
        Some(id) => {
            let antes = Contratos::travar(&mut tx, id).await?;
            alteracao::permite(antes.status()?, Acao::Editar)?;
            Contratos::atualizar(&mut tx, id, &d).await?;
            auditar(
                &mut tx,
                "contrato",
                id,
                "editar",
                Some(&antes.dados()?),
                Some(&d),
            )
            .await?;
            id
        }
        None => {
            let codigo = proximo_codigo(&mut tx, "CTR").await?;
            let id = Contratos::criar(&mut tx, &codigo, &d).await?;
            auditar::<(), _>(&mut tx, "contrato", id, "criar", None, Some(&d)).await?;
            id
        }
    };
    tx.commit().await?;
    ver(db, id).await
}

/// As parcelas que o contrato geraria e as contas, enquanto você edita (não grava nada).
pub fn previa(dados: DadosContrato) -> Resultado<(Vec<NovaParcela>, TotaisContrato)> {
    let d = modelo::conferir(dados)?;
    let p = parcelas::gerar(&d);
    let t = totais(&d, &[], &p, hoje());
    Ok((p, t))
}

/// Ativa o rascunho: confere de novo e grava as parcelas previstas (o pagamento combinado e, no
/// recorrente, uma por período da vigência). Daqui em diante muda só por alteração registrada.
pub async fn ativar(db: &Db, id: i64) -> Resultado<ContratoCompleto> {
    let mut tx = db.begin().await?;
    let l = Contratos::travar(&mut tx, id).await?;
    alteracao::permite(l.status()?, Acao::Ativar)?;
    let d = modelo::conferir(l.dados()?)?;
    let geradas = parcelas::gerar(&d);
    if geradas.is_empty() {
        return Err(Erro::Regra("O contrato não gera nenhuma parcela".into()));
    }
    for p in &geradas {
        Parcelas::inserir(&mut tx, id, p, "contrato", None).await?;
    }
    Contratos::ativar(&mut tx, id).await?;
    let resumo =
        serde_json::json!({ "parcelas": geradas.len(), "total": parcelas::total(&geradas) });
    auditar::<(), _>(&mut tx, "contrato", id, "ativar", None, Some(&resumo)).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Descarta o rascunho (arquivado: nada é apagado).
pub async fn arquivar(db: &Db, id: i64) -> Resultado<()> {
    let mut tx = db.begin().await?;
    let l = Contratos::travar(&mut tx, id).await?;
    alteracao::permite(l.status()?, Acao::Arquivar)?;
    Contratos::arquivar(&mut tx, id).await?;
    auditar_acao(&mut tx, "contrato", id, "arquivar").await?;
    tx.commit().await?;
    Ok(())
}

/// O documento do contrato (ou do termo aditivo `aditivo`, quando dado) em HTML para imprimir ou
/// salvar em PDF.
pub async fn documento(db: &Db, id: i64, aditivo: Option<i64>) -> Resultado<String> {
    let c = ver(db, id).await?;
    let empresa = eng_erp_cadastro::empresa::ver(db).await?;
    let p = eng_erp_cadastro::parceiro::ver(db, c.dados.parceiro_id).await?;
    let doc = DocumentoContrato {
        empresa: &empresa,
        cliente: &p.dados,
        contrato: &c,
    };
    match aditivo {
        None => Ok(documento::contrato_html(&doc)),
        Some(a) => {
            let alt = c
                .alteracoes
                .iter()
                .find(|x| x.id == a)
                .ok_or_else(|| Erro::NaoEncontrado("Aditivo".into()))?;
            Ok(documento::aditivo_html(&doc, alt))
        }
    }
}

/// As parcelas dos contratos ativados, com o contrato e o cliente: o que o complemento Financeiro
/// cobra (as previstas com data) e o que ele cancela (as canceladas). Ver ADR 0041.
pub async fn parcelas_para_cobrar(db: &Db) -> Resultado<Vec<crate::repositorio::ParcelaCobranca>> {
    Parcelas::para_cobrar(db).await
}
