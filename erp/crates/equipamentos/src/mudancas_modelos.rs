//! O que o Eng Campo cria nos modelos e nos laudos (fase 16), ao aceitar em "Vindos do celular":
//!
//! - `modelo_novo` (F16-R03): o modelo de checklist do celular, do zero ou de um modelo pronto. O nome que já existe
//!   ganha um número ("Elevador (2)"); "É o mesmo que" liga a um modelo do ERP sem criar.
//! - `modelo_editado` (F16-R03): a correção do modelo inteiro (o modelo pronto de origem não muda).
//! - `tipo_novo` (F16-R03): o tipo de equipamento, em geral com o modelo novo (o id provisório dele é resolvido).
//! - `laudo` (F16-R02): o laudo da inspeção já gravada; o ERP dá o número LAU (ou faz a revisão nova).
//!
//! Tudo na transação da importação, com a auditoria, pelas mesmas regras das telas do ERP.

use crate::inspecoes_repositorio::Inspecoes;
use crate::modelo::{conferir_tipo, DadosTipo};
use crate::modelos::livre;
use crate::modelos_repositorio::Modelos;
use crate::mudancas::Mudanca;
use crate::mudancas_aplicar::{resolver, Contexto};
use crate::repositorio::Tipos;
use eng_erp_inspecao_base::modelo_checklist::{conferir_modelo, DadosModelo};
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;

/// Aplica a mudança do modelo, do tipo ou do laudo. Devolve o id gravado no ERP.
pub(crate) async fn aplicar(
    tx: &mut Tx<'_>,
    m: &Mudanca,
    mesmo_que: Option<i64>,
    ctx: &Contexto,
) -> Resultado<i64> {
    match (m, mesmo_que) {
        (Mudanca::ModeloNovo { .. }, Some(id)) => Modelos::travar(tx, id).await.map(|l| l.id),
        (Mudanca::ModeloNovo { dados, pronto, .. }, None) => {
            modelo_novo(tx, dados, pronto.as_deref()).await
        }
        (Mudanca::ModeloEditado { modelo, dados }, _) => {
            let id = resolver(tx, *modelo).await?;
            modelo_corrigido(tx, id, dados).await
        }
        (Mudanca::TipoNovo { .. }, Some(id)) => Tipos::travar(tx, id).await.map(|t| t.id),
        (Mudanca::TipoNovo { dados, .. }, None) => tipo_novo(tx, dados).await,
        (
            Mudanca::Laudo {
                inspecao_uuid,
                dados,
                ..
            },
            _,
        ) => {
            let id = Inspecoes::por_uuid(tx, inspecao_uuid.trim())
                .await?
                .ok_or_else(|| {
                    Erro::Regra(
                        "A inspeção do laudo ainda não entrou no ERP: aceite-a antes".into(),
                    )
                })?;
            let l = crate::laudos::emitir_na_transacao(tx, &ctx.db, id, dados.clone()).await?;
            Ok(l.id)
        }
        _ => Err(Erro::Regra(
            "Não é um modelo, um tipo ou um laudo do celular".into(),
        )),
    }
}

/// Cria o modelo do celular (um nome livre, sem o " (pronto)" do fim), com a auditoria.
async fn modelo_novo(tx: &mut Tx<'_>, dados: &DadosModelo, pronto: Option<&str>) -> Resultado<i64> {
    let mut d = conferir_modelo(dados.clone())?;
    d.nome = livre(tx, d.nome.trim_end_matches(" (pronto)"), false).await?;
    let id = Modelos::gravar(tx, None, &d, pronto).await?;
    auditar::<(), _>(tx, "equipamento_modelo", id, "criar", None, Some(&d)).await?;
    Ok(id)
}

/// Corrige o modelo inteiro, com o antes e o depois na auditoria (o nome que outro modelo usa é recusado).
async fn modelo_corrigido(tx: &mut Tx<'_>, id: i64, dados: &DadosModelo) -> Resultado<i64> {
    let antes = Modelos::travar(tx, id).await?;
    let d = conferir_modelo(dados.clone())?;
    if Modelos::nome_usado(tx, &d.nome, Some(id)).await? {
        return Err(Erro::validacao(
            "nome",
            "Já existe outro modelo com esse nome",
        ));
    }
    Modelos::gravar(tx, Some(id), &d, antes.pronto.as_deref()).await?;
    auditar(
        tx,
        "equipamento_modelo",
        id,
        "editar",
        Some(&antes.dados.0),
        Some(&d),
    )
    .await?;
    Ok(id)
}

/// Cria o tipo do celular: o modelo dele pode ser um modelo novo do celular (já aceito, pelo id provisório).
async fn tipo_novo(tx: &mut Tx<'_>, dados: &DadosTipo) -> Resultado<i64> {
    let mut d = dados.clone();
    if let Some(m) = d.modelo_id.filter(|m| *m < 0) {
        d.modelo_id = Some(resolver(tx, m).await?);
    }
    let mut d = conferir_tipo(d)?;
    d.nome = livre(tx, &d.nome, true).await?;
    let id = Tipos::gravar(tx, None, &d).await?;
    auditar::<(), _>(tx, "equipamento_tipo", id, "criar", None, Some(&d)).await?;
    Ok(id)
}
