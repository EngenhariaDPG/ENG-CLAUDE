//! O relatório de vistorias do período (fase 31, F31-R02): o resumo (a empresa, o RT, o período, os filtros, os
//! totais e uma tabela por grupo) e, se pedido, o relatório completo de cada vistoria logo depois, num PDF só.
//!
//! As vistorias, os filtros e o agrupamento são os da aba ([`crate::vistorias`]). A tela mostra da mais nova para a
//! mais antiga; o relatório lê como um diário, da mais antiga para a mais nova. O PDF é gerado na hora e não é
//! guardado: vai para a tela como endereço `data:` (como o relatório da obra).

use crate::inspecoes;
use crate::pdf::juntar::juntar;
use crate::pdf::layout::Layout;
use crate::pdf::vistorias::{
    self as desenho, ColunaDoGrupo, GrupoDoResumo, LinhaDoResumo, ResumoDoPeriodo,
};
use crate::relatorio_da_obra::pdf_da_inspecao;
use crate::vistorias::{
    agrupar, conferir, Agrupar, FiltroVistorias, GrupoVistorias, VistoriaNaLista,
};
use crate::vistorias_repositorio::Vistorias;
use base64::Engine;
use eng_erp_cadastro::empresa::modelo::Empresa;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::Db;
use serde::Serialize;
use ts_rs::TS;

/// Quantas vistorias cabem no relatório com os completos (cada uma traz as fotos; acima disso, o PDF fica grande
/// demais para a tela).
pub const MAXIMO_COM_COMPLETOS: usize = 120;

/// O relatório pronto.
#[derive(Debug, Clone, Serialize, TS)]
pub struct RelatorioVistorias {
    /// O PDF como `data:application/pdf;base64,…`.
    pub pdf: String,
    /// O nome do arquivo ("vistorias-2026-12-01-a-2026-12-31.pdf").
    pub nome: String,
    /// Quantas vistorias entraram.
    pub vistorias: i64,
}

/// [F31-R02] Gera o relatório do período: só o resumo ou, com `completos`, o resumo e o relatório de cada vistoria.
pub async fn gerar(db: &Db, f: &FiltroVistorias, completos: bool) -> Resultado<RelatorioVistorias> {
    conferir(f)?;
    let v = Vistorias::listar(db, f).await?;
    if v.is_empty() {
        return Err(Erro::Regra(
            "Nenhuma vistoria no período e nos filtros escolhidos".into(),
        ));
    }
    if completos && v.len() > MAXIMO_COM_COMPLETOS {
        return Err(Erro::Regra(format!(
            "São {} vistorias: com os relatórios completos, o máximo é {MAXIMO_COM_COMPLETOS}. Diminua o período \
             ou gere só o resumo",
            v.len()
        )));
    }
    let empresa = eng_erp_cadastro::empresa::ver(db).await?;
    let filtros = filtros_em_texto(f, &v);
    let quantas = v.len() as i64;
    let grupos = em_ordem_de_leitura(agrupar(v, f.agrupar), f.agrupar);
    // a ordem das vistorias no resumo é a ordem dos completos
    let ids: Vec<i64> = grupos
        .iter()
        .flat_map(|g| g.vistorias.iter().map(|x| x.id))
        .collect();
    let resumo = resumo(&empresa, f, filtros, &grupos);
    let mut partes = vec![tokio::task::spawn_blocking(move || desenho::gerar(&resumo))
        .await
        .map_err(|e| Erro::Regra(e.to_string()))??];
    if completos {
        for id in ids {
            let i = inspecoes::ver(db, id).await?;
            partes.push(pdf_da_inspecao(db, &i, false).await?);
        }
    }
    let pdf = tokio::task::spawn_blocking(move || juntar(&partes))
        .await
        .map_err(|e| Erro::Regra(e.to_string()))??;
    Ok(RelatorioVistorias {
        pdf: format!(
            "data:application/pdf;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(pdf)
        ),
        nome: format!("vistorias-{}-a-{}.pdf", f.de, f.ate),
        vistorias: quantas,
    })
}

/// Os grupos na ordem do relatório: cada grupo da mais antiga para a mais nova; os meses, do mais antigo.
pub fn em_ordem_de_leitura(mut grupos: Vec<GrupoVistorias>, a: Agrupar) -> Vec<GrupoVistorias> {
    for g in &mut grupos {
        g.vistorias.reverse();
    }
    if a == Agrupar::Mes {
        grupos.reverse();
    }
    grupos
}

/// Os filtros da tela em texto, com os nomes tirados das próprias vistorias (todas têm o filtro).
pub fn filtros_em_texto(f: &FiltroVistorias, v: &[VistoriaNaLista]) -> Vec<String> {
    let Some(x) = v.first() else {
        return vec![];
    };
    let mut t = Vec::new();
    if f.parceiro_id.is_some() {
        t.push(format!("Cliente: {}", x.cliente));
    }
    if f.obra_id.is_some() {
        t.push(format!("Obra: {}", x.obra));
    }
    if f.equipamento_id.is_some() {
        t.push(format!("Equipamento: {} ({})", x.equipamento, x.tipo));
    }
    t
}

/// O que o desenho do resumo precisa: a empresa, o RT, o período e os grupos com o título do agrupamento.
fn resumo(
    e: &Empresa,
    f: &FiltroVistorias,
    filtros: Vec<String>,
    grupos: &[GrupoVistorias],
) -> ResumoDoPeriodo {
    let rt = match (&e.responsavel_tecnico, &e.registro_crea) {
        (Some(n), Some(c)) => Some(format!("{n} · CREA {c}")),
        (Some(n), None) => Some(n.clone()),
        _ => None,
    };
    let (prefixo, sem_coluna) = match f.agrupar {
        Agrupar::Cliente => ("Cliente: ", ColunaDoGrupo::Cliente),
        Agrupar::Obra => ("Obra: ", ColunaDoGrupo::Obra),
        Agrupar::Equipamento => ("Equipamento: ", ColunaDoGrupo::Equipamento),
        Agrupar::Mes => ("", ColunaDoGrupo::Nenhuma),
    };
    ResumoDoPeriodo {
        empresa: e.razao_social.clone(),
        cnpj: e.cnpj.as_deref().map(cnpj_formatado),
        rt,
        de: f.de,
        ate: f.ate,
        filtros,
        agrupado_por: f.agrupar.nome().into(),
        sem_coluna,
        grupos: grupos
            .iter()
            .map(|g| GrupoDoResumo {
                titulo: format!("{prefixo}{}", maiuscula(&g.titulo)),
                linhas: g.vistorias.iter().map(linha).collect(),
            })
            .collect(),
        gerado_em: eng_plataforma::tempo::hoje(),
        cor: Layout::padrao().cor_hex(),
    }
}

/// A vistoria da lista como linha do resumo.
fn linha(x: &VistoriaNaLista) -> LinhaDoResumo {
    LinhaDoResumo {
        data: x.data,
        codigo: x.codigo.clone(),
        equipamento_id: x.equipamento_id,
        equipamento: format!("{} ({})", x.equipamento, x.tipo),
        obra: x.obra.clone(),
        cliente: x.cliente.clone(),
        conformes: x.conformes,
        nao_conformes: x.nao_conformes,
        nao_se_aplica: x.nao_se_aplica,
        pendencias_abertas: x.pendencias_abertas,
        pendencias_corrigidas: x.pendencias_corrigidas,
    }
}

/// A primeira letra em maiúscula ("dezembro de 2026" → "Dezembro de 2026").
fn maiuscula(t: &str) -> String {
    let mut c = t.chars();
    match c.next() {
        Some(p) => p.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// 12345678000199 → 12.345.678/0001-99 (outro formato fica como veio).
fn cnpj_formatado(c: &str) -> String {
    let d: String = c.chars().filter(char::is_ascii_digit).collect();
    if d.len() != 14 {
        return c.to_string();
    }
    format!(
        "{}.{}.{}/{}-{}",
        &d[..2],
        &d[2..5],
        &d[5..8],
        &d[8..12],
        &d[12..]
    )
}
