//! As inspeções para as telas e para a sincronia do celular (F8-R04, F8-R05, F8-R07, F8-R08):
//! começar (o checklist e as pendências abertas), registrar (uma vez por `uuid`, com as pendências e a
//! auditoria na mesma transação), guardar e mostrar as fotos, ver, listar e arquivar.

use crate::inspecao::{
    self, Aberta, Assinatura, Foto, ItemRespondido, NovaInspecao, Passo, PassoPendencia, Pendencia,
    PlanoPendencias, Resposta,
};
use crate::inspecoes_repositorio::{Inspecoes, LinhaInspecao, Origem, Pendencias};
use crate::modelo::ItemChecklist;
use crate::modelos_repositorio::Modelos;
use crate::relatorio_inspecao;
use crate::repositorio::{Equipamentos, LinhaAjustes};
use crate::servico::{self, ResumoEquipamento};
use base64::Engine;
use eng_erp_cadastro::empresa::modelo::Empresa;
use eng_erp_inspecao_base::modelo_checklist::AssinaturaPedida;
use eng_plataforma::banco::{auditar, proximo_codigo};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::arquivos;
use eng_sistema::db::{hoje, Db};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Maior foto aceita depois de decodificada (a tela reduz antes; uma foto do celular cabe).
pub const FOTO_MAXIMA: usize = 15 * 1024 * 1024;

/// O que o RT precisa para começar a inspeção de um equipamento.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ComecoInspecao {
    /// O equipamento, com a obra e o prazo.
    pub equipamento: ResumoEquipamento,
    /// O checklist (o do equipamento ou, na primeira vez, o modelo do tipo).
    pub checklist: Vec<ItemChecklist>,
    /// As pendências abertas, para o RT responder "corrigido" ou "ainda pendente".
    pub pendencias: Vec<Pendencia>,
    /// O modelo de checklist do tipo (F11-R02): o id vai na inspeção e as assinaturas pedidas fecham ela.
    #[ts(optional = nullable)]
    pub modelo: Option<ModeloNaInspecao>,
}

/// O que a inspeção precisa do modelo: o id, o nome e as assinaturas pedidas.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ModeloNaInspecao {
    /// Id.
    pub id: i64,
    /// O nome.
    pub nome: String,
    /// As assinaturas pedidas.
    pub assinaturas: Vec<AssinaturaPedida>,
}

/// Uma inspeção na lista (a ficha do equipamento e o calendário).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ResumoInspecao {
    /// Id.
    pub id: i64,
    /// Código (INS-2026-0001).
    pub codigo: String,
    /// O equipamento.
    pub equipamento_id: i64,
    /// A obra.
    pub obra_id: i64,
    /// O nome da obra.
    pub obra_nome: String,
    /// O dia.
    pub data: chrono::NaiveDate,
    /// Quantos itens conformes.
    pub conformes: i64,
    /// Quantos não conformes.
    pub nao_conformes: i64,
    /// Quantos não se aplicam.
    pub nao_se_aplica: i64,
    /// O documento do cliente com o PDF.
    pub documento_id: Option<i64>,
    /// celular ou erp.
    pub origem: String,
    /// Arquivada.
    pub arquivada: bool,
}

/// A inspeção inteira (a tela e o relatório).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct InspecaoCompleta {
    /// O resumo.
    pub resumo: ResumoInspecao,
    /// Os itens com as respostas, as observações e as fotos.
    pub itens: Vec<ItemRespondido>,
    /// Observações gerais.
    pub observacoes: Option<String>,
    /// O RT no dia.
    pub rt_nome: Option<String>,
    /// O CREA do RT no dia.
    pub rt_crea: Option<String>,
    /// As pendências que abriram nesta inspeção.
    pub pendencias_novas: Vec<Pendencia>,
    /// As que foram corrigidas nela.
    pub pendencias_corrigidas: Vec<Pendencia>,
    /// As que continuam depois dela.
    pub pendencias_continuam: Vec<Pendencia>,
    /// As assinaturas (F11-R05).
    pub assinaturas: Vec<Assinatura>,
    /// O modelo que seguiu (F11-R02).
    #[ts(optional = nullable)]
    pub modelo_id: Option<i64>,
}

/// O resumo de uma linha.
pub(crate) fn resumo(l: &LinhaInspecao) -> ResumoInspecao {
    let conta = |r: Resposta| l.itens.0.iter().filter(|i| i.resposta == r).count() as i64;
    ResumoInspecao {
        id: l.id,
        codigo: l.codigo.clone(),
        equipamento_id: l.equipamento_id,
        obra_id: l.obra_id,
        obra_nome: l.obra_nome.clone(),
        data: l.data,
        conformes: conta(Resposta::Conforme),
        nao_conformes: conta(Resposta::NaoConforme),
        nao_se_aplica: conta(Resposta::NaoSeAplica),
        documento_id: l.documento_id,
        origem: l.origem.clone(),
        arquivada: l.arquivado_em.is_some(),
    }
}

/// O checklist e as pendências abertas para começar (o celular também guarda isso para trabalhar sem rede).
pub async fn comecar(db: &Db, equipamento_id: i64) -> Resultado<ComecoInspecao> {
    let e = servico::ver(db, equipamento_id).await?;
    if e.resumo.obra_id.is_none() {
        return Err(Erro::Regra("O equipamento não está em nenhuma obra".into()));
    }
    Ok(ComecoInspecao {
        equipamento: e.resumo,
        checklist: e.checklist,
        pendencias: e.pendencias.into_iter().filter(|p| p.aberta).collect(),
        modelo: e.modelo.map(|m| ModeloNaInspecao {
            id: m.id,
            nome: m.dados.nome,
            assinaturas: m.dados.assinaturas,
        }),
    })
}

/// Registra a inspeção (do celular ou da tela). A mesma inspeção (o mesmo `uuid`) entra uma vez só:
/// a segunda chegada devolve a primeira. Grava a inspeção, as pendências e o checklist do equipamento,
/// tudo com a auditoria, numa transação. Devolve o id.
pub async fn registrar(db: &Db, nova: NovaInspecao, origem: &str) -> Resultado<i64> {
    let empresa = eng_erp_cadastro::empresa::ver(db).await?;
    let ajustes = LinhaAjustes::ler(db).await?;
    let mut tx = db.begin().await?;
    let id = registrar_na_transacao(&mut tx, nova, origem, &empresa, &ajustes).await?;
    tx.commit().await?;
    Ok(id)
}

/// O mesmo que [`registrar`], dentro da transação de quem chama (a importação do celular, F8-R13,
/// grava a inspeção do equipamento novo junto com a mudança aceita). Não faz o commit.
pub async fn registrar_na_transacao(
    tx: &mut Tx<'_>,
    nova: NovaInspecao,
    origem: &str,
    empresa: &Empresa,
    ajustes: &crate::modelo::Ajustes,
) -> Resultado<i64> {
    let n = inspecao::conferir(nova, hoje())?;
    if let Some(id) = Inspecoes::por_uuid(tx, &n.uuid).await? {
        return Ok(id);
    }
    // F32-R04: a vistoria que volta de um celular depois de o computador ser formatado cita fotos do cofre antigo
    let n = crate::fotos_perdidas::sem_as_perdidas(n);
    Equipamentos::travar(tx, n.equipamento_id).await?;
    let estadia_id = Inspecoes::estadia_na_data(tx, n.equipamento_id, n.data)
        .await?
        .ok_or_else(|| Erro::Regra("O equipamento não estava em nenhuma obra nessa data".into()))?;
    // o modelo que a inspeção seguiu; o que não existe mais no ERP fica de fora (a inspeção do celular entra assim mesmo)
    let modelo = match n.modelo_id {
        Some(m) => Modelos::ler(tx, m).await?,
        None => None,
    };
    let o = Origem {
        estadia_id,
        rt_nome: empresa.responsavel_tecnico.as_deref(),
        rt_crea: empresa.registro_crea.as_deref(),
        origem,
        modelo_id: modelo.as_ref().map(|l| l.id),
    };
    let codigo = proximo_codigo(tx, "INS").await?;
    let id = Inspecoes::inserir(tx, &codigo, &n, &o).await?;
    auditar::<(), _>(tx, "inspecao", id, "registrar", None, Some(&n)).await?;
    let (plano, abertas) = gravar_pendencias(tx, id, &n).await?;
    let checklist = inspecao::checklist_de(&n.itens);
    Equipamentos::gravar_checklist(tx, n.equipamento_id, &checklist).await?;
    auditar::<(), _>(
        tx,
        "equipamento",
        n.equipamento_id,
        "checklist",
        None,
        Some(&checklist),
    )
    .await?;
    // o PDF e o documento da locadora entram na mesma transação (F8-R08)
    let fontes = relatorio_inspecao::Fontes {
        inspecao_id: id,
        codigo: &codigo,
        estadia_id,
        plano: &plano,
        abertas: &abertas,
        empresa,
        ajustes,
        modelo: modelo.as_ref().map(|l| &l.dados.0),
    };
    relatorio_inspecao::gravar(tx, &n, &fontes).await?;
    Ok(id)
}

/// Aplica o plano das pendências (F8-R05): abre as novas, fecha as corrigidas, anota as que continuam.
/// Devolve o plano e as pendências que estavam abertas (o relatório usa).
async fn gravar_pendencias(
    tx: &mut Tx<'_>,
    inspecao_id: i64,
    n: &NovaInspecao,
) -> Resultado<(PlanoPendencias, Vec<Pendencia>)> {
    let abertas: Vec<Pendencia> = Pendencias::abertas_travadas(tx, n.equipamento_id)
        .await?
        .iter()
        .map(|l| l.pendencia())
        .collect();
    let lista: Vec<Aberta> = abertas
        .iter()
        .map(|p| Aberta {
            id: p.id,
            item_id: p.item_id.clone(),
        })
        .collect();
    let plano = inspecao::planejar(n, &lista)?;
    let passo = |passo, observacao: &Option<String>, fotos: &Vec<Foto>| PassoPendencia {
        inspecao_id,
        data: n.data,
        passo,
        observacao: observacao.clone(),
        fotos: fotos.clone(),
    };
    for k in &plano.novas {
        let i = &n.itens[*k];
        let p = passo(Passo::Aberta, &i.observacao, &i.fotos);
        let r = i.definicao.responsavel;
        let pid = Pendencias::abrir(tx, n.equipamento_id, &i.id, &i.texto, r, &p).await?;
        auditar::<(), _>(tx, "pendencia", pid, "abrir", None, Some(&p)).await?;
    }
    // F14-R02: as pendências fora do checklist abrem com a inspeção; o item "fora-…" nunca bate com uma pergunta
    for (k, f) in n.fora_do_checklist.iter().enumerate() {
        let p = passo(Passo::Aberta, &f.observacao, &f.fotos);
        let item = format!("fora-{inspecao_id}-{}", k + 1);
        let pid = Pendencias::abrir(
            tx,
            n.equipamento_id,
            &item,
            &f.texto_da_pendencia(),
            f.responsavel,
            &p,
        )
        .await?;
        auditar::<(), _>(tx, "pendencia", pid, "abrir", None, Some(&p)).await?;
    }
    for (lista, tipo, acao) in [
        (&plano.corrigidas, Passo::Corrigida, "corrigir"),
        (&plano.continuam, Passo::AindaPendente, "continuar"),
    ] {
        for r in lista {
            let p = passo(tipo, &r.observacao, &r.fotos);
            Pendencias::passo(tx, r.pendencia_id, &p).await?;
            auditar::<(), _>(tx, "pendencia", r.pendencia_id, acao, None, Some(&p)).await?;
            // o RT trocou quem resolve nesta visita (F18-R01)
            if let Some(quem) = r.responsavel {
                Pendencias::trocar_responsavel(tx, r.pendencia_id, quem).await?;
                auditar::<(), _>(
                    tx,
                    "pendencia",
                    r.pendencia_id,
                    "responsavel",
                    None,
                    Some(&quem),
                )
                .await?;
            }
        }
    }
    Ok((plano, abertas))
}

/// A inspeção inteira, com as pendências que passaram por ela.
pub async fn ver(db: &Db, id: i64) -> Resultado<InspecaoCompleta> {
    let l = Inspecoes::buscar(db, id).await?;
    let pendencias: Vec<Pendencia> = Pendencias::da_inspecao(db, id)
        .await?
        .iter()
        .map(|p| p.pendencia())
        .collect();
    // o passo desta inspeção em cada pendência diz se ela abriu, continuou ou fechou aqui
    let com_passo = |alvo: Passo| -> Vec<Pendencia> {
        pendencias
            .iter()
            .filter(|p| passou(p, id, alvo))
            .cloned()
            .collect()
    };
    Ok(InspecaoCompleta {
        resumo: resumo(&l),
        itens: l.itens.0.clone(),
        observacoes: l.observacoes.clone(),
        rt_nome: l.rt_nome.clone(),
        rt_crea: l.rt_crea.clone(),
        pendencias_novas: com_passo(Passo::Aberta),
        pendencias_corrigidas: com_passo(Passo::Corrigida),
        pendencias_continuam: com_passo(Passo::AindaPendente),
        assinaturas: l.assinaturas.0.clone(),
        modelo_id: l.modelo_id,
    })
}

/// A pendência teve o passo `alvo` na inspeção `id`. A que abriu e fechou na mesma inspeção (a correção desfez a
/// não conformidade, fase 15) não conta em nenhuma lista.
pub(crate) fn passou(p: &Pendencia, id: i64, alvo: Passo) -> bool {
    let teve = |x: Passo| {
        p.historico
            .iter()
            .any(|h| h.inspecao_id == id && h.passo == x)
    };
    teve(alvo) && !(teve(Passo::Aberta) && teve(Passo::Corrigida))
}

/// As inspeções do equipamento, da mais nova para a mais antiga.
pub async fn do_equipamento(db: &Db, equipamento_id: i64) -> Resultado<Vec<ResumoInspecao>> {
    Ok(Inspecoes::do_equipamento(db, equipamento_id)
        .await?
        .iter()
        .map(resumo)
        .collect())
}

/// Arquiva (ou desarquiva) a inspeção lançada por engano: a arquivada não conta para o prazo.
pub async fn arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<InspecaoCompleta> {
    let mut tx = db.begin().await?;
    Inspecoes::travar(&mut tx, id).await?;
    Inspecoes::arquivar(&mut tx, id, arquivar).await?;
    let acao = if arquivar { "arquivar" } else { "desarquivar" };
    auditar::<(), ()>(&mut tx, "inspecao", id, acao, None, None).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// O tipo da imagem pela extensão; `None` = não é uma foto aceita.
fn tipo_da_foto(extensao: &str) -> Option<&'static str> {
    match extensao {
        "jpg" | "jpeg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

/// Guarda a foto (`conteudo` em base64, com ou sem o prefixo `data:`) no cofre. A foto entra antes da
/// inspeção (a sincronia manda as fotos e depois a inspeção que cita o SHA-256 delas).
pub async fn guardar_foto(nome: &str, conteudo: &str) -> Resultado<Foto> {
    let ext = arquivos::extensao(nome).to_ascii_lowercase();
    if tipo_da_foto(&ext).is_none() {
        return Err(Erro::validacao("fotos", "Só fotos JPG, PNG ou WEBP"));
    }
    let b64 = conteudo.split_once(',').map(|(_, b)| b).unwrap_or(conteudo);
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .map_err(|_| Erro::validacao("fotos", "A foto não chegou inteira"))?;
    if bytes.is_empty() || bytes.len() > FOTO_MAXIMA {
        return Err(Erro::validacao(
            "fotos",
            "Foto vazia ou grande demais (até 15 MB)",
        ));
    }
    let nome = format!("foto.{ext}");
    let g = tokio::task::spawn_blocking(move || arquivos::guardar_bytes(&nome, &bytes))
        .await
        .map_err(|e| Erro::Regra(e.to_string()))??;
    Ok(Foto {
        sha256: g.sha256,
        extensao: g.extensao,
    })
}

/// Os bytes de uma foto do cofre (o relatório em PDF usa).
pub async fn ler_foto(f: &Foto) -> Resultado<Vec<u8>> {
    inspecao::conferir_foto(f)?;
    tokio::fs::read(arquivos::caminho(&f.sha256, &f.extensao))
        .await
        .map_err(|_| Erro::NaoEncontrado("Foto".into()))
}

/// A foto do cofre como endereço `data:` (para a tela).
pub async fn endereco_da_foto(f: &Foto) -> Resultado<String> {
    let mime =
        tipo_da_foto(&f.extensao).ok_or_else(|| Erro::validacao("extensao", "Não é uma foto"))?;
    let bytes = ler_foto(f).await?;
    Ok(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}
