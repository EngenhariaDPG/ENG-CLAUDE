//! A lista da base da Receita (fase 25, F25-R03): as empresas dos filtros da campanha, em páginas de 100, na ordem
//! escolhida, com o porte, o capital social, a idade, os estabelecimentos e o contato. Exporta a lista inteira em
//! CSV (até 50.000 empresas). E as faixas de capital social padrão (F25-R02); quem as guarda são os comandos.

use super::filtros::Filtros;
use super::repositorio::PublicoDaReceita;
use crate::receita;
use chrono::NaiveDate;
use eng_base::cnpj::capitalizar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::faixas::{faixa, Faixa};
use eng_sistema::db::Db;
use serde::Serialize;
use sqlx::FromRow;
use ts_rs::TS;

/// Empresas por página.
pub const POR_PAGINA: i64 = 100;

/// O máximo de empresas no CSV.
pub const MAXIMO_CSV: i64 = 50_000;

/// Uma empresa da lista.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct EmpresaDaBase {
    /// O CNPJ (só algarismos).
    pub cnpj: String,
    /// A razão social.
    pub razao_social: String,
    /// O nome fantasia.
    #[ts(optional = nullable)]
    pub nome_fantasia: Option<String>,
    /// O município.
    #[ts(optional = nullable)]
    pub cidade: Option<String>,
    /// A UF.
    pub uf: String,
    /// O bairro.
    #[ts(optional = nullable)]
    pub bairro: Option<String>,
    /// A atividade principal.
    #[ts(optional = nullable)]
    pub cnae: Option<String>,
    /// O porte ("01" ME, "03" EPP, "05" demais).
    #[ts(optional = nullable)]
    pub porte: Option<String>,
    /// O capital social.
    #[ts(optional = nullable)]
    pub capital: Option<f64>,
    /// A natureza jurídica (código da Receita, sem o traço).
    #[ts(optional = nullable)]
    pub natureza_juridica: Option<i32>,
    /// A data de abertura.
    #[ts(optional = nullable)]
    pub abertura: Option<NaiveDate>,
    /// Os estabelecimentos da empresa na base (matriz e filiais).
    pub estabelecimentos: i64,
    /// É a matriz.
    pub matriz: bool,
    /// Telefone 1.
    #[ts(optional = nullable)]
    pub telefone1: Option<String>,
    /// Telefone 2.
    #[ts(optional = nullable)]
    pub telefone2: Option<String>,
    /// E-mail.
    #[ts(optional = nullable)]
    pub email: Option<String>,
    /// A prioridade (0 a 100, só com os dados da Receita).
    pub prioridade: i64,
}

/// Uma página da lista.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ListaDaBase {
    /// Quantas empresas os filtros acham.
    pub total: i64,
    /// A página (a primeira é 1).
    pub pagina: i64,
    /// Empresas por página.
    pub por_pagina: i64,
    /// As empresas da página.
    pub empresas: Vec<EmpresaDaBase>,
}

/// O `ORDER BY` de cada ordem (padrão: a prioridade); o CNPJ desempata.
pub fn ordenacao(ordem: Option<&str>) -> &'static str {
    match ordem {
        Some("capital_maior") => "capital DESC NULLS LAST, e.cnpj",
        Some("capital_menor") => "capital ASC NULLS LAST, e.cnpj",
        Some("mais_antiga") => "e.data_inicio ASC NULLS LAST, e.cnpj",
        Some("mais_nova") => "e.data_inicio DESC NULLS LAST, e.cnpj",
        Some("estabelecimentos") => "estabelecimentos DESC, e.cnpj",
        Some("nome") => "eng_norm(COALESCE(NULLIF(e.nome_fantasia, ''), m.razao_social)), e.cnpj",
        _ => "prioridade DESC, e.cnpj",
    }
}

/// Uma página da lista.
pub async fn listar(
    db: &Db,
    f: Filtros,
    ordem: Option<&str>,
    pagina: i64,
) -> Resultado<ListaDaBase> {
    let f = f.preparar_lista(db).await?;
    let pagina = pagina.max(1);
    let (total, _, _, _) = PublicoDaReceita::contar(db, &f).await?;
    let empresas = PublicoDaReceita::pagina(
        db,
        &f,
        ordenacao(ordem),
        POR_PAGINA,
        (pagina - 1) * POR_PAGINA,
    )
    .await?;
    Ok(ListaDaBase {
        total,
        pagina,
        por_pagina: POR_PAGINA,
        empresas,
    })
}

/// As colunas do CSV.
const COLUNAS: [&str; 16] = [
    "CNPJ",
    "Razão social",
    "Nome fantasia",
    "Atividade",
    "Cidade",
    "UF",
    "Bairro",
    "Porte",
    "Capital social",
    "Natureza jurídica",
    "Abertura",
    "Estabelecimentos",
    "Matriz",
    "Telefone",
    "E-mail",
    "Prioridade",
];

/// A lista inteira (até [`MAXIMO_CSV`]) em CSV com `;` e BOM (abre no Excel). Devolve os bytes e as linhas.
pub async fn exportar_csv(db: &Db, f: Filtros, ordem: Option<&str>) -> Resultado<(Vec<u8>, usize)> {
    let f = f.preparar_lista(db).await?;
    let l = PublicoDaReceita::pagina(db, &f, ordenacao(ordem), MAXIMO_CSV, 0).await?;
    let mut w = csv::WriterBuilder::new()
        .delimiter(b';')
        .from_writer(vec![0xEF, 0xBB, 0xBF]);
    let io = |e: csv::Error| Erro::Io(e.to_string());
    w.write_record(COLUNAS).map_err(io)?;
    for e in &l {
        let telefone = [e.telefone1.as_deref(), e.telefone2.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" / ");
        w.write_record([
            e.cnpj.clone(),
            capitalizar(&e.razao_social),
            e.nome_fantasia
                .as_deref()
                .map(capitalizar)
                .unwrap_or_default(),
            e.cnae.clone().unwrap_or_default(),
            e.cidade.as_deref().map(capitalizar).unwrap_or_default(),
            e.uf.clone(),
            e.bairro.clone().unwrap_or_default(),
            receita::porte_texto(e.porte.as_deref()).to_string(),
            e.capital
                .map(|c| format!("{c:.2}").replace('.', ","))
                .unwrap_or_default(),
            e.natureza_juridica
                .map(|n| n.to_string())
                .unwrap_or_default(),
            e.abertura
                .map(|d| d.format("%d/%m/%Y").to_string())
                .unwrap_or_default(),
            e.estabelecimentos.to_string(),
            if e.matriz { "sim" } else { "não" }.to_string(),
            telefone,
            e.email.clone().unwrap_or_default(),
            e.prioridade.to_string(),
        ])
        .map_err(io)?;
    }
    let bytes = w.into_inner().map_err(|e| Erro::Io(e.to_string()))?;
    Ok((bytes, l.len()))
}

/// [F25-R02] As faixas de capital de quem ainda não mudou: até R$ 100 mil, até R$ 1 milhão, acima.
pub fn faixas_capital_padrao() -> Vec<Faixa> {
    vec![
        faixa("Pequeno", Some(100_000.0)),
        faixa("Médio", Some(1_000_000.0)),
        faixa("Grande", None),
    ]
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F25-R03] a ordem vira SQL só de textos fixos; a padrão é a prioridade.
    #[test]
    fn f25_r03_ordenacao() {
        assert_eq!(ordenacao(None), "prioridade DESC, e.cnpj");
        assert_eq!(
            ordenacao(Some("capital_maior")),
            "capital DESC NULLS LAST, e.cnpj"
        );
        assert_eq!(ordenacao(Some("x; DROP")), "prioridade DESC, e.cnpj");
    }

    /// [F25-R02] as faixas de capital padrão passam na conferência.
    #[test]
    fn f25_r02_faixas_de_capital() {
        assert_eq!(
            eng_plataforma::faixas::conferir("faixas", "R$", faixas_capital_padrao()).unwrap(),
            faixas_capital_padrao()
        );
    }
}
