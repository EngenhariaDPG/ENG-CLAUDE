//! Qualificação (ADR 0032, fase 3 do Eng como apoiador de vendas): a ficha de cada oportunidade —
//! por que compra agora, até quando, quem decide, verba, concorrentes, tamanho —, o roteiro da
//! visita técnica (o checklist do serviço no catálogo) e as objeções com a resposta sugerida. A
//! nota (0 a 100) mostra o que falta saber antes de gastar tempo com a proposta.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | a ficha, o roteiro, as objeções, a nota e as respostas |
//! | repositório | [`repositorio`] | todo o SQL ([`Qualificacoes`]) |
//! | serviço | este arquivo | ver, gravar, registrar objeção |

pub mod modelo;
pub mod repositorio;

pub use modelo::{
    DadosQualificacao, FichaQualificacao, MotivoCompra, Objecao, PassoRoteiro, Qualificacao,
    RespostaObjecao, TipoObjecao, Verba, RESPOSTAS,
};
pub use repositorio::Qualificacoes;

use crate::crm::{self, Atividades, TipoAtividade};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::{self, auditar, Db};
use sqlx::types::Json;

/// O roteiro da visita a partir do checklist do serviço da oportunidade.
async fn roteiro_do_catalogo(db: &Db, oportunidade_id: i64) -> Resultado<Vec<PassoRoteiro>> {
    let op = crm::op_buscar(db, oportunidade_id).await?;
    let Some(s) = op.servico_id else {
        return Ok(vec![]);
    };
    Ok(crate::catalogo::buscar(db, s)
        .await?
        .checklist_padrao
        .0
        .into_iter()
        .map(|item| PassoRoteiro {
            item,
            ..Default::default()
        })
        .collect())
}

/// A ficha da oportunidade (vazia se ainda não foi preenchida), a nota, o que falta e as
/// respostas para as objeções.
pub async fn ver(db: &Db, oportunidade_id: i64) -> Resultado<FichaQualificacao> {
    let mut ficha = match Qualificacoes::ler(db, oportunidade_id).await? {
        Some(q) => q,
        None => Qualificacao {
            oportunidade_id,
            ..Default::default()
        },
    };
    if ficha.roteiro.0.is_empty() {
        ficha.roteiro = Json(roteiro_do_catalogo(db, oportunidade_id).await?);
    }
    let (nota, falta) = ficha.nota();
    Ok(FichaQualificacao {
        ficha,
        nota,
        falta,
        respostas: RESPOSTAS
            .iter()
            .map(|(tipo, rotulo, resposta)| RespostaObjecao {
                tipo: *tipo,
                rotulo,
                resposta,
            })
            .collect(),
    })
}

/// Texto limpo (vazio vira `None`), cortado.
fn limpo(s: &Option<String>, max: usize) -> Option<String> {
    db::opcional(s).map(|x| x.chars().take(max).collect())
}

/// Grava a ficha (auditada). O roteiro que não vier fica como está (ou o do catálogo).
pub async fn salvar(
    db: &Db,
    oportunidade_id: i64,
    d: DadosQualificacao,
) -> Resultado<FichaQualificacao> {
    crm::op_buscar(db, oportunidade_id).await?;
    let d = DadosQualificacao {
        motivo_detalhe: limpo(&d.motivo_detalhe, 300),
        decisor: limpo(&d.decisor, 150),
        concorrentes: limpo(&d.concorrentes, 300),
        tamanho: limpo(&d.tamanho, 300),
        visita_obs: db::opcional(&d.visita_obs),
        ..d
    };
    let roteiro: Vec<PassoRoteiro> = match &d.roteiro {
        Some(r) => r
            .iter()
            .filter(|p| !p.item.trim().is_empty())
            .map(|p| PassoRoteiro {
                item: p.item.trim().chars().take(200).collect(),
                feito: p.feito,
                obs: limpo(&p.obs, 500),
            })
            .collect(),
        None => roteiro_do_catalogo(db, oportunidade_id).await?,
    };
    let mut tx = db.begin().await?;
    let antes = Qualificacoes::travar(&mut tx, oportunidade_id).await?;
    Qualificacoes::gravar(&mut tx, oportunidade_id, &d, &roteiro).await?;
    let depois = Qualificacoes::travar(&mut tx, oportunidade_id).await?;
    // a nota da ficha entra na probabilidade da oportunidade (no estágio em que ela está)
    crm::Oportunidades::gravar_nota(&mut tx, oportunidade_id, depois.nota().0).await?;
    auditar(
        &mut tx,
        "qualificacao",
        oportunidade_id,
        "editar",
        Some(&antes),
        Some(&depois),
    )
    .await?;
    tx.commit().await?;
    ver(db, oportunidade_id).await
}

/// Registra uma objeção do cliente (fica na ficha e na história da empresa).
pub async fn objecao(
    db: &Db,
    oportunidade_id: i64,
    tipo: TipoObjecao,
    texto: Option<String>,
) -> Resultado<FichaQualificacao> {
    let op = crm::op_buscar(db, oportunidade_id).await?;
    let texto = limpo(&texto, 500);
    let rotulo = RESPOSTAS
        .iter()
        .find(|(t, _, _)| *t == tipo)
        .map(|(_, r, _)| *r)
        .unwrap_or("Objeção");
    let mut tx = db.begin().await?;
    let mut q = Qualificacoes::travar(&mut tx, oportunidade_id).await?;
    q.objecoes.0.push(Objecao {
        tipo,
        texto: texto.clone(),
        em: db::agora(),
    });
    Qualificacoes::gravar_objecoes(&mut tx, oportunidade_id, &q.objecoes.0).await?;
    Atividades::inserir(
        &mut tx,
        op.empresa_id,
        Some(oportunidade_id),
        None,
        TipoAtividade::Nota,
        &format!(
            "Objeção: {rotulo}{}",
            texto.map(|t| format!(" — {t}")).unwrap_or_default()
        ),
        db::agora(),
        true,
    )
    .await?;
    auditar(
        &mut tx,
        "qualificacao",
        oportunidade_id,
        "objecao",
        None::<&()>,
        Some(&tipo),
    )
    .await?;
    tx.commit().await?;
    ver(db, oportunidade_id).await
}
