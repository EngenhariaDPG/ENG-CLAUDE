//! O que chega do Eng CRM: o cliente vira (ou atualiza) o parceiro ligado a ele — pelo vínculo ou,
//! na primeira vez, pelo CNPJ; o serviço vira (ou atualiza) o do catálogo; a venda fechada, a
//! oportunidade perdida e o pedido "Orçar no ERP" vão para a caixa de entrada. Receber o mesmo aviso
//! duas vezes não faz mal: os dados gravam por cima.

use crate::modelo;
use crate::repositorio::{Integracao, NovaEntrada};
use eng_erp_cadastro::parceiro::{self, repositorio::Parceiros};
use eng_erp_catalogo::servico;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::texto::so_digitos;
use eng_protocolo::integracao_v1::{
    ClienteV1, EventoV1, OportunidadeV1, PerdaV1, ServicoV1, VendaV1,
};
use eng_sistema::db::Db;
use serde_json::Value;

/// O parceiro do cliente do Eng CRM: atualiza o ligado; sem vínculo, liga ao do mesmo CNPJ ou
/// cadastra — só se for cliente ou fornecedor lá (contato de prospecção não entra no ERP).
/// Devolve o id do parceiro, se houver.
pub async fn cliente(db: &Db, c: &ClienteV1) -> Resultado<Option<i64>> {
    let ligado = Integracao::vinculo(db, "cliente", c.id_eng).await?;
    let mesmo_doc = match (ligado, c.cnpj.as_deref().map(so_digitos)) {
        (None, Some(doc)) if !doc.is_empty() => {
            Parceiros::por_documento(db, &doc).await?.map(|x| x.0)
        }
        _ => None,
    };
    let id = ligado.or(mesmo_doc);
    if id.is_none() && !(c.cliente || c.fornecedor) {
        return Ok(None);
    }
    let atual = match id {
        Some(id) => match parceiro::ver(db, id).await {
            Ok(p) => Some(p.dados),
            // o parceiro ligado sumiu (não deveria): cadastra de novo
            Err(_) => None,
        },
        None => None,
    };
    let id = if atual.is_some() { id } else { None };
    let dados = modelo::parceiro_de(c, atual.as_ref());
    if atual.as_ref() == Some(&dados) {
        // nada mudou: não grava (nem audita) de novo
        if let Some(id) = id {
            Integracao::vincular(db, "cliente", c.id_eng, id).await?;
        }
        return Ok(id);
    }
    let p = match parceiro::salvar(db, id, dados.clone()).await {
        // CNPJ inválido no Eng CRM não impede o cadastro: entra sem o documento
        Err(Erro::Validacao { campo, .. }) if campo == "documento" => {
            parceiro::salvar(
                db,
                id,
                eng_erp_cadastro::parceiro::modelo::DadosParceiro {
                    documento: None,
                    ..dados
                },
            )
            .await?
        }
        outro => outro?,
    };
    Integracao::vincular(db, "cliente", c.id_eng, p.id).await?;
    Ok(Some(p.id))
}

/// O serviço do catálogo ligado ao do Eng CRM (cadastra na primeira vez). Devolve o id.
pub async fn servico(db: &Db, s: &ServicoV1) -> Resultado<i64> {
    let ligado = Integracao::vinculo(db, "servico", s.id_eng).await?;
    let atual = match ligado {
        Some(id) => servico::ver(db, id).await.ok().map(|x| x.dados),
        None => None,
    };
    let id = if atual.is_some() { ligado } else { None };
    let dados = modelo::servico_de(s, atual.as_ref());
    if atual.as_ref() == Some(&dados) {
        return Ok(id.unwrap_or_default());
    }
    let novo = servico::salvar(db, id, dados).await?;
    Integracao::vincular(db, "servico", s.id_eng, novo.id).await?;
    Ok(novo.id)
}

/// O nome do cliente para a caixa de entrada.
fn nome(c: &ClienteV1) -> String {
    c.nome_fantasia
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| c.razao_social.clone())
}

/// A venda fechada: o cliente entra no cadastro e a venda na caixa de entrada. Se a oportunidade já
/// foi orçada aqui ("Orçar no ERP"), a venda só confirma o que o ERP já tem: fica resolvida.
async fn venda(db: &Db, v: VendaV1, dados: &Value) -> Resultado<()> {
    cliente(db, &v.cliente).await?;
    let id = Integracao::receber(
        db,
        &NovaEntrada {
            tipo: "venda",
            oportunidade_id_eng: v.oportunidade_id_eng,
            oportunidade_codigo: &v.oportunidade_codigo,
            titulo: &v.titulo,
            cliente: &nome(&v.cliente),
            valor: Some(v.valor),
            dados,
        },
    )
    .await?;
    if Integracao::vinculo(db, "oportunidade_orcamento", v.oportunidade_id_eng)
        .await?
        .is_some()
    {
        let mut tx = db.begin().await?;
        let e = Integracao::travar_entrada(&mut tx, id).await?;
        if e.resolvido_em.is_none() {
            Integracao::resolver(
                &mut tx,
                id,
                "ja_orcado",
                "A proposta foi feita e aceita aqui no ERP",
            )
            .await?;
        }
        tx.commit().await?;
    }
    Ok(())
}

/// A oportunidade perdida (para saber; o engenheiro dá ciência).
async fn perda(db: &Db, p: PerdaV1, dados: &Value) -> Resultado<()> {
    let cliente = match Integracao::vinculo(db, "cliente", p.cliente_id_eng).await? {
        Some(id) => parceiro::ver(db, id)
            .await
            .map(|x| x.dados.nome)
            .unwrap_or_default(),
        None => String::new(),
    };
    let motivo = p.motivo.clone().unwrap_or_else(|| "sem motivo".into());
    Integracao::receber(
        db,
        &NovaEntrada {
            tipo: "perda",
            oportunidade_id_eng: p.oportunidade_id_eng,
            oportunidade_codigo: &p.oportunidade_codigo,
            titulo: &format!("Perdida: {motivo}"),
            cliente: if cliente.is_empty() {
                "Cliente do Eng CRM"
            } else {
                &cliente
            },
            valor: None,
            dados,
        },
    )
    .await?;
    Ok(())
}

/// O pedido "Orçar no ERP": o cliente entra no cadastro e o pedido na caixa de entrada.
async fn orcar(db: &Db, o: OportunidadeV1, dados: &Value) -> Resultado<()> {
    cliente(db, &o.cliente).await?;
    Integracao::receber(
        db,
        &NovaEntrada {
            tipo: "orcar",
            oportunidade_id_eng: o.oportunidade_id_eng,
            oportunidade_codigo: &o.oportunidade_codigo,
            titulo: &o.titulo,
            cliente: &nome(&o.cliente),
            valor: o.valor_estimado,
            dados,
        },
    )
    .await?;
    Ok(())
}

/// Os dados do aviso no tipo do contrato v1.
fn json<T: serde::de::DeserializeOwned>(v: &Value) -> Resultado<T> {
    serde_json::from_value(v.clone())
        .map_err(|e| Erro::Regra(format!("Aviso do Eng CRM fora do contrato v1: {e}")))
}

/// Aplica um aviso do Eng CRM. Aviso sem dados (o registro não existe mais lá) ou de tipo que o
/// ERP não conhece é deixado de lado.
pub async fn evento(db: &Db, e: &EventoV1) -> Resultado<()> {
    let Some(d) = e.dados.as_ref() else {
        return Ok(());
    };
    match e.tipo.as_str() {
        "cliente" => cliente(db, &json(d)?).await.map(|_| ()),
        "servico" => servico(db, &json(d)?).await.map(|_| ()),
        "venda" => venda(db, json(d)?, d).await,
        "oportunidade_perdida" => perda(db, json(d)?, d).await,
        "orcar" => orcar(db, json(d)?, d).await,
        _ => Ok(()),
    }
}
