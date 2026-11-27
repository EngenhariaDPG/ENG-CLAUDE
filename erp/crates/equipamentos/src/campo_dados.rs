//! O que o celular leva para a obra (F8-R07 passo 3): os equipamentos (desde a 1.10, também os que estão
//! fora de obra, para o RT levar a uma obra pelo celular, F8-R12), cada um com a ficha, o tipo, a obra, o
//! checklist da próxima inspeção e as pendências abertas; os ajustes do relatório (com o logotipo) e o RT
//! com o CREA, para o PDF sair igual no celular.
//!
//! Para o RT criar e mudar na rua (F8-R11 e F8-R12): os clientes, os tipos e as obras do ERP. Para abrir sem
//! internet (F8-R14): a lista dos arquivos dos equipamentos; o celular baixa cada um uma vez
//! (`GET /campo/arquivo/{revisao_id}`).

use crate::inspecao::Pendencia;
use crate::modelo::{Ajustes, DadosEquipamento, DadosObra, DadosTipo, ItemChecklist};
use crate::repositorio::Filtro;
use crate::servico::{self, ResumoEquipamento};
use crate::{inspecao::Foto, inspecoes, obras, tipos};
use crate::mudancas_repositorio::Mudancas;
use eng_erp_cadastro::parceiro::FiltroParceiros;
use eng_erp_documentos::repositorio::Filtro as FiltroDocumentos;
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
    /// A obra onde está (vazia = fora de obra).
    #[ts(optional = nullable)]
    pub obra: Option<DadosObra>,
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
    /// Os equipamentos (em obra e fora de obra; os arquivados ficam de fora).
    pub equipamentos: Vec<EquipamentoNoCampo>,
    /// Os clientes (o dono de um equipamento novo, F8-R11).
    pub clientes: Vec<ClienteNoCampo>,
    /// Os tipos de equipamento em uso.
    pub tipos: Vec<TipoNoCampo>,
    /// As obras em uso.
    pub obras: Vec<ObraNoCampo>,
    /// Os arquivos dos equipamentos (F8-R14).
    pub arquivos: Vec<ArquivoNoCampo>,
    /// O que o ERP fez com as mudanças do celular (F8-R13): o celular apaga as aceitas e as recusadas e
    /// continua mostrando as que esperam.
    pub mudancas: Vec<SituacaoMudanca>,
}

/// A situação de uma mudança do celular no ERP.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct SituacaoMudanca {
    /// O identificador que o celular deu.
    pub uuid: String,
    /// espera, aceita ou recusada.
    pub situacao: String,
    /// O id provisório da coisa nova (nas mudanças "nova").
    #[ts(optional = nullable)]
    pub local_id: Option<i64>,
    /// O id gravado no ERP (aceita): o celular troca o provisório por ele.
    #[ts(optional = nullable)]
    pub resultado_id: Option<i64>,
}

/// Um cliente como o celular guarda.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ClienteNoCampo {
    /// Id.
    pub id: i64,
    /// O nome (o fantasia, se houver).
    pub nome: String,
}

/// Um tipo de equipamento como o celular guarda.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct TipoNoCampo {
    /// Id.
    pub id: i64,
    /// A ficha (o checklist modelo e a periodicidade padrão).
    pub dados: DadosTipo,
}

/// Uma obra como o celular guarda.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ObraNoCampo {
    /// Id.
    pub id: i64,
    /// A ficha.
    pub dados: DadosObra,
}

/// Um arquivo de equipamento (a última revisão do documento), para o celular baixar e abrir sem internet.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ArquivoNoCampo {
    /// O equipamento.
    pub equipamento_id: i64,
    /// O documento.
    pub documento_id: i64,
    /// A revisão (o celular baixa por ela).
    pub revisao_id: i64,
    /// O tipo ("art", "manual", "livro" ou o nome escrito).
    pub tipo: String,
    /// O título.
    pub titulo: String,
    /// O nome do arquivo.
    pub nome_arquivo: String,
    /// O tamanho em bytes.
    pub tamanho: i64,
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
        let e = servico::ver(db, r.id).await?;
        let obra = match r.obra_id {
            Some(o) => Some(obras::ver(db, o).await?.resumo.dados),
            None => None,
        };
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
    let arquivos = arquivos(db, &equipamentos).await?;
    Ok(DadosCampo {
        gerado_em: eng_plataforma::tempo::agora(),
        empresa: nome,
        rt_nome: empresa.responsavel_tecnico,
        rt_crea: empresa.registro_crea,
        ajustes,
        logo,
        equipamentos,
        clientes: clientes(db).await?,
        tipos: tipos::listar(db, false).await?.into_iter().map(|t| TipoNoCampo { id: t.id, dados: t.dados }).collect(),
        obras: obras::listar(db, None, false).await?.into_iter().map(|o| ObraNoCampo { id: o.id, dados: o.dados }).collect(),
        arquivos,
        mudancas: Mudancas::situacoes_recentes(db)
            .await?
            .into_iter()
            .map(|(uuid, situacao, local_id, resultado_id)| SituacaoMudanca { uuid, situacao, local_id, resultado_id })
            .collect(),
    })
}

/// Os clientes em uso (só os marcados como cliente).
async fn clientes(db: &Db) -> Resultado<Vec<ClienteNoCampo>> {
    let f = FiltroParceiros { busca: None, papel: Some("cliente"), arquivados: false };
    Ok(eng_erp_cadastro::parceiro::listar(db, &f)
        .await?
        .into_iter()
        .map(|p| ClienteNoCampo { id: p.id, nome: p.nome_fantasia.filter(|n| !n.trim().is_empty()).unwrap_or(p.nome) })
        .collect())
}

/// Os arquivos dos equipamentos (a última revisão de cada documento ativo).
async fn arquivos(db: &Db, equipamentos: &[EquipamentoNoCampo]) -> Resultado<Vec<ArquivoNoCampo>> {
    let mut l = Vec::new();
    for e in equipamentos {
        let f = FiltroDocumentos { alvo: Some("equipamento"), alvo_id: Some(e.resumo.id), ..Default::default() };
        for d in eng_erp_documentos::servico::listar(db, &f, None).await? {
            let completo = eng_erp_documentos::servico::ver(db, d.id).await?;
            let Some(r) = completo.revisoes.iter().max_by_key(|r| r.revisao) else { continue };
            l.push(ArquivoNoCampo {
                equipamento_id: e.resumo.id,
                documento_id: d.id,
                revisao_id: r.id,
                tipo: d.dados.tipo.clone(),
                titulo: d.dados.titulo.clone(),
                nome_arquivo: r.nome_arquivo.clone(),
                tamanho: r.tamanho,
            });
        }
    }
    Ok(l)
}
