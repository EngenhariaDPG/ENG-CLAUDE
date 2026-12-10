//! Os temas do Denys para o relatório (fase 11, F11-R07): a cor principal e a letra dos títulos, dos subtítulos e do
//! texto comum, guardados com um nome para usar em vários modelos. A tela junta estes com os temas prontos. Toda
//! gravação é auditada na mesma transação; nada é apagado (o tema arquivado volta pelo "desarquivar").

use crate::modelos_repositorio::{LinhaTema, Temas};
use eng_erp_inspecao_base::pdf::layout::TemaRelatorio;
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::Db;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Um tema do Denys para a tela.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct TemaGuardado {
    /// Id.
    pub id: i64,
    /// O nome ("Laudos da JF").
    pub nome: String,
    /// A cor principal e a letra de cada parte.
    pub dados: TemaRelatorio,
    /// Arquivado.
    pub arquivado: bool,
}

fn para_tela(l: &LinhaTema) -> TemaGuardado {
    TemaGuardado {
        id: l.id,
        nome: l.nome.clone(),
        dados: l.dados.0.clone(),
        arquivado: l.arquivado_em.is_some(),
    }
}

/// Os temas em uso (ou os arquivados).
pub async fn listar(db: &Db, arquivados: bool) -> Resultado<Vec<TemaGuardado>> {
    Ok(Temas::listar(db, arquivados)
        .await?
        .iter()
        .map(para_tela)
        .collect())
}

/// Grava o tema (sem `id`, cria). O nome não se repete entre os temas em uso.
pub async fn salvar(
    db: &Db,
    id: Option<i64>,
    nome: &str,
    dados: TemaRelatorio,
) -> Resultado<TemaGuardado> {
    let nome: String = nome.trim().chars().take(60).collect();
    if nome.is_empty() {
        return Err(Erro::validacao("nome", "Dê um nome ao tema"));
    }
    let d = dados.conferir()?;
    let mut tx = db.begin().await?;
    if Temas::nome_usado(&mut tx, &nome, id).await? {
        return Err(Erro::validacao("nome", "Já existe um tema com este nome"));
    }
    let registro = serde_json::json!({ "nome": nome, "dados": d });
    let id = match id {
        None => {
            let id = Temas::gravar(&mut tx, None, &nome, &d).await?;
            auditar::<(), _>(
                &mut tx,
                "equipamento_tema",
                id,
                "criar",
                None,
                Some(&registro),
            )
            .await?;
            id
        }
        Some(id) => {
            let antes = Temas::travar(&mut tx, id).await?;
            let antes = serde_json::json!({ "nome": antes.nome, "dados": antes.dados.0 });
            Temas::gravar(&mut tx, Some(id), &nome, &d).await?;
            auditar(
                &mut tx,
                "equipamento_tema",
                id,
                "editar",
                Some(&antes),
                Some(&registro),
            )
            .await?;
            id
        }
    };
    let l = Temas::travar(&mut tx, id).await?;
    tx.commit().await?;
    Ok(para_tela(&l))
}

/// Arquiva (ou desarquiva) o tema. Os modelos que usaram o tema guardam a cópia das cores e das letras.
pub async fn arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<TemaGuardado> {
    let mut tx = db.begin().await?;
    let l = Temas::travar(&mut tx, id).await?;
    if !arquivar && Temas::nome_usado(&mut tx, &l.nome, Some(id)).await? {
        return Err(Erro::Regra("Já existe um tema em uso com este nome".into()));
    }
    Temas::arquivar(&mut tx, id, arquivar).await?;
    let acao = if arquivar { "arquivar" } else { "desarquivar" };
    auditar::<(), ()>(&mut tx, "equipamento_tema", id, acao, None, None).await?;
    let l = Temas::travar(&mut tx, id).await?;
    tx.commit().await?;
    Ok(para_tela(&l))
}
