//! A correção da inspeção já gravada (fase 15, F15-R05). O Eng Campo manda a versão nova inteira, com o mesmo
//! `uuid`; o RT confere em "Vindos do celular" e, ao aceitar, o ERP:
//!
//! 1. guarda a versão anterior na auditoria (o antes e o depois) e troca as respostas, as observações e as
//!    assinaturas (a data, o equipamento e a obra não mudam);
//! 2. acerta as pendências: a pergunta que deixou de ser não conforme fecha a pendência que abriu nesta inspeção;
//!    a que passou a ser abre uma (se o item não tem outra aberta); as fora do checklist da correção abrem também;
//! 3. gera o PDF de novo e grava como a revisão nova do mesmo documento da locadora (a anterior fica guardada).
//!
//! As respostas às pendências de antes (corrigida, ainda pendente) ficam como estavam.

use crate::inspecao::{
    self, NovaInspecao, Passo, PassoPendencia, Pendencia, PlanoPendencias, Resposta,
};
use crate::inspecoes::passou;
use crate::inspecoes_repositorio::{Inspecoes, LinhaInspecao, Pendencias};
use crate::laudos::pendencia as do_relatorio;
use crate::modelos_repositorio::Modelos;
use crate::relatorio_inspecao::{self, Fontes};
use eng_erp_cadastro::empresa::modelo::Empresa;
use eng_erp_inspecao_base::pdf::relatorio::PendenciaDoRelatorio;
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use std::collections::HashSet;

/// O que a correção troca, para a auditoria (o antes e o depois).
#[derive(serde::Serialize)]
struct Versao<'a> {
    itens: &'a [inspecao::ItemRespondido],
    observacoes: &'a Option<String>,
    assinaturas: &'a [inspecao::Assinatura],
}

/// Os itens não conformes.
fn nao_conformes(itens: &[inspecao::ItemRespondido]) -> HashSet<&str> {
    itens
        .iter()
        .filter(|i| i.resposta == Resposta::NaoConforme)
        .map(|i| i.id.as_str())
        .collect()
}

/// Corrige a inspeção de `nova.uuid` dentro da transação da importação. Devolve o id da inspeção.
pub async fn corrigir_na_transacao(
    tx: &mut Tx<'_>,
    nova: NovaInspecao,
    empresa: &Empresa,
    ajustes: &crate::modelo::Ajustes,
) -> Resultado<i64> {
    let id = Inspecoes::por_uuid(tx, nova.uuid.trim())
        .await?
        .ok_or_else(|| {
            Erro::Regra("A inspeção corrigida ainda não entrou no ERP: aceite-a antes".into())
        })?;
    let l = Inspecoes::travar(tx, id).await?;
    if l.arquivado_em.is_some() {
        return Err(Erro::Regra(
            "Inspeção arquivada: desarquive para corrigir".into(),
        ));
    }
    if l.equipamento_id != nova.equipamento_id {
        return Err(Erro::Regra("A correção é de outro equipamento".into()));
    }
    // a data e o modelo ficam os da inspeção gravada (conferir aceita a data de antes)
    let n = inspecao::conferir(
        NovaInspecao {
            data: l.data,
            modelo_id: l.modelo_id,
            ..nova
        },
        l.data,
    )?;
    // F32-R04: as fotos que ficaram no computador antigo saem (a correção vem de um celular que pareou de novo)
    let n = crate::fotos_perdidas::sem_as_perdidas(n);
    let antes = Versao {
        itens: &l.itens.0,
        observacoes: &l.observacoes,
        assinaturas: &l.assinaturas.0,
    };
    let depois = Versao {
        itens: &n.itens,
        observacoes: &n.observacoes,
        assinaturas: &n.assinaturas,
    };
    auditar(tx, "inspecao", id, "corrigir", Some(&antes), Some(&depois)).await?;
    Inspecoes::corrigir(tx, id, &n).await?;
    acertar_pendencias(tx, &l, &n).await?;
    novo_pdf(tx, &l, &n, empresa, ajustes).await?;
    Ok(id)
}

/// O passo da pendência nesta inspeção.
fn passo(
    l: &LinhaInspecao,
    passo: Passo,
    observacao: Option<String>,
    fotos: Vec<inspecao::Foto>,
) -> PassoPendencia {
    PassoPendencia {
        inspecao_id: l.id,
        data: l.data,
        passo,
        observacao,
        fotos,
    }
}

/// Fecha a pendência da pergunta que deixou de ser não conforme e abre a da que passou a ser (F15-R05 passo 6);
/// abre as fora do checklist que a correção trouxe.
async fn acertar_pendencias(tx: &mut Tx<'_>, l: &LinhaInspecao, n: &NovaInspecao) -> Resultado<()> {
    let (antes, depois) = (nao_conformes(&l.itens.0), nao_conformes(&n.itens));
    let daqui: Vec<Pendencia> = Pendencias::da_inspecao_travadas(tx, l.id)
        .await?
        .iter()
        .map(|p| p.pendencia())
        .collect();
    // a que abriu aqui e a pergunta deixou de ser não conforme: fecha
    let motivo = format!(
        "Fechada na correção da inspeção {}: a pergunta deixou de ser não conforme.",
        l.codigo
    );
    for p in daqui.iter().filter(|p| p.aberta && p.inspecao_id == l.id) {
        if antes.contains(p.item_id.as_str()) && !depois.contains(p.item_id.as_str()) {
            let ps = passo(l, Passo::Corrigida, Some(motivo.clone()), vec![]);
            Pendencias::passo(tx, p.id, &ps).await?;
            auditar::<(), _>(tx, "pendencia", p.id, "corrigir", None, Some(&ps)).await?;
        }
    }
    // a que abriu aqui e continua não conforme: o responsável segue o da pergunta corrigida (F18-R01)
    for p in daqui.iter().filter(|p| p.aberta && p.inspecao_id == l.id) {
        let quem = n
            .itens
            .iter()
            .find(|i| i.id == p.item_id)
            .map(|i| i.definicao.responsavel);
        if let Some(quem) = quem.filter(|q| *q != p.responsavel) {
            Pendencias::trocar_responsavel(tx, p.id, quem).await?;
            auditar::<(), _>(tx, "pendencia", p.id, "responsavel", None, Some(&quem)).await?;
        }
    }
    // a pergunta que passou a ser não conforme, sem outra pendência aberta do mesmo item: abre
    let abertas: HashSet<String> = Pendencias::abertas_travadas(tx, l.equipamento_id)
        .await?
        .iter()
        .map(|p| p.pendencia().item_id)
        .collect();
    for i in n
        .itens
        .iter()
        .filter(|i| depois.contains(i.id.as_str()) && !antes.contains(i.id.as_str()))
    {
        if abertas.contains(&i.id) {
            continue;
        }
        let ps = passo(l, Passo::Aberta, i.observacao.clone(), i.fotos.clone());
        let r = i.definicao.responsavel;
        let pid = Pendencias::abrir(tx, l.equipamento_id, &i.id, &i.texto, r, &ps).await?;
        auditar::<(), _>(tx, "pendencia", pid, "abrir", None, Some(&ps)).await?;
    }
    // as fora do checklist novas continuam a numeração das que a inspeção já abriu
    let ja = daqui
        .iter()
        .filter(|p| p.item_id.starts_with("fora-"))
        .count();
    for (k, f) in n.fora_do_checklist.iter().enumerate() {
        let ps = passo(l, Passo::Aberta, f.observacao.clone(), f.fotos.clone());
        let item = format!("fora-{}-{}", l.id, ja + k + 1);
        let pid = Pendencias::abrir(
            tx,
            l.equipamento_id,
            &item,
            &f.texto_da_pendencia(),
            f.responsavel,
            &ps,
        )
        .await?;
        auditar::<(), _>(tx, "pendencia", pid, "abrir", None, Some(&ps)).await?;
    }
    Ok(())
}

/// As três listas do relatório (novas, corrigidas, continuam), como estão gravadas depois da correção.
async fn listas(tx: &mut Tx<'_>, id: i64) -> Resultado<[Vec<PendenciaDoRelatorio>; 3]> {
    let daqui: Vec<Pendencia> = Pendencias::da_inspecao_travadas(tx, id)
        .await?
        .iter()
        .map(|p| p.pendencia())
        .collect();
    let mut r = [Vec::new(), Vec::new(), Vec::new()];
    for (k, alvo) in [Passo::Aberta, Passo::Corrigida, Passo::AindaPendente]
        .into_iter()
        .enumerate()
    {
        for p in daqui.iter().filter(|p| passou(p, id, alvo)) {
            r[k].push(do_relatorio(p, id).await);
        }
    }
    Ok(r)
}

/// O PDF novo, como a revisão do mesmo documento.
async fn novo_pdf(
    tx: &mut Tx<'_>,
    l: &LinhaInspecao,
    n: &NovaInspecao,
    empresa: &Empresa,
    ajustes: &crate::modelo::Ajustes,
) -> Resultado<()> {
    let modelo = match l.modelo_id {
        Some(m) => Modelos::ler(tx, m).await?.map(|x| x.dados.0),
        None => None,
    };
    let plano = PlanoPendencias::default();
    let f = Fontes {
        inspecao_id: l.id,
        codigo: &l.codigo,
        estadia_id: l.estadia_id,
        plano: &plano,
        abertas: &[],
        empresa,
        ajustes,
        modelo: modelo.as_ref(),
    };
    let pendencias = listas(tx, l.id).await?;
    relatorio_inspecao::regravar(tx, n, &f, pendencias, l.documento_id).await
}
