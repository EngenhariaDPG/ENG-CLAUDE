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
use crate::modelos::ModeloChecklist;
use crate::modelos_repositorio::Modelos;
use crate::mudancas_repositorio::Mudancas;
use crate::repositorio::Filtro;
use crate::servico::{self, ResumoEquipamento};
use crate::{imagens, inspecao::Foto, inspecoes, obras, tipos};
use chrono::NaiveDateTime;
use eng_erp_cadastro::parceiro::FiltroParceiros;
use eng_erp_documentos::repositorio::Filtro as FiltroDocumentos;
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
    /// Os modelos de checklist que os tipos usam (F11-R05): as assinaturas pedidas e o relatório.
    #[serde(default)]
    #[ts(as = "Option<Vec<ModeloChecklist>>", optional)]
    pub modelos: Vec<ModeloChecklist>,
    /// As imagens da biblioteca que esses modelos usam, como endereço `data:`: (origem "biblioteca:ID", endereço).
    #[serde(default)]
    #[ts(as = "Option<Vec<(String, String)>>", optional)]
    pub imagens: Vec<(String, String)>,
    /// O logo de cada cliente, como endereço `data:`: (cliente, endereço).
    #[serde(default)]
    #[ts(as = "Option<Vec<(i64, String)>>", optional)]
    pub logos_clientes: Vec<(i64, String)>,
    /// As últimas inspeções de cada equipamento (fase 15, F15-R05).
    #[serde(default)]
    #[ts(as = "Option<Vec<InspecaoNoCampo>>", optional)]
    pub inspecoes: Vec<InspecaoNoCampo>,
    /// O histórico de cada equipamento: as inspeções e os laudos, com o PDF (fase 16, F16-R01).
    #[serde(default)]
    #[ts(as = "Option<Vec<crate::campo_historico::ItemDoHistorico>>", optional)]
    pub historico: Vec<crate::campo_historico::ItemDoHistorico>,
    /// Os laudos dos equipamentos, inteiros (fase 16, F16-R02).
    #[serde(default)]
    #[ts(as = "Option<Vec<crate::campo_historico::LaudoNoCampo>>", optional)]
    pub laudos: Vec<crate::campo_historico::LaudoNoCampo>,
    /// Os temas do Denys, para o editor de modelos do celular (fase 16, F16-R03).
    #[serde(default)]
    #[ts(as = "Option<Vec<crate::temas::TemaGuardado>>", optional)]
    pub temas: Vec<crate::temas::TemaGuardado>,
    /// A biblioteca de imagens (sem o conteúdo: vai em `imagens`), para o editor de modelos (F16-R03).
    #[serde(default)]
    #[ts(as = "Option<Vec<crate::imagens::ImagemRelatorio>>", optional)]
    pub biblioteca: Vec<crate::imagens::ImagemRelatorio>,
}

/// Todos os modelos em uso (F11-R05; desde a fase 16, F16-R03, também os que nenhum tipo usa, para o editor do
/// celular), as imagens da biblioteca e os logos dos clientes.
async fn modelos_e_imagens(
    db: &Db,
) -> Resultado<(
    Vec<ModeloChecklist>,
    Vec<(String, String)>,
    Vec<(i64, String)>,
)> {
    let modelos: Vec<ModeloChecklist> = Modelos::listar(db, false)
        .await?
        .iter()
        .map(crate::modelos::para_tela)
        .collect();
    // as imagens que os modelos usam e as da biblioteca (o editor do celular escolhe entre elas)
    let mut imagens_ids: Vec<i64> = modelos
        .iter()
        .flat_map(|m| m.dados.imagens_da_biblioteca())
        .chain(
            crate::modelos_repositorio::Imagens::listar(db, false)
                .await?
                .iter()
                .map(|i| i.id),
        )
        .collect();
    imagens_ids.sort_unstable();
    imagens_ids.dedup();
    let imagens = imagens::enderecos_da_biblioteca(db, &imagens_ids).await?;
    Ok((modelos, imagens, imagens::logos_dos_clientes(db).await?))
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

/// Um cliente como o celular guarda: o nome e, desde a fase 15 (F15-R02), o contato, para ver e corrigir.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ClienteNoCampo {
    /// Id.
    pub id: i64,
    /// O nome (o fantasia, se houver).
    pub nome: String,
    /// O CNPJ (só do cadastro de empresa; o celular não guarda CPF).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub cnpj: Option<String>,
    /// O telefone.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub telefone: Option<String>,
    /// O e-mail.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub email: Option<String>,
    /// A cidade.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub cidade: Option<String>,
    /// A UF.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub uf: Option<String>,
}

/// Uma inspeção do ERP como o celular guarda (fase 15, F15-R05): as últimas de cada equipamento, inteiras, para
/// ver e corrigir na rua. As fotos ficam no ERP (vão só os endereços).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct InspecaoNoCampo {
    /// O id no ERP.
    pub id: i64,
    /// O identificador do celular (a correção usa).
    pub uuid: String,
    /// A ficha curta (o número, a data, a obra e as contas).
    pub resumo: inspecoes::ResumoInspecao,
    /// As respostas.
    pub itens: Vec<crate::inspecao::ItemRespondido>,
    /// As observações gerais.
    #[ts(optional = nullable)]
    pub observacoes: Option<String>,
    /// As assinaturas.
    pub assinaturas: Vec<crate::inspecao::Assinatura>,
    /// O modelo que a inspeção seguiu.
    #[ts(optional = nullable)]
    pub modelo_id: Option<i64>,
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

/// O endereço do logo do relatório (guardado como "sha256.extensão"), se houver.
async fn logo_da_empresa(guardado: Option<&str>) -> Option<String> {
    let (sha256, extensao) = guardado?.split_once('.')?;
    inspecoes::endereco_da_foto(&Foto {
        sha256: sha256.into(),
        extensao: extensao.into(),
    })
    .await
    .ok()
}

/// Os equipamentos em uso, cada um com o tipo, a obra, o checklist e as pendências em aberto.
async fn equipamentos(db: &Db) -> Resultado<Vec<EquipamentoNoCampo>> {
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
    Ok(equipamentos)
}

/// Monta os dados para o celular.
pub async fn montar(db: &Db) -> Resultado<DadosCampo> {
    let empresa = eng_erp_cadastro::empresa::ver(db).await?;
    let ajustes = tipos::ajustes(db).await?;
    let logo = logo_da_empresa(ajustes.relatorio_logo.as_deref()).await;
    let equipamentos = equipamentos(db).await?;
    let nome = crate::relatorio_inspecao::nome_da_empresa(&empresa);
    let equipamentos_ids: Vec<i64> = equipamentos.iter().map(|e| e.resumo.id).collect();
    let (historico, laudos) = crate::campo_historico::montar(db, &equipamentos_ids).await?;
    let arquivos = arquivos(db, &equipamentos).await?;
    let tipos_no_campo: Vec<TipoNoCampo> = tipos::listar(db, false)
        .await?
        .into_iter()
        .map(|t| TipoNoCampo {
            id: t.id,
            dados: t.dados,
        })
        .collect();
    let (modelos, imagens, logos_clientes) = modelos_e_imagens(db).await?;
    Ok(DadosCampo {
        gerado_em: eng_plataforma::tempo::agora(),
        empresa: nome,
        rt_nome: empresa.responsavel_tecnico,
        rt_crea: empresa.registro_crea,
        ajustes,
        logo,
        equipamentos,
        clientes: clientes(db).await?,
        tipos: tipos_no_campo,
        obras: obras::listar(db, None, false)
            .await?
            .into_iter()
            .map(|o| ObraNoCampo {
                id: o.id,
                dados: o.dados,
            })
            .collect(),
        arquivos,
        mudancas: Mudancas::situacoes_recentes(db)
            .await?
            .into_iter()
            .map(|(uuid, situacao, local_id, resultado_id)| SituacaoMudanca {
                uuid,
                situacao,
                local_id,
                resultado_id,
            })
            .collect(),
        modelos,
        imagens,
        logos_clientes,
        inspecoes: inspecoes_recentes(db, &equipamentos_ids).await?,
        historico,
        laudos,
        temas: crate::temas::listar(db, false).await?,
        biblioteca: crate::imagens::listar(db, false).await?,
    })
}

/// Quantas inspeções de cada equipamento vão ao celular (as mais novas).
const INSPECOES_POR_EQUIPAMENTO: usize = 3;

/// As últimas inspeções de cada equipamento (F15-R05), sem as arquivadas.
async fn inspecoes_recentes(db: &Db, equipamentos: &[i64]) -> Resultado<Vec<InspecaoNoCampo>> {
    let mut l = Vec::new();
    for e in equipamentos {
        for r in inspecoes::do_equipamento(db, *e)
            .await?
            .into_iter()
            .filter(|r| !r.arquivada)
            .take(INSPECOES_POR_EQUIPAMENTO)
        {
            let i = inspecoes::ver(db, r.id).await?;
            let uuid = crate::inspecoes_repositorio::Inspecoes::buscar(db, r.id)
                .await?
                .uuid;
            l.push(InspecaoNoCampo {
                id: r.id,
                uuid,
                resumo: r,
                itens: i.itens,
                observacoes: i.observacoes,
                assinaturas: i.assinaturas,
                modelo_id: i.modelo_id,
            });
        }
    }
    Ok(l)
}

/// Os clientes em uso (só os marcados como cliente).
async fn clientes(db: &Db) -> Resultado<Vec<ClienteNoCampo>> {
    let f = FiltroParceiros {
        busca: None,
        papel: Some("cliente"),
        arquivados: false,
    };
    Ok(eng_erp_cadastro::parceiro::listar(db, &f)
        .await?
        .into_iter()
        .map(|p| ClienteNoCampo {
            id: p.id,
            cnpj: p.documento.filter(|_| p.tipo_pessoa == "pj"),
            telefone: p.telefone,
            email: p.email,
            cidade: p.cidade,
            uf: p.uf,
            nome: p
                .nome_fantasia
                .filter(|n| !n.trim().is_empty())
                .unwrap_or(p.nome),
        })
        .collect())
}

/// Os arquivos dos equipamentos (a última revisão de cada documento ativo).
async fn arquivos(db: &Db, equipamentos: &[EquipamentoNoCampo]) -> Resultado<Vec<ArquivoNoCampo>> {
    let mut l = Vec::new();
    for e in equipamentos {
        let f = FiltroDocumentos {
            alvo: Some("equipamento"),
            alvo_id: Some(e.resumo.id),
            ..Default::default()
        };
        for d in eng_erp_documentos::servico::listar(db, &f, None).await? {
            let completo = eng_erp_documentos::servico::ver(db, d.id).await?;
            let Some(r) = completo.revisoes.iter().max_by_key(|r| r.revisao) else {
                continue;
            };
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
