//! Modelos de documento de proposta: seções e condições por serviço (ou o padrão).

use super::modelo::{DadosModelo, ModeloProposta, PropostaCompleta};
use super::repositorio::{ModelosDeProposta, Propostas};
use super::{buscar, proposta_tx, ver};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{auditar, auditar_acao, Db};

/// Os modelos ativos, o padrão primeiro.
pub async fn modelos(db: &Db) -> Resultado<Vec<ModeloProposta>> {
    ModelosDeProposta::listar(db).await
}

/// Troca as seções e as condições do rascunho pelas do modelo.
pub async fn aplicar_modelo(db: &Db, id: i64, modelo_id: i64) -> Resultado<PropostaCompleta> {
    let mut tx = db.begin().await?;
    proposta_tx(&mut tx, id).await?.exigir_rascunho()?;
    let m = ModelosDeProposta::ativo(&mut tx, modelo_id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Modelo de proposta".into()))?;
    Propostas::aplicar_modelo(&mut tx, id, &m).await?;
    auditar_acao(&mut tx, "proposta", id, "aplicar_modelo").await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Cria ou edita um modelo; marcado como padrão, tira o padrão dos outros.
pub async fn modelo_salvar(
    db: &Db,
    id: Option<i64>,
    d: DadosModelo,
) -> Resultado<Vec<ModeloProposta>> {
    let m = d.conferir()?;
    let mut tx = db.begin().await?;
    if m.padrao {
        ModelosDeProposta::tirar_padrao(&mut tx).await?;
    }
    let mid = match id {
        None => ModelosDeProposta::inserir(&mut tx, &m).await?,
        Some(i) => {
            if !ModelosDeProposta::atualizar(&mut tx, i, &m).await? {
                return Err(Erro::NaoEncontrado("Modelo de proposta".into()));
            }
            i
        }
    };
    auditar(
        &mut tx,
        "modelo_proposta",
        mid,
        if id.is_some() { "editar" } else { "criar" },
        None::<&()>,
        Some(&serde_json::json!({ "nome": m.nome })),
    )
    .await?;
    tx.commit().await?;
    modelos(db).await
}

/// Arquiva o modelo (continua guardado).
pub async fn modelo_arquivar(db: &Db, id: i64) -> Resultado<Vec<ModeloProposta>> {
    let mut tx = db.begin().await?;
    if !ModelosDeProposta::marcar_arquivado(&mut tx, id).await? {
        return Err(Erro::NaoEncontrado("Modelo de proposta".into()));
    }
    auditar_acao(&mut tx, "modelo_proposta", id, "arquivar").await?;
    tx.commit().await?;
    modelos(db).await
}

/// Guarda as seções e condições desta proposta como um modelo novo.
pub async fn salvar_como_modelo(
    db: &Db,
    id: i64,
    nome: String,
    servico_id: Option<i64>,
) -> Resultado<Vec<ModeloProposta>> {
    let p = buscar(db, id).await?;
    modelo_salvar(
        db,
        None,
        DadosModelo {
            nome,
            servico_id,
            secoes: p.secoes.0,
            parcelas: p.parcelas.0,
            condicoes_pagamento: p.condicoes_pagamento,
            prazo_execucao: p.prazo_execucao,
            observacoes: p.observacoes,
            padrao: false,
        },
    )
    .await
}
