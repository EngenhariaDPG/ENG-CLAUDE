//! A aba Vistorias (fase 31, F31-R01): as vistorias (as inspeções da fase 8) de um período, com os filtros por
//! cliente, obra e equipamento, agrupadas por cliente, obra, equipamento ou mês. As arquivadas ficam de fora.
//!
//! O agrupamento e os totais são regras sem banco ([`agrupar`], [`totais`]); o SQL fica em
//! [`crate::vistorias_repositorio`]. O relatório do período em PDF usa esta mesma lista
//! ([`crate::relatorio_vistorias`]).

use crate::vistorias_repositorio::Vistorias;
use chrono::{Datelike, NaiveDate};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::Db;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use ts_rs::TS;

/// Como a lista agrupa as vistorias.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Agrupar {
    /// Pelo cliente (a locadora, dona do equipamento).
    #[default]
    Cliente,
    /// Pela obra.
    Obra,
    /// Pelo equipamento.
    Equipamento,
    /// Pelo mês da vistoria.
    Mes,
}

impl Agrupar {
    /// O nome em texto ("cliente", "mês") para a tela e o relatório.
    pub fn nome(self) -> &'static str {
        match self {
            Agrupar::Cliente => "cliente",
            Agrupar::Obra => "obra",
            Agrupar::Equipamento => "equipamento",
            Agrupar::Mes => "mês",
        }
    }
}

/// O período, os filtros e o agrupamento da tela.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct FiltroVistorias {
    /// O primeiro dia.
    pub de: NaiveDate,
    /// O último dia.
    pub ate: NaiveDate,
    /// Só deste cliente.
    #[ts(optional = nullable)]
    pub parceiro_id: Option<i64>,
    /// Só desta obra.
    #[ts(optional = nullable)]
    pub obra_id: Option<i64>,
    /// Só deste equipamento.
    #[ts(optional = nullable)]
    pub equipamento_id: Option<i64>,
    /// O agrupamento (vazio = cliente).
    #[serde(default)]
    pub agrupar: Agrupar,
}

/// Uma vistoria na lista.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct VistoriaNaLista {
    /// O id da inspeção.
    pub id: i64,
    /// O código (INS-2026-0001).
    pub codigo: String,
    /// O dia.
    pub data: NaiveDate,
    /// O equipamento.
    pub equipamento_id: i64,
    /// Como o RT chama o equipamento ("Elevador 3").
    pub equipamento: String,
    /// O tipo do equipamento.
    pub tipo: String,
    /// O cliente (a locadora).
    pub parceiro_id: i64,
    /// O nome do cliente.
    pub cliente: String,
    /// A obra.
    pub obra_id: i64,
    /// O nome da obra.
    pub obra: String,
    /// O RT no dia.
    pub rt_nome: Option<String>,
    /// Itens conformes.
    pub conformes: i64,
    /// Itens não conformes.
    pub nao_conformes: i64,
    /// Itens que não se aplicam.
    pub nao_se_aplica: i64,
    /// Pendências que abriram nesta vistoria.
    pub pendencias_abertas: i64,
    /// Pendências corrigidas nesta vistoria.
    pub pendencias_corrigidas: i64,
}

/// Um grupo da lista.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct GrupoVistorias {
    /// A chave do grupo (o id, ou "2026-12" no mês).
    pub chave: String,
    /// O título ("Locadora Exemplo", "dezembro de 2026").
    pub titulo: String,
    /// As vistorias, da mais nova para a mais antiga.
    pub vistorias: Vec<VistoriaNaLista>,
}

/// Os totais do período e dos filtros.
#[derive(Debug, Clone, Copy, Default, Serialize, TS, PartialEq, Eq)]
pub struct TotaisVistorias {
    /// Vistorias.
    pub vistorias: i64,
    /// Equipamentos diferentes.
    pub equipamentos: i64,
    /// Itens não conformes.
    pub nao_conformes: i64,
    /// Pendências que abriram.
    pub pendencias_abertas: i64,
    /// Pendências corrigidas.
    pub pendencias_corrigidas: i64,
}

/// A aba: os grupos e os totais.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct PainelVistorias {
    /// Os grupos, na ordem da tela.
    pub grupos: Vec<GrupoVistorias>,
    /// Os totais.
    pub totais: TotaisVistorias,
}

/// Confere o período: o fim não vem antes do começo, e o período tem até 5 anos (a lista não trava a tela).
pub fn conferir(f: &FiltroVistorias) -> Resultado<()> {
    if f.ate < f.de {
        return Err(Erro::validacao(
            "ate",
            "O fim do período vem antes do começo",
        ));
    }
    if (f.ate - f.de).num_days() > 5 * 366 {
        return Err(Erro::validacao("de", "Escolha um período de até 5 anos"));
    }
    Ok(())
}

/// [F31-R01] As vistorias do período e dos filtros, agrupadas, com os totais.
pub async fn listar(db: &Db, f: &FiltroVistorias) -> Resultado<PainelVistorias> {
    conferir(f)?;
    let v = Vistorias::listar(db, f).await?;
    Ok(PainelVistorias {
        totais: totais(&v),
        grupos: agrupar(v, f.agrupar),
    })
}

/// Os totais da lista: cada equipamento conta uma vez.
pub fn totais(v: &[VistoriaNaLista]) -> TotaisVistorias {
    let equipamentos: HashSet<i64> = v.iter().map(|x| x.equipamento_id).collect();
    TotaisVistorias {
        vistorias: v.len() as i64,
        equipamentos: equipamentos.len() as i64,
        nao_conformes: v.iter().map(|x| x.nao_conformes).sum(),
        pendencias_abertas: v.iter().map(|x| x.pendencias_abertas).sum(),
        pendencias_corrigidas: v.iter().map(|x| x.pendencias_corrigidas).sum(),
    }
}

/// [F31-R01] Agrupa a lista (que vem da mais nova para a mais antiga; cada grupo mantém essa ordem). Os grupos de
/// cliente, obra e equipamento saem em ordem alfabética; os meses, do mais novo para o mais antigo.
pub fn agrupar(v: Vec<VistoriaNaLista>, a: Agrupar) -> Vec<GrupoVistorias> {
    // a chave de ordem (o nome sem acento e em minúsculas, ou o mês) → o grupo
    let mut grupos: BTreeMap<(String, String), GrupoVistorias> = BTreeMap::new();
    for x in v {
        let (chave, titulo) = match a {
            Agrupar::Cliente => (x.parceiro_id.to_string(), x.cliente.clone()),
            Agrupar::Obra => (x.obra_id.to_string(), x.obra.clone()),
            Agrupar::Equipamento => (
                x.equipamento_id.to_string(),
                format!("{} ({})", x.equipamento, x.tipo),
            ),
            Agrupar::Mes => (
                format!("{:04}-{:02}", x.data.year(), x.data.month()),
                mes_por_extenso(x.data),
            ),
        };
        let ordem = match a {
            Agrupar::Mes => chave.clone(),
            _ => sem_acento(&titulo),
        };
        grupos
            .entry((ordem, chave.clone()))
            .or_insert_with(|| GrupoVistorias {
                chave,
                titulo,
                vistorias: Vec::new(),
            })
            .vistorias
            .push(x);
    }
    let mut lista: Vec<GrupoVistorias> = grupos.into_values().collect();
    if a == Agrupar::Mes {
        lista.reverse();
    }
    lista
}

/// "dezembro de 2026".
pub fn mes_por_extenso(d: NaiveDate) -> String {
    const MESES: [&str; 12] = [
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ];
    format!("{} de {}", MESES[d.month0() as usize], d.year())
}

/// O texto em minúsculas e sem acento, para a ordem alfabética ("Ária" junto de "Aria").
fn sem_acento(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect()
}

#[cfg(test)]
#[path = "vistorias_testes.rs"]
mod testes;
