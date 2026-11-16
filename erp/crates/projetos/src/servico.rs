//! Os projetos para as telas: listar, ver (com o cronograma calculado e tudo o que pertence ao
//! projeto), gravar a ficha, mudar a situação, gravar o cronograma e a linha de base, ligar e
//! desligar orçamentos, contratos e OS, criar o projeto de um contrato e o painel do Início.

use crate::cronograma::{self, Calculo, Etapa};
use crate::modelo::{self, DadosProjeto, StatusProjeto};
use crate::repositorio::{Filtro, ItemProjeto, Ligacoes, Linha, Projetos};
use chrono::NaiveDate;
use eng_plataforma::banco::{auditar, auditar_acao, proximo_codigo};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::{hoje, Db};
use serde::Serialize;
use serde_json::json;
use ts_rs::TS;

/// Um projeto na lista.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ResumoProjeto {
    /// Id.
    pub id: i64,
    /// Código (PRJ-2026-0001).
    pub codigo: String,
    /// Situação.
    pub status: StatusProjeto,
    /// A ficha.
    pub dados: DadosProjeto,
    /// O nome do cliente.
    pub parceiro_nome: String,
    /// Entregue em.
    pub entregue_em: Option<NaiveDate>,
    /// Começo pelo cronograma (ou o da ficha).
    pub inicio: Option<NaiveDate>,
    /// Fim pelo cronograma.
    pub fim: Option<NaiveDate>,
    /// % feito pelo cronograma.
    pub percentual: u8,
    /// Etapas atrasadas.
    pub etapas_atrasadas: usize,
    /// Etapas no cronograma.
    pub etapas: usize,
    /// Atrasado: a entrega combinada passou (ou o cronograma passa dela) e não foi entregue.
    pub atrasado: bool,
    /// Arquivado.
    pub arquivado: bool,
}

/// O projeto com tudo.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ProjetoCompleto {
    /// O resumo.
    pub resumo: ResumoProjeto,
    /// As etapas como gravadas.
    pub cronograma: Vec<Etapa>,
    /// As datas calculadas.
    pub calculo: Calculo,
    /// Os orçamentos, contratos e OS do projeto.
    pub itens: Vec<ItemProjeto>,
    /// Por que parou, terminou ou foi cancelado ({status, motivo, em}).
    #[ts(type = "Record<string, unknown> | null")]
    pub motivo: Option<serde_json::Value>,
    /// Para quais situações dá para ir.
    pub proximas: Vec<StatusProjeto>,
}

/// Uma etapa que pede atenção (Início).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct EtapaAviso {
    /// O projeto.
    pub projeto_id: i64,
    /// O código do projeto.
    pub codigo: String,
    /// O cliente.
    pub cliente: String,
    /// A etapa.
    pub etapa: String,
    /// Quem faz.
    pub responsavel: Option<String>,
    /// O fim previsto.
    pub fim: NaiveDate,
    /// Já passou do fim.
    pub atrasada: bool,
}

/// O painel dos projetos (Início).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct PainelProjetos {
    /// Projetos em andamento.
    pub em_andamento: usize,
    /// Projetos atrasados (entre os não terminados).
    pub atrasados: Vec<ResumoProjeto>,
    /// Etapas atrasadas e as que terminam nos próximos 7 dias.
    pub etapas: Vec<EtapaAviso>,
}

/// O cronograma calculado da linha (a partir do começo do projeto ou de hoje).
fn calcular(l: &Linha, d: &DadosProjeto, h: NaiveDate) -> Resultado<Calculo> {
    cronograma::calcular(&l.cronograma.0, d.calendario, d.inicio.unwrap_or(h), h)
}

/// A linha como a tela vê (com o cálculo).
fn resumo(l: &Linha, c: &Calculo, h: NaiveDate) -> Resultado<ResumoProjeto> {
    let d = l.dados()?;
    let status = StatusProjeto::de_texto(&l.status)?;
    let aberto = matches!(
        status,
        StatusProjeto::Planejado | StatusProjeto::EmAndamento | StatusProjeto::Pausado
    );
    let atrasado = aberto
        && d.entrega_prevista
            .is_some_and(|e| e < h || c.fim.is_some_and(|f| f > e));
    Ok(ResumoProjeto {
        id: l.id,
        codigo: l.codigo.clone(),
        status,
        parceiro_nome: l.parceiro_nome.clone(),
        entregue_em: l.entregue_em,
        inicio: c.inicio.or(d.inicio),
        fim: c.fim,
        percentual: if status == StatusProjeto::Concluido {
            100
        } else {
            c.percentual
        },
        etapas_atrasadas: if aberto { c.atrasadas } else { 0 },
        etapas: l.cronograma.0.len(),
        atrasado,
        arquivado: l.arquivado_em.is_some(),
        dados: d,
    })
}

/// A lista como a tela vê.
pub async fn listar(db: &Db, f: &Filtro<'_>) -> Resultado<Vec<ResumoProjeto>> {
    let h = hoje();
    let mut v = Vec::new();
    for l in Projetos::listar(db, f).await? {
        let c = calcular(&l, &l.dados()?, h)?;
        v.push(resumo(&l, &c, h)?);
    }
    Ok(v)
}

/// O projeto com o cronograma calculado e o que pertence a ele.
pub async fn ver(db: &Db, id: i64) -> Resultado<ProjetoCompleto> {
    let l = Projetos::buscar(db, id).await?;
    let h = hoje();
    let c = calcular(&l, &l.dados()?, h)?;
    let r = resumo(&l, &c, h)?;
    Ok(ProjetoCompleto {
        proximas: r.status.proximas().to_vec(),
        resumo: r,
        cronograma: l.cronograma.0.clone(),
        calculo: c,
        itens: Ligacoes::itens(db, id).await?,
        motivo: l.situacao_motivo.map(|j| j.0),
    })
}

/// O projeto a que o orçamento, o contrato ou a OS pertence.
pub async fn de_item(db: &Db, tipo: &str, id: i64) -> Resultado<Option<ResumoProjeto>> {
    let Some(p) = Ligacoes::projeto_de(db, tipo, id).await? else {
        return Ok(None);
    };
    Ok(Some(ver(db, p).await?.resumo))
}

/// Projeto arquivado ou cancelado não muda.
fn aberto_para_mudar(l: &Linha) -> Resultado<()> {
    if l.arquivado_em.is_some() {
        return Err(Erro::Regra(
            "Projeto arquivado: desarquive para mudar".into(),
        ));
    }
    if l.status == StatusProjeto::Cancelado.as_str() {
        return Err(Erro::Regra("Projeto cancelado: reabra para mudar".into()));
    }
    Ok(())
}

/// Grava a ficha (novo com `id` vazio); devolve o projeto.
pub async fn salvar(db: &Db, id: Option<i64>, dados: DadosProjeto) -> Resultado<ProjetoCompleto> {
    let d = modelo::conferir(dados)?;
    let mut tx = db.begin().await?;
    if !Projetos::cliente_existe(&mut tx, d.parceiro_id).await? {
        return Err(Erro::validacao("parceiro_id", "Escolha o cliente"));
    }
    let id = match id {
        None => {
            let codigo = proximo_codigo(&mut tx, "PRJ").await?;
            let id = Projetos::inserir(&mut tx, &codigo, &d).await?;
            auditar::<(), _>(&mut tx, "projeto", id, "criar", None, Some(&d)).await?;
            id
        }
        Some(id) => {
            let antes = Projetos::travar(&mut tx, id).await?;
            aberto_para_mudar(&antes)?;
            let antigo = antes.dados()?;
            Projetos::atualizar(&mut tx, id, &d).await?;
            auditar(&mut tx, "projeto", id, "editar", Some(&antigo), Some(&d)).await?;
            id
        }
    };
    tx.commit().await?;
    ver(db, id).await
}

/// Muda a situação (parar e cancelar pedem o motivo; concluir grava a entrega).
pub async fn mudar_status(
    db: &Db,
    id: i64,
    para: StatusProjeto,
    motivo: Option<&str>,
    entregue_em: Option<NaiveDate>,
) -> Resultado<ProjetoCompleto> {
    let mut tx = db.begin().await?;
    let l = Projetos::travar(&mut tx, id).await?;
    if l.arquivado_em.is_some() {
        return Err(Erro::Regra(
            "Projeto arquivado: desarquive para mudar".into(),
        ));
    }
    let de = StatusProjeto::de_texto(&l.status)?;
    let motivo = modelo::conferir_mudanca(de, para, motivo)?;
    let entregue = (para == StatusProjeto::Concluido).then(|| entregue_em.unwrap_or_else(hoje));
    let registro = json!({ "status": para.as_str(), "motivo": motivo, "em": hoje() });
    Projetos::mudar_status(&mut tx, id, para.as_str(), &registro, entregue).await?;
    let antes = json!({ "status": de.as_str() });
    auditar(
        &mut tx,
        "projeto",
        id,
        para.as_str(),
        Some(&antes),
        Some(&registro),
    )
    .await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Grava o cronograma (conferido e calculado antes, para recusar dependência em círculo).
pub async fn salvar_cronograma(db: &Db, id: i64, etapas: Vec<Etapa>) -> Resultado<ProjetoCompleto> {
    let etapas = cronograma::conferir(etapas)?;
    let mut tx = db.begin().await?;
    let l = Projetos::travar(&mut tx, id).await?;
    aberto_para_mudar(&l)?;
    let d = l.dados()?;
    let h = hoje();
    cronograma::calcular(&etapas, d.calendario, d.inicio.unwrap_or(h), h)?; // recusa o que não fecha
    Projetos::gravar_cronograma(&mut tx, id, &etapas).await?;
    auditar(
        &mut tx,
        "projeto",
        id,
        "cronograma",
        Some(&l.cronograma.0),
        Some(&etapas),
    )
    .await?;
    tx.commit().await?;
    ver(db, id).await
}

/// A conta do cronograma sem gravar (a tela mostra as datas enquanto edita).
pub async fn previa(db: &Db, id: i64, etapas: Vec<Etapa>) -> Resultado<Calculo> {
    let etapas = cronograma::conferir(etapas)?;
    let d = Projetos::buscar(db, id).await?.dados()?;
    let h = hoje();
    cronograma::calcular(&etapas, d.calendario, d.inicio.unwrap_or(h), h)
}

/// Guarda as datas de agora como linha de base (o planejado para comparar).
pub async fn linha_de_base(db: &Db, id: i64) -> Resultado<ProjetoCompleto> {
    let mut tx = db.begin().await?;
    let l = Projetos::travar(&mut tx, id).await?;
    aberto_para_mudar(&l)?;
    if l.cronograma.0.is_empty() {
        return Err(Erro::Regra(
            "Monte o cronograma antes de guardar a linha de base".into(),
        ));
    }
    let c = calcular(&l, &l.dados()?, hoje())?;
    let etapas = cronograma::com_linha_base(l.cronograma.0.clone(), &c);
    Projetos::gravar_cronograma(&mut tx, id, &etapas).await?;
    auditar(
        &mut tx,
        "projeto",
        id,
        "linha_de_base",
        Some(&l.cronograma.0),
        Some(&etapas),
    )
    .await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Arquiva (sai das listas e do Início; nada se perde) ou desarquiva.
pub async fn arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<ProjetoCompleto> {
    let mut tx = db.begin().await?;
    if Projetos::marcar_arquivado(&mut tx, id, arquivar).await? {
        let acao = if arquivar { "arquivar" } else { "desarquivar" };
        auditar_acao(&mut tx, "projeto", id, acao).await?;
    } else {
        Projetos::travar(&mut tx, id).await?; // não existe → "não achei"
    }
    tx.commit().await?;
    ver(db, id).await
}

/// Liga dentro da transação já aberta (o projeto travado): confere o cliente e se já é de outro.
async fn ligar_tx(tx: &mut Tx<'_>, l: &Linha, tipo: &str, alvo_id: i64) -> Resultado<()> {
    aberto_para_mudar(l)?;
    let Some(cliente) = Ligacoes::cliente_do_item(tx, tipo, alvo_id).await? else {
        return Err(Erro::NaoEncontrado("Item para ligar".into()));
    };
    if cliente != l.parceiro_id {
        return Err(Erro::Regra(format!(
            "É de outro cliente; o projeto é de {}",
            l.parceiro_nome
        )));
    }
    if let Some(p) = Ligacoes::projeto_de_tx(tx, tipo, alvo_id).await? {
        let msg = if p == l.id {
            "Já está neste projeto"
        } else {
            "Já está em outro projeto: desligue de lá antes"
        };
        return Err(Erro::Regra(msg.into()));
    }
    Ligacoes::ligar(tx, l.id, tipo, alvo_id).await?;
    let v = json!({ "tipo": tipo, "id": alvo_id });
    auditar::<(), _>(tx, "projeto", l.id, "ligar", None, Some(&v)).await
}

/// Liga um orçamento, contrato ou OS ao projeto (o que vem dele entra junto).
pub async fn ligar(db: &Db, id: i64, tipo: &str, alvo_id: i64) -> Resultado<ProjetoCompleto> {
    let mut tx = db.begin().await?;
    let l = Projetos::travar(&mut tx, id).await?;
    ligar_tx(&mut tx, &l, tipo, alvo_id).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Desfaz a ligação feita à mão (o que veio de outro item sai desligando o item de onde veio).
pub async fn desligar(db: &Db, id: i64, tipo: &str, alvo_id: i64) -> Resultado<ProjetoCompleto> {
    let mut tx = db.begin().await?;
    let l = Projetos::travar(&mut tx, id).await?;
    aberto_para_mudar(&l)?;
    if !Ligacoes::desligar(&mut tx, id, tipo, alvo_id).await? {
        return Err(Erro::Regra(
            "Este item veio de outro (o orçamento ou o contrato): desligue aquele".into(),
        ));
    }
    let v = json!({ "tipo": tipo, "id": alvo_id });
    auditar::<(), _>(&mut tx, "projeto", id, "desligar", None, Some(&v)).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Cria o projeto de um contrato (título, cliente, começo e fim dele) e liga o contrato.
pub async fn do_contrato(db: &Db, contrato_id: i64) -> Resultado<ProjetoCompleto> {
    let c = eng_erp_contrato::servico::ver(db, contrato_id).await?;
    if let Some(p) = Ligacoes::projeto_de(db, "contrato", contrato_id).await? {
        return Err(Erro::Regra(format!(
            "O contrato já está no projeto {}",
            ver(db, p).await?.resumo.codigo
        )));
    }
    let d = modelo::conferir(DadosProjeto {
        parceiro_id: c.dados.parceiro_id,
        titulo: c.dados.titulo.clone(),
        descricao: None,
        responsavel: None,
        local: None,
        inicio: c.dados.inicio,
        entrega_prevista: c
            .dados
            .fim
            .filter(|f| c.dados.inicio.is_none_or(|i| *f >= i)),
        valor_previsto: None,
        calendario: Default::default(),
        observacoes: Some(format!("Criado do contrato {}", c.codigo)),
    })?;
    let mut tx = db.begin().await?;
    let codigo = proximo_codigo(&mut tx, "PRJ").await?;
    let id = Projetos::inserir(&mut tx, &codigo, &d).await?;
    auditar::<(), _>(&mut tx, "projeto", id, "criar", None, Some(&d)).await?;
    let l = Projetos::travar(&mut tx, id).await?;
    ligar_tx(&mut tx, &l, "contrato", contrato_id).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Os projetos atrasados e as etapas atrasadas ou que terminam em 7 dias (sem os arquivados).
pub async fn painel(db: &Db) -> Resultado<PainelProjetos> {
    let h = hoje();
    let semana = h + chrono::Days::new(7);
    let mut p = PainelProjetos {
        em_andamento: 0,
        atrasados: Vec::new(),
        etapas: Vec::new(),
    };
    for l in Projetos::listar(db, &Filtro::default()).await? {
        let st = StatusProjeto::de_texto(&l.status)?;
        if !matches!(
            st,
            StatusProjeto::Planejado | StatusProjeto::EmAndamento | StatusProjeto::Pausado
        ) {
            continue;
        }
        let c = calcular(&l, &l.dados()?, h)?;
        let r = resumo(&l, &c, h)?;
        p.em_andamento += usize::from(st == StatusProjeto::EmAndamento);
        let g = cronograma::grupos(&l.cronograma.0);
        for ((e, x), grupo) in l.cronograma.0.iter().zip(&c.etapas).zip(g) {
            if !grupo && e.concluida_em.is_none() && x.fim <= semana {
                p.etapas.push(EtapaAviso {
                    projeto_id: l.id,
                    codigo: l.codigo.clone(),
                    cliente: l.parceiro_nome.clone(),
                    etapa: e.nome.clone(),
                    responsavel: e.responsavel.clone(),
                    fim: x.fim,
                    atrasada: x.atrasada,
                });
            }
        }
        if r.atrasado {
            p.atrasados.push(r);
        }
    }
    p.etapas.sort_by_key(|e| e.fim);
    Ok(p)
}
