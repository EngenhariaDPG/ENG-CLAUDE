//! Motivos de compra: por que alguém compra o serviço, com a força (1–5) do tipo.

use super::repositorio::Motivos;
use chrono::NaiveDateTime;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{self, auditar, obrigatorio, Db};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use ts_rs::TS;

enum_texto!(
    /// Por que alguém compra o serviço. A força (1–5) vem do tipo.
    TipoMotivo {
        ObrigacaoFiscalizada => "obrigacao_fiscalizada",
        ExigenciaTerceiro => "exigencia_terceiro",
        Evento => "evento",
        GanhoDinheiro => "ganho_dinheiro",
        ObrigacaoSemFiscalizacao => "obrigacao_sem_fiscalizacao",
        SeriaBom => "seria_bom",
    }
);

impl TipoMotivo {
    /// A força (1–5) do tipo.
    pub fn forca_padrao(&self) -> i16 {
        match self {
            TipoMotivo::ObrigacaoFiscalizada => 5,
            TipoMotivo::ExigenciaTerceiro | TipoMotivo::Evento => 4,
            TipoMotivo::GanhoDinheiro => 3,
            TipoMotivo::ObrigacaoSemFiscalizacao => 2,
            TipoMotivo::SeriaBom => 1,
        }
    }

    /// O nome do tipo para a tela.
    pub fn rotulo(&self) -> &'static str {
        match self {
            TipoMotivo::ObrigacaoFiscalizada => "Obrigação fiscalizada",
            TipoMotivo::ExigenciaTerceiro => "Exigência de terceiro",
            TipoMotivo::Evento => "Evento",
            TipoMotivo::GanhoDinheiro => "Ganho de dinheiro",
            TipoMotivo::ObrigacaoSemFiscalizacao => "Obrigação sem fiscalização",
            TipoMotivo::SeriaBom => "Seria bom ter",
        }
    }

    fn exige_referencia(&self) -> bool {
        matches!(
            self,
            TipoMotivo::ObrigacaoFiscalizada
                | TipoMotivo::ExigenciaTerceiro
                | TipoMotivo::ObrigacaoSemFiscalizacao
        )
    }
}

/// Um motivo de compra (com os serviços a que se liga).
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Motivo {
    /// Identificador no banco.
    pub id: i64,
    /// Tipo do motivo (norma, fiscalização, dor, oportunidade…)
    #[ts(as = "TipoMotivo")]
    pub tipo: String,
    /// O motivo.
    pub descricao: String,
    /// Referência (norma, artigo, notícia)
    pub referencia: Option<String>,
    /// Força do motivo (1 fraco a 5 obrigatório)
    pub forca: i16,
    /// De onde veio: `engenheiro` ou `ia`
    pub origem: String,
    /// Quando foi arquivado (`None` = ativo).
    pub arquivado_em: Option<NaiveDateTime>,
    /// Serviços do catálogo que atendem o motivo (ids)
    #[sqlx(skip)]
    pub servicos: Vec<i64>,
}

/// O que a tela manda para criar ou editar um motivo.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosMotivo {
    /// Tipo do motivo.
    pub tipo: Option<TipoMotivo>,
    /// O motivo.
    #[ts(optional = nullable, as = "Option<String>")]
    pub descricao: String,
    /// Referência.
    pub referencia: Option<String>,
    /// Padrão: a força do tipo. Pode ser menor, nunca maior.
    pub forca: Option<i16>,
    /// Serviços do catálogo (ids)
    pub servicos: Option<Vec<i64>>,
    /// "engenheiro" (padrão) ou "ia".
    pub origem: Option<String>,
}

/// Força efetiva: a do tipo (ou menor, se o engenheiro quiser); obrigação ou
/// exigência sem referência (norma, lei, contrato) vale no máximo 2.
pub fn forca_efetiva(tipo: TipoMotivo, pedida: Option<i16>, referencia: Option<&str>) -> i16 {
    let mut f = pedida
        .unwrap_or(tipo.forca_padrao())
        .clamp(1, tipo.forca_padrao());
    if tipo.exige_referencia() && referencia.map(|r| r.trim().is_empty()).unwrap_or(true) {
        f = f.min(2);
    }
    f
}

/// Os motivos de compra com os serviços.
pub async fn motivos_listar(db: &Db, incluir_arquivados: bool) -> Resultado<Vec<Motivo>> {
    let mut v = Motivos::listar(db, incluir_arquivados).await?;
    let links = Motivos::servicos(db).await?;
    for m in v.iter_mut() {
        m.servicos = links.iter().filter(|l| l.0 == m.id).map(|l| l.1).collect();
    }
    Ok(v)
}

/// Cria ou edita o motivo (descrição sem repetir) e troca os serviços, se vierem.
pub async fn motivo_salvar(db: &Db, id: Option<i64>, d: DadosMotivo) -> Resultado<Motivo> {
    let tipo = d
        .tipo
        .ok_or_else(|| Erro::validacao("tipo", "Escolha o tipo do motivo"))?;
    let descricao = obrigatorio("descricao", "Descrição", &d.descricao)?;
    if let Some((_, existente)) =
        eng_base::cadastros::nome_existente(db, "motivo_compra", "descricao", &descricao, id, false)
            .await?
    {
        return Err(eng_base::cadastros::ja_existe(
            "descricao",
            "o motivo",
            &existente,
        ));
    }
    let referencia = db::opcional(&d.referencia);
    let forca = forca_efetiva(tipo, d.forca, referencia.as_deref());
    let origem = if d.origem.as_deref() == Some("ia") {
        "ia"
    } else {
        "engenheiro"
    };
    let mut tx = db.begin().await?;
    let id = match id {
        None => {
            Motivos::inserir(
                &mut tx,
                tipo,
                &descricao,
                referencia.as_deref(),
                forca,
                origem,
            )
            .await?
        }
        Some(id) => {
            // editar um motivo da base ou da IA o torna do engenheiro
            Motivos::atualizar(&mut tx, id, tipo, &descricao, referencia.as_deref(), forca).await?;
            id
        }
    };
    if let Some(servs) = &d.servicos {
        eng_crm::catalogo::trocar_servicos_do_motivo_tx(&mut tx, id, servs).await?;
    }
    auditar(
        &mut tx,
        "motivo_compra",
        id,
        "salvar",
        None::<&()>,
        Some(&json!({ "descricao": descricao, "forca": forca })),
    )
    .await?;
    tx.commit().await?;
    motivos_listar(db, true)
        .await?
        .into_iter()
        .find(|m| m.id == id)
        .ok_or_else(|| Erro::NaoEncontrado("Motivo".into()))
}

/// Arquiva o motivo.
pub async fn motivo_arquivar(db: &Db, id: i64) -> Resultado<()> {
    eng_sistema::db::arquivar(db, "motivo_compra", id).await
}
