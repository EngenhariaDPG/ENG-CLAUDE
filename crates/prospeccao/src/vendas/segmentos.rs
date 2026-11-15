//! Segmentos: os públicos das hipóteses (filtros sobre a base da Receita).

use super::repositorio::{Hipoteses, Segmentos};
use crate::campanha::{self, Filtros};
use chrono::NaiveDateTime;
use eng_base::cadastros::SetorMudou;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::evento::Reacao;
use eng_sistema::db::{auditar, obrigatorio, Db, Tx};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::types::Json;
use sqlx::FromRow;
use ts_rs::TS;

/// Um segmento: o público (filtros) de uma hipótese.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Segmento {
    /// Identificador no banco.
    pub id: i64,
    /// Nome do segmento.
    pub nome: String,
    /// O público na base da Receita.
    #[ts(as = "Filtros")]
    pub filtros: Json<Filtros>,
    /// Quando foi arquivado (`None` = ativo).
    pub arquivado_em: Option<NaiveDateTime>,
}

/// O que a tela manda para criar ou editar um segmento.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosSegmento {
    /// Nome do segmento.
    #[ts(optional = nullable, as = "Option<String>")]
    pub nome: String,
    /// O público na base da Receita.
    #[ts(optional = nullable, as = "Option<Filtros>")]
    pub filtros: Filtros,
}

/// Reação a [`SetorMudou`]: as hipóteses dos segmentos que usam o setor perdem o tamanho medido
/// (são medidas de novo).
pub fn ao_mudar_setor<'a>(tx: &'a mut Tx<'_>, e: &'a SetorMudou) -> Reacao<'a> {
    Box::pin(async move { Hipoteses::esquecer_tamanho_do_setor(tx, e.setor_id).await })
}

/// Os segmentos ativos.
pub async fn segmentos_listar(db: &Db) -> Resultado<Vec<Segmento>> {
    Segmentos::listar(db).await
}

/// O segmento `id`.
pub async fn segmento_buscar(db: &Db, id: i64) -> Resultado<Segmento> {
    Segmentos::buscar(db, id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Segmento".into()))
}

/// Cria ou edita o segmento (nome sem repetir); mudar os filtros apaga o tamanho medido das hipóteses.
pub async fn segmento_salvar(db: &Db, id: Option<i64>, d: DadosSegmento) -> Resultado<Segmento> {
    let nome = obrigatorio("nome", "Nome", &d.nome)?;
    let filtros = d.filtros.preparar(db, true).await?;
    if let Some((_, existente)) =
        eng_base::cadastros::nome_existente(db, "segmento", "nome", &nome, id, true).await?
    {
        return Err(eng_base::cadastros::ja_existe(
            "nome",
            "o segmento",
            &existente,
        ));
    }
    let mut tx = db.begin().await?;
    let id = match id {
        None => Segmentos::inserir(&mut tx, &nome, &filtros).await?,
        Some(id) => {
            Segmentos::atualizar(&mut tx, id, &nome, &filtros).await?;
            // tamanho das hipóteses deste segmento precisa ser medido de novo
            Hipoteses::esquecer_tamanho_do_segmento(&mut tx, id).await?;
            id
        }
    };
    auditar(
        &mut tx,
        "segmento",
        id,
        "salvar",
        None::<&()>,
        Some(&json!({ "nome": nome })),
    )
    .await?;
    tx.commit().await?;
    segmento_buscar(db, id).await
}

/// Arquiva o segmento.
pub async fn segmento_arquivar(db: &Db, id: i64) -> Resultado<()> {
    eng_sistema::db::arquivar(db, "segmento", id).await
}

/// Quantas empresas do segmento ainda podem ser abordadas (sem clientes e sem "não contatar").
pub async fn segmento_tamanho(db: &Db, f: &Filtros) -> Resultado<campanha::Contagem> {
    let mut f = f.clone();
    f.excluir_clientes = true;
    f.excluir_outras_campanhas = false;
    campanha::contar(db, f).await
}
