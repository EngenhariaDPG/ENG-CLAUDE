//! Os equipamentos para as telas (F8-R01 e F8-R02): listar com a próxima inspeção e a situação, ver a
//! ficha com o histórico das obras, gravar, arquivar, levar a uma obra, tirar da obra, corrigir a
//! liberação e a periodicidade, e o checklist do equipamento (o do tipo até o RT montar o dele).
//! Toda gravação é auditada na mesma transação.

use crate::inspecao::Pendencia;
use crate::inspecoes::{self, ResumoInspecao};
use crate::inspecoes_repositorio::Pendencias;
use crate::modelo::{self, DadosEquipamento, IdaParaObra, ItemChecklist};
use crate::periodicidade::{self, Periodicidade, Situacao};
use crate::repositorio::{
    Equipamentos, Estadias, Filtro, LinhaAjustes, LinhaEquipamento, LinhaEstadia, Obras, Tipos,
};
use crate::tipos::{self, TipoEquipamento};
use chrono::NaiveDate;
use eng_plataforma::banco::{auditar, proximo_codigo};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{hoje, Db};
use serde::Serialize;
use serde_json::json;
use ts_rs::TS;

/// Um equipamento na lista, com a obra atual e o prazo da próxima inspeção.
#[derive(Debug, Clone, Serialize, serde::Deserialize, TS, PartialEq)]
pub struct ResumoEquipamento {
    /// Id.
    pub id: i64,
    /// Código (EQP-2026-0001).
    pub codigo: String,
    /// Como o RT chama o equipamento.
    pub identificacao: String,
    /// O tipo.
    pub tipo_id: i64,
    /// O nome do tipo.
    pub tipo_nome: String,
    /// O cliente (a locadora).
    pub parceiro_id: i64,
    /// O nome do cliente.
    pub parceiro_nome: String,
    /// O número de série.
    pub numero_serie: Option<String>,
    /// A obra atual (vazia = fora de obra).
    pub obra_id: Option<i64>,
    /// O nome da obra atual.
    pub obra_nome: Option<String>,
    /// A construtora da obra atual.
    pub construtora: Option<String>,
    /// A liberação inicial na obra atual.
    pub liberacao_inicial: Option<NaiveDate>,
    /// A periodicidade na obra atual.
    pub periodicidade: Option<Periodicidade>,
    /// A última inspeção feita na obra atual.
    pub ultima_inspecao: Option<NaiveDate>,
    /// A próxima inspeção (vazia = fora de obra).
    pub proxima: Option<NaiveDate>,
    /// A situação do prazo: atrasada, próxima (dentro do aviso) ou depois.
    pub situacao: Option<Situacao>,
    /// Arquivado.
    pub arquivado: bool,
}

/// Uma passagem do equipamento por uma obra (a aberta é a atual).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct Estadia {
    /// Id.
    pub id: i64,
    /// O equipamento.
    pub equipamento_id: i64,
    /// O código do equipamento.
    pub equipamento_codigo: String,
    /// Como o equipamento se chama.
    pub equipamento_nome: String,
    /// A obra.
    pub obra_id: i64,
    /// O nome da obra.
    pub obra_nome: String,
    /// A construtora.
    pub construtora: Option<String>,
    /// A entrada na obra.
    pub entrada: NaiveDate,
    /// A liberação inicial: a periodicidade conta daqui.
    pub liberacao_inicial: NaiveDate,
    /// A periodicidade.
    pub periodicidade: Periodicidade,
    /// A saída (vazia = está lá).
    pub saida: Option<NaiveDate>,
}

/// O equipamento com tudo o que a ficha mostra.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct EquipamentoCompleto {
    /// O resumo (com a obra atual e o prazo).
    pub resumo: ResumoEquipamento,
    /// A ficha.
    pub dados: DadosEquipamento,
    /// O tipo, com os campos próprios.
    pub tipo: TipoEquipamento,
    /// O checklist da próxima inspeção.
    pub checklist: Vec<ItemChecklist>,
    /// O checklist ainda é o modelo do tipo (o RT não montou o dele).
    pub checklist_do_tipo: bool,
    /// O modelo de checklist do tipo (F11-R02): as perguntas, as assinaturas pedidas e o relatório saem dele.
    #[ts(optional = nullable)]
    pub modelo: Option<crate::modelos::ModeloChecklist>,
    /// As obras, da atual para a mais antiga.
    pub obras: Vec<Estadia>,
    /// As pendências: as abertas primeiro (da mais antiga), depois as corrigidas.
    pub pendencias: Vec<Pendencia>,
    /// As inspeções, da mais nova para a mais antiga.
    pub inspecoes: Vec<ResumoInspecao>,
}

/// O resumo de uma linha, com o prazo visto de `hoje` e o aviso em dias.
pub(crate) fn resumo(
    l: &LinhaEquipamento,
    hoje: NaiveDate,
    aviso_dias: i32,
) -> Resultado<ResumoEquipamento> {
    let p = l.periodicidade()?;
    let proxima = match (p, l.liberacao_inicial) {
        (Some(p), Some(lib)) => periodicidade::proxima(p, lib, l.ultima_inspecao, None),
        _ => None,
    };
    Ok(ResumoEquipamento {
        id: l.id,
        codigo: l.codigo.clone(),
        identificacao: l.dados().identificacao,
        tipo_id: l.tipo_id,
        tipo_nome: l.tipo_nome.clone(),
        parceiro_id: l.parceiro_id,
        parceiro_nome: l.parceiro_nome.clone(),
        numero_serie: l.dados().numero_serie,
        obra_id: l.obra_id,
        obra_nome: l.obra_nome.clone(),
        construtora: l.construtora.clone(),
        liberacao_inicial: l.liberacao_inicial,
        periodicidade: p,
        ultima_inspecao: l.ultima_inspecao,
        proxima,
        situacao: proxima.map(|d| periodicidade::situacao(d, hoje, aviso_dias)),
        arquivado: l.arquivado_em.is_some(),
    })
}

/// A estadia para a tela.
pub(crate) fn estadia(l: &LinhaEstadia) -> Resultado<Estadia> {
    Ok(Estadia {
        id: l.id,
        equipamento_id: l.equipamento_id,
        equipamento_codigo: l.equipamento_codigo.clone(),
        equipamento_nome: l.equipamento_nome.clone(),
        obra_id: l.obra_id,
        obra_nome: l.obra_nome.clone(),
        construtora: l.construtora.clone(),
        entrada: l.entrada,
        liberacao_inicial: l.liberacao_inicial,
        periodicidade: l.periodicidade()?,
        saida: l.saida,
    })
}

/// A lista de equipamentos.
pub async fn listar(db: &Db, f: &Filtro<'_>) -> Resultado<Vec<ResumoEquipamento>> {
    let aviso = LinhaAjustes::ler(db).await?.aviso_dias;
    let h = hoje();
    Equipamentos::listar(db, f)
        .await?
        .iter()
        .map(|l| resumo(l, h, aviso))
        .collect()
}

/// A ficha do equipamento.
pub async fn ver(db: &Db, id: i64) -> Resultado<EquipamentoCompleto> {
    let l = Equipamentos::buscar(db, id).await?;
    let aviso = LinhaAjustes::ler(db).await?.aviso_dias;
    let tipo = tipos::para_tela(&Tipos::buscar(db, l.tipo_id).await?)?;
    let proprio = l.checklist.0.clone();
    // com o modelo no tipo (F11-R02), a inspeção nova começa sempre pelas perguntas atuais do modelo; sem ele, pelo
    // checklist do equipamento (F8-R04) ou, na primeira vez, pelo do tipo
    let modelo = crate::modelos::do_tipo(db, tipo.dados.modelo_id).await?;
    let checklist_do_tipo = modelo.is_some() || proprio.is_empty();
    let checklist = match &modelo {
        Some(m) => m.dados.itens.clone(),
        None if proprio.is_empty() => tipo.dados.checklist.clone(),
        None => proprio,
    };
    let obras = Estadias::do_equipamento(db, id).await?;
    Ok(EquipamentoCompleto {
        resumo: resumo(&l, hoje(), aviso)?,
        dados: l.dados(),
        checklist,
        checklist_do_tipo,
        modelo,
        tipo,
        obras: obras.iter().map(estadia).collect::<Resultado<_>>()?,
        pendencias: Pendencias::do_equipamento(db, id)
            .await?
            .iter()
            .map(|p| p.pendencia())
            .collect(),
        inspecoes: inspecoes::do_equipamento(db, id).await?,
    })
}

/// Grava a ficha (sem `id`, cria). Os campos próprios seguem o tipo escolhido.
pub async fn salvar(
    db: &Db,
    id: Option<i64>,
    dados: DadosEquipamento,
) -> Resultado<EquipamentoCompleto> {
    let mut tx = db.begin().await?;
    let id = salvar_na_transacao(&mut tx, id, dados).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// O mesmo que [`salvar`], dentro da transação de quem chama (a importação do celular, F8-R13).
/// Devolve o id; não faz o commit.
pub async fn salvar_na_transacao(
    tx: &mut eng_plataforma::Tx<'_>,
    id: Option<i64>,
    dados: DadosEquipamento,
) -> Resultado<i64> {
    let tipo = Tipos::travar(tx, dados.tipo_id)
        .await
        .map_err(|_| Erro::validacao("tipo_id", "Escolha o tipo do equipamento"))?;
    let d = modelo::conferir_equipamento(dados, &tipo.dados()?.campos)?;
    if !Equipamentos::cliente_existe(tx, d.parceiro_id).await? {
        return Err(Erro::validacao("parceiro_id", "Escolha o cliente"));
    }
    match id {
        None => {
            if tipo.arquivado_em.is_some() {
                return Err(Erro::validacao("tipo_id", "Este tipo está arquivado"));
            }
            let codigo = proximo_codigo(tx, "EQP").await?;
            let id = Equipamentos::inserir(tx, &codigo, &d).await?;
            auditar::<(), _>(tx, "equipamento", id, "criar", None, Some(&d)).await?;
            Ok(id)
        }
        Some(id) => {
            let antigo = Equipamentos::travar(tx, id).await?.dados();
            Equipamentos::atualizar(tx, id, &d).await?;
            auditar(tx, "equipamento", id, "editar", Some(&antigo), Some(&d)).await?;
            Ok(id)
        }
    }
}

/// Arquiva (ou desarquiva). Um equipamento numa obra sai da obra antes.
pub async fn arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<EquipamentoCompleto> {
    let mut tx = db.begin().await?;
    let l = Equipamentos::travar(&mut tx, id).await?;
    if arquivar && l.estadia_id.is_some() {
        return Err(Erro::Regra(
            "O equipamento está numa obra: marque a saída antes de arquivar".into(),
        ));
    }
    Equipamentos::arquivar(&mut tx, id, arquivar).await?;
    let acao = if arquivar { "arquivar" } else { "desarquivar" };
    auditar::<(), ()>(&mut tx, "equipamento", id, acao, None, None).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Leva o equipamento a uma obra, com a liberação inicial e a periodicidade (vazia = a do tipo). Se
/// ele está em outra obra, ela fecha com a saída `saida_anterior` (vazia = a entrada na nova).
pub async fn levar(
    db: &Db,
    id: i64,
    ida: IdaParaObra,
    saida_anterior: Option<NaiveDate>,
) -> Resultado<EquipamentoCompleto> {
    let mut tx = db.begin().await?;
    levar_na_transacao(&mut tx, id, ida, saida_anterior).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// O mesmo que [`levar`], dentro da transação de quem chama (a importação do celular, F8-R13).
pub async fn levar_na_transacao(
    tx: &mut eng_plataforma::Tx<'_>,
    id: i64,
    ida: IdaParaObra,
    saida_anterior: Option<NaiveDate>,
) -> Resultado<()> {
    let l = Equipamentos::travar(tx, id).await?;
    if l.arquivado_em.is_some() {
        return Err(Erro::Regra(
            "Equipamento arquivado: desarquive para levar a uma obra".into(),
        ));
    }
    let obra = Obras::travar(tx, ida.obra_id)
        .await
        .map_err(|_| Erro::validacao("obra_id", "Escolha a obra"))?;
    if obra.arquivado_em.is_some() {
        return Err(Erro::validacao("obra_id", "Esta obra está arquivada"));
    }
    let padrao = Tipos::travar(tx, l.tipo_id).await?.dados()?.periodicidade;
    let (entrada, p) = modelo::conferir_ida(&ida, padrao)?;
    if let Some(atual) = l.estadia_id {
        if l.obra_id == Some(ida.obra_id) {
            return Err(Erro::Regra(
                "O equipamento já está nesta obra: corrija a liberação na obra atual".into(),
            ));
        }
        fechar(tx, id, atual, saida_anterior.unwrap_or(entrada)).await?;
    }
    let nova = Estadias::abrir(tx, id, ida.obra_id, entrada, ida.liberacao_inicial, p).await?;
    let registro = json!({ "estadia_id": nova, "obra_id": ida.obra_id, "entrada": entrada,
        "liberacao_inicial": ida.liberacao_inicial, "periodicidade": p });
    auditar::<(), _>(tx, "equipamento", id, "levar_a_obra", None, Some(&registro)).await
}

/// Fecha a estadia aberta com a saída (a saída não vem antes da entrada) e audita.
async fn fechar(
    tx: &mut eng_plataforma::Tx<'_>,
    id: i64,
    estadia_id: i64,
    saida: NaiveDate,
) -> Resultado<()> {
    let s = Estadias::travar(tx, estadia_id).await?;
    if saida < s.entrada {
        return Err(Erro::validacao(
            "saida",
            format!(
                "A saída não pode ser antes da entrada na obra ({})",
                s.entrada.format("%d/%m/%Y")
            ),
        ));
    }
    Estadias::fechar(tx, estadia_id, saida).await?;
    let registro = json!({ "estadia_id": estadia_id, "obra_id": s.obra_id, "saida": saida });
    auditar::<(), _>(tx, "equipamento", id, "sair_da_obra", None, Some(&registro)).await
}

/// Tira o equipamento da obra atual, com a data da saída: o cálculo da próxima inspeção para.
pub async fn retirar(db: &Db, id: i64, saida: NaiveDate) -> Resultado<EquipamentoCompleto> {
    let mut tx = db.begin().await?;
    retirar_na_transacao(&mut tx, id, saida).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// O mesmo que [`retirar`], dentro da transação de quem chama (a importação do celular, F8-R13).
pub async fn retirar_na_transacao(
    tx: &mut eng_plataforma::Tx<'_>,
    id: i64,
    saida: NaiveDate,
) -> Resultado<()> {
    let l = Equipamentos::travar(tx, id).await?;
    let Some(atual) = l.estadia_id else {
        return Err(Erro::Regra("O equipamento não está em nenhuma obra".into()));
    };
    fechar(tx, id, atual, saida).await
}

/// Corrige a entrada, a liberação inicial e a periodicidade de uma passagem por obra.
pub async fn corrigir_estadia(
    db: &Db,
    estadia_id: i64,
    entrada: Option<NaiveDate>,
    liberacao_inicial: NaiveDate,
    periodicidade: Periodicidade,
) -> Resultado<EquipamentoCompleto> {
    let mut tx = db.begin().await?;
    let s = Estadias::travar(&mut tx, estadia_id).await?;
    let ida = IdaParaObra {
        obra_id: s.obra_id,
        entrada,
        liberacao_inicial,
        periodicidade: Some(periodicidade),
    };
    let (entrada, p) = modelo::conferir_ida(&ida, periodicidade)?;
    if s.saida.is_some_and(|saida| saida < entrada) {
        return Err(Erro::validacao(
            "entrada",
            "A entrada não pode ser depois da saída da obra",
        ));
    }
    let antes = json!({ "entrada": s.entrada, "liberacao_inicial": s.liberacao_inicial, "periodicidade": s.periodicidade()? });
    let depois =
        json!({ "entrada": entrada, "liberacao_inicial": liberacao_inicial, "periodicidade": p });
    Estadias::corrigir(&mut tx, estadia_id, entrada, liberacao_inicial, p).await?;
    auditar(
        &mut tx,
        "equipamento",
        s.equipamento_id,
        "corrigir_obra",
        Some(&antes),
        Some(&depois),
    )
    .await?;
    tx.commit().await?;
    ver(db, s.equipamento_id).await
}

/// Grava o checklist do equipamento (o que o RT montou): a próxima inspeção começa por ele.
pub async fn salvar_checklist(
    db: &Db,
    id: i64,
    itens: Vec<ItemChecklist>,
) -> Resultado<EquipamentoCompleto> {
    let itens = modelo::conferir_checklist(itens)?;
    let mut tx = db.begin().await?;
    let antes = Equipamentos::travar(&mut tx, id).await?.checklist.0;
    Equipamentos::gravar_checklist(&mut tx, id, &itens).await?;
    auditar(
        &mut tx,
        "equipamento",
        id,
        "checklist",
        Some(&antes),
        Some(&itens),
    )
    .await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Guarda o checklist do equipamento como o modelo do tipo dele (F8-R09), quando o RT pede.
pub async fn checklist_para_o_tipo(db: &Db, id: i64) -> Resultado<TipoEquipamento> {
    let mut tx = db.begin().await?;
    let l = Equipamentos::travar(&mut tx, id).await?;
    if l.checklist.0.is_empty() {
        return Err(Erro::Regra(
            "O equipamento ainda usa o checklist do tipo".into(),
        ));
    }
    let antes = Tipos::travar(&mut tx, l.tipo_id).await?.dados()?.checklist;
    Tipos::gravar_checklist(&mut tx, l.tipo_id, &l.checklist.0).await?;
    auditar(
        &mut tx,
        "equipamento_tipo",
        l.tipo_id,
        "checklist",
        Some(&antes),
        Some(&l.checklist.0),
    )
    .await?;
    tx.commit().await?;
    tipos::para_tela(&Tipos::buscar(db, l.tipo_id).await?)
}
