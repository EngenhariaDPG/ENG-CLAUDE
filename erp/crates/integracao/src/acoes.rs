//! O que o engenheiro faz com cada pedido da caixa de entrada: da venda fechada, um contrato
//! (rascunho) ou uma OS avulsa; do "Orçar no ERP", um orçamento (rascunho) com o cliente e o
//! serviço pedidos; da perda, só a ciência. Cada um fica ligado à oportunidade do Eng CRM, que
//! recebe de volta os avisos (proposta, contrato, OS). Descartar guarda o motivo.

use crate::entrada;
use crate::modelo;
use crate::repositorio::{Entrada, Integracao};
use chrono::NaiveDate;
use eng_erp_orcamento::modelo::{ItemOrcamento, OpcaoOrcamento};
use eng_plataforma::erro::{Erro, Resultado};
use eng_protocolo::integracao_v1::{OportunidadeV1, VendaV1};
use eng_sistema::db::Db;
use serde::de::DeserializeOwned;

/// O pedido pendente `id` (erro se já foi resolvido).
async fn pendente(db: &Db, id: i64) -> Resultado<Entrada> {
    let mut tx = db.begin().await?;
    let e = Integracao::travar_entrada(&mut tx, id).await?;
    tx.commit().await?;
    if e.resolvido_em.is_some() {
        return Err(Erro::Regra("Esse pedido já foi resolvido".into()));
    }
    Ok(e)
}

/// Os dados do pedido no tipo do contrato v1.
fn dados<T: DeserializeOwned>(e: &Entrada) -> Resultado<T> {
    serde_json::from_value(e.dados.0.clone())
        .map_err(|x| Erro::Regra(format!("Pedido fora do contrato v1: {x}")))
}

/// Marca o pedido resolvido.
async fn resolver(db: &Db, id: i64, resolucao: &str, texto: &str) -> Resultado<()> {
    let mut tx = db.begin().await?;
    Integracao::resolver(&mut tx, id, resolucao, texto).await?;
    eng_sistema::db::auditar_acao(&mut tx, "entrada_integracao", id, resolucao).await?;
    tx.commit().await?;
    Ok(())
}

/// O parceiro do cliente do pedido (cadastra se ainda não estiver).
async fn parceiro(db: &Db, c: &eng_protocolo::integracao_v1::ClienteV1) -> Resultado<i64> {
    let mut c = c.clone();
    // quem comprou é cliente, mesmo que o Eng CRM ainda não o marque assim
    c.cliente = true;
    entrada::cliente(db, &c)
        .await?
        .ok_or_else(|| Erro::Regra("Não consegui cadastrar o cliente".into()))
}

/// O contrato (rascunho) da venda fechada. Devolve o id do contrato.
pub async fn criar_contrato(db: &Db, id: i64, hoje: NaiveDate) -> Resultado<i64> {
    let e = pendente(db, id).await?;
    if e.tipo != "venda" {
        return Err(Erro::Regra("Contrato sai de uma venda fechada".into()));
    }
    let v: VendaV1 = dados(&e)?;
    let parceiro = parceiro(db, &v.cliente).await?;
    let servicos: Vec<(i64, i64)> = Integracao::vinculos(db, "servico").await?;
    let achar = |eng: i64| {
        servicos
            .iter()
            .find(|(e, _)| *e == eng)
            .map(|(_, erp)| *erp)
    };
    let d = modelo::contrato_da_venda(
        &v,
        parceiro,
        &achar,
        eng_erp_contrato::servico::novo(),
        hoje,
    );
    let c = eng_erp_contrato::servico::salvar(db, None, d).await?;
    Integracao::vincular(db, "oportunidade_contrato", v.oportunidade_id_eng, c.id).await?;
    resolver(
        db,
        id,
        &format!("contrato:{}", c.id),
        &format!("Contrato {} (rascunho)", c.codigo),
    )
    .await?;
    Ok(c.id)
}

/// A OS avulsa da venda fechada. Devolve o id da OS.
pub async fn criar_os(db: &Db, id: i64) -> Resultado<i64> {
    let e = pendente(db, id).await?;
    if e.tipo != "venda" {
        return Err(Erro::Regra("OS sai de uma venda fechada".into()));
    }
    let v: VendaV1 = dados(&e)?;
    let parceiro = parceiro(db, &v.cliente).await?;
    let d = modelo::os_da_venda(&v, parceiro, eng_erp_os::servico::nova());
    let o = eng_erp_os::servico::salvar(db, None, d).await?;
    Integracao::vincular(db, "oportunidade_os", v.oportunidade_id_eng, o.id).await?;
    resolver(db, id, &format!("os:{}", o.id), &format!("OS {}", o.codigo)).await?;
    Ok(o.id)
}

/// O orçamento (rascunho) do pedido "Orçar no ERP" (ou de uma venda, para refazer o preço): o
/// cliente, o serviço do catálogo pedido (com a composição de custo dele) e o que o cliente pediu.
/// Devolve o id do orçamento.
pub async fn criar_orcamento(db: &Db, id: i64) -> Resultado<i64> {
    let e = pendente(db, id).await?;
    if e.tipo != "orcar" {
        return Err(Erro::Regra(
            "Orçamento sai de um pedido \"Orçar no ERP\"".into(),
        ));
    }
    let o: OportunidadeV1 = dados(&e)?;
    let parceiro = parceiro(db, &o.cliente).await?;
    let mut d = eng_erp_orcamento::servico::novo(db).await?;
    d.parceiro_id = parceiro;
    d.titulo = o.titulo.clone();
    d.observacoes = Some(format!(
        "Pedido {} do Eng CRM{}",
        o.oportunidade_codigo,
        o.pedido
            .as_deref()
            .map(|p| format!(":\n{p}"))
            .unwrap_or_default()
    ));
    let servico = match o.servico_id_eng {
        Some(s) => Integracao::vinculo(db, "servico", s).await?,
        None => None,
    };
    let mut item = match servico {
        Some(s) => eng_erp_orcamento::servico::item_do_catalogo(db, s).await?,
        None => ItemOrcamento {
            descricao: o.servico_nome.clone().unwrap_or_else(|| o.titulo.clone()),
            quantidade: rust_decimal::Decimal::ONE,
            preco_unitario: o.valor_estimado,
            ..Default::default()
        },
    };
    // serviço sem preço no catálogo: começa pelo valor estimado da oportunidade (o engenheiro ajusta)
    if item.preco_unitario.is_none_or(|p| p.is_zero()) {
        item.preco_unitario = o.valor_estimado;
    }
    d.opcoes = vec![OpcaoOrcamento {
        nome: "Proposta".into(),
        recomendada: true,
        itens: vec![item],
    }];
    let orc = eng_erp_orcamento::servico::salvar(db, None, d).await?;
    Integracao::vincular(db, "oportunidade_orcamento", o.oportunidade_id_eng, orc.id).await?;
    resolver(
        db,
        id,
        &format!("orcamento:{}", orc.id),
        &format!("Orçamento {} (rascunho)", orc.codigo),
    )
    .await?;
    Ok(orc.id)
}

/// Descarta o pedido (ou dá ciência da perda), com o motivo.
pub async fn descartar(db: &Db, id: i64, motivo: &str) -> Resultado<()> {
    let e = pendente(db, id).await?;
    let motivo = motivo.trim();
    if motivo.is_empty() && e.tipo != "perda" {
        return Err(Erro::validacao("motivo", "Diga por que descartar"));
    }
    let (res, texto) = if e.tipo == "perda" {
        ("ciente", "Ciente")
    } else {
        ("descartado", motivo)
    };
    resolver(db, id, res, if motivo.is_empty() { texto } else { motivo }).await
}
