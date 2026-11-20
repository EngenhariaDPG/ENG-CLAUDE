//! O serviço da OS: ler, montar (em branco, do contrato, do orçamento), gravar, iniciar, concluir,
//! reabrir, cancelar e o relatório. A geração pelo contrato fica em [`crate::geracao`]; as fotos, em
//! [`crate::fotos`].

use crate::fotos;
use crate::modelo::{
    self, Acao, Cancelamento, Conclusao, DadosOs, OrigemOs, StatusOs, Verificacao,
};
use crate::relatorio::{self, Relatorio};
use crate::repositorio::{Filtro, Linha, Ordens};
use chrono::NaiveDate;
use eng_plataforma::banco::{auditar, auditar_acao, proximo_codigo};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{hoje, Db};
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// A OS como a tela a vê.
#[derive(Debug, Clone, Serialize, TS)]
pub struct OsCompleta {
    /// Id.
    pub id: i64,
    /// Código (OS-2026-0001).
    pub codigo: String,
    /// De onde veio.
    pub origem: OrigemOs,
    /// Status.
    pub status: StatusOs,
    /// Os dados.
    pub dados: DadosOs,
    /// O mês do período (geradas pelo contrato).
    pub competencia: Option<NaiveDate>,
    /// Nome do cliente.
    pub parceiro_nome: String,
    /// Código do contrato.
    pub contrato_codigo: Option<String>,
    /// Código do orçamento.
    pub orcamento_codigo: Option<String>,
    /// A conclusão.
    pub conclusao: Option<Conclusao>,
    /// O cancelamento.
    pub cancelamento: Option<Cancelamento>,
    /// Custo realizado (horas + materiais; só para você).
    #[ts(type = "string")]
    pub custo: Decimal,
    /// Total de horas apontadas.
    #[ts(type = "string")]
    pub horas: Decimal,
    /// O que falta para concluir.
    pub pendencias: Vec<String>,
    /// Pendente e com a data prevista já passada.
    pub atrasada: bool,
}

/// Uma linha da lista de OS.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ResumoOs {
    /// Id.
    pub id: i64,
    /// Código.
    pub codigo: String,
    /// Título.
    pub titulo: String,
    /// De onde veio.
    pub origem: OrigemOs,
    /// Status.
    pub status: StatusOs,
    /// Cliente.
    pub parceiro_nome: String,
    /// Id do cliente (a ficha do cliente filtra por ele, F3-R04).
    pub parceiro_id: i64,
    /// Contrato.
    pub contrato_codigo: Option<String>,
    /// Quando.
    pub data_prevista: Option<NaiveDate>,
    /// Hora.
    pub hora_prevista: Option<String>,
    /// Quem vai.
    pub responsavel: Option<String>,
    /// Pendente e atrasada.
    pub atrasada: bool,
    /// Quanto cobrar.
    #[ts(type = "string | null")]
    pub valor_a_faturar: Option<Decimal>,
}

/// O resumo das OS para o Hoje.
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct PainelOs {
    /// Pendentes previstas para hoje.
    pub hoje: i64,
    /// Pendentes com a data já passada.
    pub atrasadas: i64,
    /// Pendentes nos próximos 7 dias (sem hoje).
    pub proximos_7: i64,
    /// Concluídas com valor a faturar.
    pub a_faturar: i64,
    /// Quanto.
    #[ts(type = "string")]
    pub a_faturar_valor: Decimal,
}

fn atrasada(status: StatusOs, data: Option<NaiveDate>, hoje: NaiveDate) -> bool {
    matches!(status, StatusOs::Aberta | StatusOs::EmExecucao) && data.is_some_and(|d| d < hoje)
}

/// A lista de OS.
pub async fn listar(db: &Db, f: &Filtro<'_>) -> Resultado<Vec<ResumoOs>> {
    let hoje = hoje();
    let mut l = Vec::new();
    for o in Ordens::listar(db, f).await? {
        let d = o.dados();
        let status = o.status()?;
        l.push(ResumoOs {
            id: o.id,
            codigo: o.codigo.clone(),
            origem: o.origem()?,
            atrasada: atrasada(status, d.data_prevista, hoje),
            status,
            parceiro_nome: o.parceiro_nome.clone(),
            parceiro_id: d.parceiro_id,
            contrato_codigo: o.contrato_codigo.clone(),
            data_prevista: d.data_prevista,
            hora_prevista: d.hora_prevista,
            responsavel: d.responsavel,
            valor_a_faturar: d.valor_a_faturar,
            titulo: d.titulo,
        });
    }
    Ok(l)
}

/// O resumo do Hoje.
pub async fn painel(db: &Db) -> Resultado<PainelOs> {
    let (hoje, atrasadas, proximos_7, a_faturar, valor) = Ordens::painel(db, hoje()).await?;
    Ok(PainelOs {
        hoje,
        atrasadas,
        proximos_7,
        a_faturar,
        a_faturar_valor: modelo::dinheiro(valor),
    })
}

/// Monta a OS completa a partir da linha.
fn completa(l: Linha) -> Resultado<OsCompleta> {
    let dados = l.dados();
    let status = l.status()?;
    Ok(OsCompleta {
        id: l.id,
        origem: l.origem()?,
        custo: modelo::custo(&dados),
        horas: modelo::total_horas(&dados),
        pendencias: modelo::pendencias(&dados),
        atrasada: atrasada(status, dados.data_prevista, hoje()),
        conclusao: l.conclusao(),
        cancelamento: l.cancelamento(),
        competencia: l.competencia,
        codigo: l.codigo,
        status,
        parceiro_nome: l.parceiro_nome,
        contrato_codigo: l.contrato_codigo,
        orcamento_codigo: l.orcamento_codigo,
        dados,
    })
}

/// Lê uma OS (fora de transação).
async fn ler(db: &Db, id: i64) -> Resultado<Linha> {
    let mut tx = db.begin().await?;
    let l = Ordens::travar(&mut tx, id).await?;
    tx.rollback().await?;
    Ok(l)
}

/// A OS completa.
pub async fn ver(db: &Db, id: i64) -> Resultado<OsCompleta> {
    completa(ler(db, id).await?)
}

/// Uma OS avulsa em branco, prevista para hoje.
pub fn nova() -> DadosOs {
    DadosOs {
        data_prevista: Some(hoje()),
        ..Default::default()
    }
}

/// O checklist de um serviço do catálogo, com o nome do serviço em cada item (para agrupar).
pub async fn checklist_do_servico(db: &Db, servico_id: i64) -> Resultado<Vec<Verificacao>> {
    let s = eng_erp_catalogo::servico::ver(db, servico_id).await?;
    Ok(s.dados
        .checklist
        .into_iter()
        .map(|i| Verificacao {
            texto: i.texto,
            obrigatorio: i.obrigatorio,
            servico: Some(s.dados.nome.clone()),
            ..Default::default()
        })
        .collect())
}

/// Os checklists de vários serviços do catálogo, um depois do outro (os que sumiram ficam de fora).
pub(crate) async fn checklists(
    db: &Db,
    servicos: impl IntoIterator<Item = i64>,
) -> Vec<Verificacao> {
    let mut l = Vec::new();
    for s in servicos {
        if let Ok(c) = checklist_do_servico(db, s).await {
            l.extend(c);
        }
    }
    l
}

/// Congela o valor da hora nas horas apontadas com custo da hora e sem valor (o de hoje): mudar o
/// custo da hora depois não mexe no custo desta OS.
async fn congelar_horas(db: &Db, d: &mut DadosOs) -> Resultado<()> {
    if !d
        .horas
        .iter()
        .any(|h| h.valor_hora.is_none() && h.custo_hora_id.is_some())
    {
        return Ok(());
    }
    let valores = eng_erp_cadastro::custo_hora::valores(db).await?;
    for h in &mut d.horas {
        if let (None, Some(id)) = (h.valor_hora, h.custo_hora_id) {
            h.valor_hora = valores.get(&id).map(|(_, v, _)| *v);
        }
    }
    Ok(())
}

/// O cliente existe e está ativo; o contato (se houver) é dele.
async fn conferir_cliente(db: &Db, d: &DadosOs) -> Resultado<()> {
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

/// Confere e grava. Sem `id`, cria (do orçamento, se tiver orçamento; senão avulsa) com o próximo
/// código (OS-ano-nº); com `id`, só a aberta ou em execução se edita. Auditado.
pub async fn salvar(db: &Db, id: Option<i64>, mut dados: DadosOs) -> Resultado<OsCompleta> {
    congelar_horas(db, &mut dados).await?;
    let d = modelo::conferir(dados)?;
    conferir_cliente(db, &d).await?;
    let mut tx = db.begin().await?;
    let id = match id {
        Some(id) => {
            let antes = Ordens::travar(&mut tx, id).await?;
            modelo::permite(antes.status()?, Acao::Editar)?;
            Ordens::atualizar(&mut tx, id, &d).await?;
            auditar(&mut tx, "os", id, "editar", Some(&antes.dados()), Some(&d)).await?;
            id
        }
        None => {
            let origem = if d.orcamento_id.is_some() {
                OrigemOs::Orcamento
            } else {
                OrigemOs::Avulsa
            };
            let codigo = proximo_codigo(&mut tx, "OS").await?;
            let id = Ordens::criar(&mut tx, &codigo, origem, None, &d).await?;
            auditar::<(), _>(&mut tx, "os", id, "criar", None, Some(&d)).await?;
            id
        }
    };
    tx.commit().await?;
    ver(db, id).await
}

/// Muda o status de uma OS (iniciar ou reabrir), auditado.
async fn mudar(db: &Db, id: i64, acao: Acao, para: StatusOs, nome: &str) -> Resultado<OsCompleta> {
    let mut tx = db.begin().await?;
    let l = Ordens::travar(&mut tx, id).await?;
    modelo::permite(l.status()?, acao)?;
    Ordens::mudar_status(&mut tx, id, para).await?;
    auditar_acao(&mut tx, "os", id, nome).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Começa a execução.
pub async fn iniciar(db: &Db, id: i64) -> Resultado<OsCompleta> {
    mudar(db, id, Acao::Iniciar, StatusOs::EmExecucao, "iniciar").await
}

/// Volta a concluída para execução (para corrigir algo); o relatório volta a sair como rascunho.
pub async fn reabrir(db: &Db, id: i64) -> Resultado<OsCompleta> {
    mudar(db, id, Acao::Reabrir, StatusOs::EmExecucao, "reabrir").await
}

/// Conclui: precisa do checklist obrigatório marcado e do relato; grava quem recebeu.
pub async fn concluir(db: &Db, id: i64, c: Conclusao) -> Resultado<OsCompleta> {
    let mut tx = db.begin().await?;
    let l = Ordens::travar(&mut tx, id).await?;
    modelo::permite(l.status()?, Acao::Concluir)?;
    let c = modelo::conferir_conclusao(c, &l.dados(), hoje())?;
    Ordens::concluir(&mut tx, id, &c).await?;
    auditar::<(), _>(&mut tx, "os", id, "concluir", None, Some(&c)).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Cancela com o motivo (a do contrato não volta a ser gerada).
pub async fn cancelar(db: &Db, id: i64, c: Cancelamento) -> Resultado<OsCompleta> {
    let mut tx = db.begin().await?;
    let l = Ordens::travar(&mut tx, id).await?;
    modelo::permite(l.status()?, Acao::Cancelar)?;
    let c = modelo::conferir_cancelamento(c, hoje())?;
    Ordens::cancelar(&mut tx, id, &c).await?;
    auditar::<(), _>(&mut tx, "os", id, "cancelar", None, Some(&c)).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// O relatório em HTML para imprimir ou salvar em PDF (com as fotos embutidas).
pub async fn relatorio(db: &Db, id: i64) -> Resultado<String> {
    let o = ver(db, id).await?;
    let empresa = eng_erp_cadastro::empresa::ver(db).await?;
    let p = eng_erp_cadastro::parceiro::ver(db, o.dados.parceiro_id).await?;
    let mut imagens = Vec::new();
    for f in &o.dados.fotos {
        // foto que sumiu do cofre não derruba o relatório: fica de fora
        if let Ok(src) = fotos::endereco(&f.sha256, &f.extensao).await {
            imagens.push((src, f.legenda.clone()));
        }
    }
    Ok(relatorio::html(&Relatorio {
        empresa: &empresa,
        cliente: &p.dados,
        codigo: &o.codigo,
        status: o.status,
        dados: &o.dados,
        conclusao: o.conclusao.as_ref(),
        contrato: o.contrato_codigo.as_deref(),
        fotos: &imagens,
    }))
}

/// As OS concluídas com valor a faturar, com o cliente: o que o complemento Financeiro cobra
/// (ADR 0041).
pub async fn a_faturar(db: &Db) -> Resultado<Vec<crate::repositorio::OsAFaturar>> {
    Ordens::a_faturar(db).await
}
