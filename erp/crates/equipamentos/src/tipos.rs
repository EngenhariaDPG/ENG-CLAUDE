//! A personalização (F8-R09) para as telas: os tipos de equipamento (com os campos próprios, o
//! checklist modelo e a periodicidade padrão) e os ajustes das inspeções (o aviso e o relatório).
//! Toda gravação é auditada na mesma transação.

use crate::modelo::{self, Ajustes, DadosTipo};
use crate::repositorio::{LinhaAjustes, LinhaTipo, Tipos};
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::Db;
use serde::Serialize;
use ts_rs::TS;

/// Um tipo de equipamento para a tela.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct TipoEquipamento {
    /// Id.
    pub id: i64,
    /// A ficha.
    pub dados: DadosTipo,
    /// Quantos equipamentos em uso são deste tipo.
    pub equipamentos: i64,
    /// Arquivado.
    pub arquivado: bool,
}

/// O tipo para a tela.
pub(crate) fn para_tela(l: &LinhaTipo) -> Resultado<TipoEquipamento> {
    Ok(TipoEquipamento {
        id: l.id,
        dados: l.dados()?,
        equipamentos: l.equipamentos,
        arquivado: l.arquivado_em.is_some(),
    })
}

/// Os tipos em uso (ou os arquivados).
pub async fn listar(db: &Db, arquivados: bool) -> Resultado<Vec<TipoEquipamento>> {
    Tipos::listar(db, arquivados)
        .await?
        .iter()
        .map(para_tela)
        .collect()
}

/// Grava o tipo (sem `id`, cria). O nome não se repete entre os tipos em uso.
pub async fn salvar(db: &Db, id: Option<i64>, dados: DadosTipo) -> Resultado<TipoEquipamento> {
    let d = modelo::conferir_tipo(dados)?;
    let mut tx = db.begin().await?;
    if Tipos::nome_usado(&mut tx, &d.nome, id).await? {
        return Err(Erro::validacao("nome", "Já existe um tipo com este nome"));
    }
    // o modelo escolhido existe e está em uso (F11-R02)
    if let Some(m) = d.modelo_id {
        if !crate::modelos_repositorio::Modelos::em_uso(&mut tx, m).await? {
            return Err(Erro::validacao(
                "modelo_id",
                "Escolha um modelo de checklist em uso",
            ));
        }
    }
    let id = match id {
        None => {
            let id = Tipos::gravar(&mut tx, None, &d).await?;
            auditar::<(), _>(&mut tx, "equipamento_tipo", id, "criar", None, Some(&d)).await?;
            id
        }
        Some(id) => {
            let antigo = Tipos::travar(&mut tx, id).await?.dados()?;
            Tipos::gravar(&mut tx, Some(id), &d).await?;
            auditar(
                &mut tx,
                "equipamento_tipo",
                id,
                "editar",
                Some(&antigo),
                Some(&d),
            )
            .await?;
            id
        }
    };
    tx.commit().await?;
    para_tela(&Tipos::buscar(db, id).await?)
}

/// Arquiva (ou desarquiva) o tipo. Um tipo com equipamentos em uso fica.
pub async fn arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<TipoEquipamento> {
    let mut tx = db.begin().await?;
    let l = Tipos::travar(&mut tx, id).await?;
    if arquivar && l.equipamentos > 0 {
        return Err(Erro::Regra(format!(
            "{} equipamento(s) em uso são deste tipo: mude o tipo deles antes",
            l.equipamentos
        )));
    }
    if !arquivar && Tipos::nome_usado(&mut tx, &l.dados()?.nome, Some(id)).await? {
        return Err(Erro::Regra("Já existe um tipo em uso com este nome".into()));
    }
    Tipos::arquivar(&mut tx, id, arquivar).await?;
    let acao = if arquivar { "arquivar" } else { "desarquivar" };
    auditar::<(), ()>(&mut tx, "equipamento_tipo", id, acao, None, None).await?;
    tx.commit().await?;
    para_tela(&Tipos::buscar(db, id).await?)
}

/// Os ajustes das inspeções.
pub async fn ajustes(db: &Db) -> Resultado<Ajustes> {
    LinhaAjustes::ler(db).await
}

/// Grava os ajustes das inspeções.
pub async fn salvar_ajustes(db: &Db, a: Ajustes) -> Resultado<Ajustes> {
    let a = modelo::conferir_ajustes(a)?;
    let mut tx = db.begin().await?;
    let antes = LinhaAjustes::travar(&mut tx).await?;
    LinhaAjustes::gravar(&mut tx, &a).await?;
    auditar(
        &mut tx,
        "equipamento_ajuste",
        1,
        "editar",
        Some(&antes),
        Some(&a),
    )
    .await?;
    tx.commit().await?;
    Ok(a)
}
