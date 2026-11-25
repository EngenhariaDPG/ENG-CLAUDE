//! O que o celular leva para a obra (F8-R07 passo 3): os equipamentos que estão em obra, cada um com a
//! ficha, o tipo (os campos próprios), a obra, o checklist da próxima inspeção e as pendências abertas;
//! os ajustes do relatório (com o logotipo) e o RT com o CREA, para o PDF sair igual no celular.

use crate::inspecao::Pendencia;
use crate::modelo::{Ajustes, DadosEquipamento, DadosObra, DadosTipo, ItemChecklist};
use crate::repositorio::Filtro;
use crate::servico::{self, ResumoEquipamento};
use crate::{inspecao::Foto, inspecoes, obras, tipos};
use chrono::NaiveDateTime;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Um equipamento como o celular guarda.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct EquipamentoNoCampo {
    /// O resumo (a obra, o prazo, a situação).
    pub resumo: ResumoEquipamento,
    /// A ficha.
    pub dados: DadosEquipamento,
    /// O tipo, com os campos próprios.
    pub tipo: DadosTipo,
    /// A obra onde está.
    pub obra: DadosObra,
    /// O checklist da próxima inspeção.
    pub checklist: Vec<ItemChecklist>,
    /// As pendências abertas.
    pub pendencias: Vec<Pendencia>,
}

/// Tudo o que o celular leva.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct DadosCampo {
    /// Quando o ERP montou (o celular mostra "dados de …").
    pub gerado_em: NaiveDateTime,
    /// O nome da empresa do RT (no cabeçalho do relatório).
    pub empresa: String,
    /// O RT.
    pub rt_nome: Option<String>,
    /// O CREA do RT.
    pub rt_crea: Option<String>,
    /// Os ajustes (aviso, título, rodapé).
    pub ajustes: Ajustes,
    /// O logotipo do relatório como endereço `data:` (vazio = sem logotipo).
    pub logo: Option<String>,
    /// Os equipamentos em obra.
    pub equipamentos: Vec<EquipamentoNoCampo>,
}

/// Monta os dados para o celular.
pub async fn montar(db: &Db) -> Resultado<DadosCampo> {
    let empresa = eng_erp_cadastro::empresa::ver(db).await?;
    let ajustes = tipos::ajustes(db).await?;
    let logo = match ajustes
        .relatorio_logo
        .as_deref()
        .and_then(|l| l.split_once('.'))
    {
        Some((sha256, extensao)) => inspecoes::endereco_da_foto(&Foto {
            sha256: sha256.into(),
            extensao: extensao.into(),
        })
        .await
        .ok(),
        None => None,
    };
    let mut equipamentos = Vec::new();
    for r in servico::listar(db, &Filtro::default()).await? {
        let Some(obra_id) = r.obra_id else { continue };
        let e = servico::ver(db, r.id).await?;
        let obra = obras::ver(db, obra_id).await?.resumo.dados;
        equipamentos.push(EquipamentoNoCampo {
            resumo: e.resumo,
            dados: e.dados,
            tipo: e.tipo.dados,
            obra,
            checklist: e.checklist,
            pendencias: e.pendencias.into_iter().filter(|p| p.aberta).collect(),
        });
    }
    let nome = empresa
        .nome_fantasia
        .clone()
        .filter(|n| !n.is_empty())
        .unwrap_or(empresa.razao_social.clone());
    Ok(DadosCampo {
        gerado_em: eng_plataforma::tempo::agora(),
        empresa: nome,
        rt_nome: empresa.responsavel_tecnico,
        rt_crea: empresa.registro_crea,
        ajustes,
        logo,
        equipamentos,
    })
}
