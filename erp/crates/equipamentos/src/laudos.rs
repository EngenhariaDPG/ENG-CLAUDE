//! O laudo técnico da inspeção (fase 12, F12-R01 e F12-R03): a sugestão da conclusão pela inspeção, a prévia em PDF
//! e a emissão. O laudo nasce ao emitir, com o número LAU-ano-sequência; o PDF vai para os documentos do cliente (a
//! locadora), como o relatório da inspeção. Emitir de novo cria a revisão nova do mesmo documento. Nada é apagado;
//! toda gravação é auditada na mesma transação.
//!
//! Os dados vêm da inspeção gravada (as respostas, as pendências e as assinaturas) e do cadastro de hoje (a obra, o
//! equipamento e o RT), montados por [`relatorio_inspecao::montar`], o mesmo do PDF da inspeção. O desenho segue o
//! laudo do modelo de checklist que a inspeção seguiu; sem modelo, o laudo padrão.

use crate::inspecao::{NovaInspecao, Pendencia, PlanoPendencias};
use crate::inspecoes::{self, InspecaoCompleta, ResumoInspecao};
use crate::inspecoes_repositorio::Inspecoes;
use crate::laudos_repositorio::{Emissao, Laudos, LinhaLaudo};
use crate::modelos_repositorio::Modelos;
use crate::relatorio_inspecao::{self, Fontes, Montado};
use crate::repositorio::LinhaAjustes;
use base64::Engine;
use chrono::NaiveDate;
use eng_erp_documentos::modelo::{AlvoDocumento, DadosDocumento};
use eng_erp_inspecao_base::laudo::{sugerir, Conclusao};
use eng_erp_inspecao_base::modelo_checklist::DadosModelo;
use eng_erp_inspecao_base::pdf::layout::{Layout, CHAVES};
use eng_erp_inspecao_base::pdf::relatorio::{
    self, ConclusaoDoRelatorio, PendenciaDoRelatorio, Valor,
};
use eng_plataforma::banco::{auditar, proximo_codigo};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::arquivos;
use eng_sistema::db::{hoje, Db};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// O que o RT escreve no laudo.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct DadosLaudo {
    /// A situação do equipamento.
    pub conclusao: Conclusao,
    /// O parecer.
    pub parecer: String,
    /// As recomendações, na ordem.
    pub recomendacoes: Vec<String>,
}

/// Um laudo emitido.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct Laudo {
    /// Id.
    pub id: i64,
    /// O número (LAU-2026-0001).
    pub codigo: String,
    /// A inspeção de onde veio.
    pub inspecao_id: i64,
    /// O equipamento.
    pub equipamento_id: i64,
    /// A conclusão, o parecer e as recomendações.
    pub dados: DadosLaudo,
    /// O documento do cliente com o PDF.
    #[ts(optional = nullable)]
    pub documento_id: Option<i64>,
    /// A data da última emissão.
    pub emitido_em: NaiveDate,
    /// Quantas vezes foi emitido.
    pub emissoes: i32,
}

/// A tela do laudo de uma inspeção: a inspeção, o laudo emitido (se houver) e a sugestão (F12-R03).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct LaudoDaInspecao {
    /// A inspeção.
    pub inspecao: ResumoInspecao,
    /// O laudo já emitido.
    #[ts(optional = nullable)]
    pub laudo: Option<Laudo>,
    /// A conclusão sugerida pela inspeção.
    pub sugestao: DadosLaudo,
    /// O nome do modelo de checklist que a inspeção seguiu (o laudo sai pelos blocos dele).
    #[ts(optional = nullable)]
    pub modelo: Option<String>,
}

/// O laudo do banco para a tela. O banco só aceita as três conclusões (CHECK da migração 0017); a desconhecida
/// viraria "apto com restrição".
fn para_tela(l: &LinhaLaudo) -> Laudo {
    Laudo {
        id: l.id,
        codigo: l.codigo.clone(),
        inspecao_id: l.inspecao_id,
        equipamento_id: l.equipamento_id,
        dados: DadosLaudo {
            conclusao: Conclusao::de_texto(&l.conclusao).unwrap_or(Conclusao::AptoComRestricao),
            parecer: l.parecer.clone(),
            recomendacoes: l.recomendacoes.0.clone(),
        },
        documento_id: l.documento_id,
        emitido_em: l.emitido_em,
        emissoes: l.emissoes,
    }
}

/// Confere o que o RT escreveu: o parecer aparado, as recomendações vazias fora, os tamanhos.
pub fn conferir(mut d: DadosLaudo) -> Resultado<DadosLaudo> {
    d.parecer = d.parecer.trim().chars().take(4000).collect();
    d.recomendacoes = d
        .recomendacoes
        .iter()
        .map(|r| r.trim().chars().take(500).collect::<String>())
        .filter(|r| !r.is_empty())
        .collect();
    if d.recomendacoes.len() > 30 {
        return Err(Erro::validacao(
            "recomendacoes",
            "No máximo 30 recomendações",
        ));
    }
    if d.conclusao != Conclusao::Apto && d.parecer.is_empty() && d.recomendacoes.is_empty() {
        return Err(Erro::validacao(
            "parecer",
            "Explique a conclusão no parecer ou nas recomendações",
        ));
    }
    Ok(d)
}

/// As pendências abertas depois da inspeção (as novas e as que continuam), pelo texto.
fn abertas(i: &InspecaoCompleta) -> Vec<String> {
    i.pendencias_novas
        .iter()
        .chain(&i.pendencias_continuam)
        .map(|p| p.texto.clone())
        .collect()
}

/// A tela do laudo da inspeção.
pub async fn da_inspecao(db: &Db, inspecao_id: i64) -> Resultado<LaudoDaInspecao> {
    let i = inspecoes::ver(db, inspecao_id).await?;
    let (conclusao, parecer, recomendacoes) = sugerir(&abertas(&i));
    let modelo = match i.modelo_id {
        Some(m) => Some(Modelos::buscar(db, m).await?.dados.0.nome),
        None => None,
    };
    Ok(LaudoDaInspecao {
        laudo: Laudos::da_inspecao(db, inspecao_id)
            .await?
            .as_ref()
            .map(para_tela),
        sugestao: DadosLaudo {
            conclusao,
            parecer,
            recomendacoes,
        },
        modelo,
        inspecao: i.resumo,
    })
}

/// Os laudos do equipamento (a ficha mostra o laudo de cada inspeção, F12-R04).
pub async fn do_equipamento(db: &Db, equipamento_id: i64) -> Resultado<Vec<Laudo>> {
    Ok(Laudos::do_equipamento(db, equipamento_id)
        .await?
        .iter()
        .map(para_tela)
        .collect())
}

/// Uma pendência no laudo: a observação e as fotos que ela teve nesta inspeção.
pub(crate) async fn pendencia(p: &Pendencia, inspecao_id: i64) -> PendenciaDoRelatorio {
    let passo = p.historico.iter().find(|h| h.inspecao_id == inspecao_id);
    let mut fotos = Vec::new();
    for f in passo.map(|h| h.fotos.as_slice()).unwrap_or_default() {
        if let Ok(b) = inspecoes::ler_foto(f).await {
            fotos.push(b);
        }
    }
    PendenciaDoRelatorio {
        texto: p.texto.clone(),
        aberta_em: Some(p.aberta_em),
        observacao: passo.and_then(|h| h.observacao.clone()),
        fotos,
        responsavel: p.responsavel,
    }
}

/// As três listas de pendências da inspeção gravada (novas, corrigidas, continuam).
async fn pendencias(i: &InspecaoCompleta) -> [Vec<PendenciaDoRelatorio>; 3] {
    let mut listas = [Vec::new(), Vec::new(), Vec::new()];
    for (k, lista) in [
        &i.pendencias_novas,
        &i.pendencias_corrigidas,
        &i.pendencias_continuam,
    ]
    .into_iter()
    .enumerate()
    {
        for p in lista {
            listas[k].push(pendencia(p, i.resumo.id).await);
        }
    }
    listas
}

/// A inspeção gravada montada de novo para um PDF (o laudo; desde a fase 18, também o relatório da obra): os dados
/// do relatório, a locadora, a identificação e o modelo.
pub(crate) async fn montar_gravada(
    tx: &mut Tx<'_>,
    db: &Db,
    i: &InspecaoCompleta,
) -> Resultado<(Montado, Option<DadosModelo>)> {
    let empresa = eng_erp_cadastro::empresa::ver(db).await?;
    let ajustes = LinhaAjustes::ler(db).await?;
    let estadia_id = Inspecoes::buscar(db, i.resumo.id).await?.estadia_id;
    let modelo: Option<DadosModelo> = match i.modelo_id {
        Some(m) => Modelos::ler(tx, m).await?.map(|l| l.dados.0),
        None => None,
    };
    // a inspeção gravada no formato que a montagem do relatório usa (as pendências vêm prontas, abaixo)
    let n = NovaInspecao {
        uuid: String::new(),
        equipamento_id: i.resumo.equipamento_id,
        data: i.resumo.data,
        itens: i.itens.clone(),
        pendencias: vec![],
        observacoes: i.observacoes.clone(),
        assinaturas: i.assinaturas.clone(),
        modelo_id: i.modelo_id,
        fora_do_checklist: vec![],
    };
    let plano = PlanoPendencias::default();
    let f = Fontes {
        inspecao_id: i.resumo.id,
        codigo: &i.resumo.codigo,
        estadia_id,
        plano: &plano,
        abertas: &[],
        empresa: &empresa,
        ajustes: &ajustes,
        modelo: modelo.as_ref(),
    };
    let listas = pendencias(i).await;
    let montado = relatorio_inspecao::montar(tx, &n, &f, listas).await?;
    Ok((montado, modelo))
}

/// O PDF do laudo: os dados da inspeção montados de novo, a conclusão e as variáveis do laudo. Devolve o PDF, a
/// locadora e a identificação do equipamento.
async fn gerar(
    tx: &mut Tx<'_>,
    db: &Db,
    i: &InspecaoCompleta,
    codigo: &str,
    d: &DadosLaudo,
) -> Resultado<(Vec<u8>, i64, String)> {
    let (
        Montado {
            mut dados,
            locadora,
            identificacao,
        },
        modelo,
    ) = montar_gravada(tx, db, i).await?;
    // as variáveis do laudo: o número, a conclusão e a norma do modelo
    let norma = modelo
        .as_ref()
        .and_then(|m| m.norma.clone())
        .unwrap_or_default();
    for (chave, valor) in [
        ("laudo", codigo.to_string()),
        ("conclusao", d.conclusao.rotulo().to_string()),
        ("norma", norma),
    ] {
        let rotulo = CHAVES
            .iter()
            .find(|(k, _)| *k == chave)
            .map(|(_, r)| *r)
            .unwrap_or(chave);
        if !valor.is_empty() {
            dados.valores.push(Valor {
                chave: chave.into(),
                rotulo: rotulo.into(),
                valor,
            });
        }
    }
    dados.conclusao = Some(ConclusaoDoRelatorio {
        situacao: d.conclusao,
        parecer: d.parecer.clone(),
        recomendacoes: d.recomendacoes.clone(),
    });
    let layout = modelo.map(|m| m.laudo).unwrap_or_else(Layout::laudo_padrao);
    let pdf = tokio::task::spawn_blocking(move || relatorio::gerar_com(&dados, &layout))
        .await
        .map_err(|e| Erro::Regra(e.to_string()))??;
    Ok((pdf, locadora, identificacao))
}

/// A prévia do laudo como está na tela, como endereço `data:application/pdf;base64,…`. Não grava nada.
pub async fn previa(db: &Db, inspecao_id: i64, dados: DadosLaudo) -> Resultado<String> {
    let d = conferir(dados)?;
    let i = inspecoes::ver(db, inspecao_id).await?;
    let codigo = match Laudos::da_inspecao(db, inspecao_id).await? {
        Some(l) => l.codigo,
        None => "(prévia)".to_string(),
    };
    // a transação só lê; cai fora sem commit
    let mut tx = db.begin().await?;
    let (pdf, _, _) = gerar(&mut tx, db, &i, &codigo, &d).await?;
    Ok(format!(
        "data:application/pdf;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(pdf)
    ))
}

/// O documento do cliente com o PDF do laudo: o primeiro (ligado ao laudo), ou a revisão nova do mesmo.
async fn guardar_documento(
    tx: &mut Tx<'_>,
    i: &InspecaoCompleta,
    id: i64,
    codigo: &str,
    identificacao: &str,
    locadora: i64,
    g: &arquivos::Guardado,
) -> Resultado<()> {
    let nome = &format!("laudo-{codigo}.pdf");
    let laudo = Laudos::travar_da_inspecao(tx, i.resumo.id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Laudo".into()))?;
    match laudo.documento_id {
        Some(doc) => {
            let obs = Some(format!("Emissão {} do laudo", laudo.emissoes));
            eng_erp_documentos::servico::revisar_na_transacao(tx, doc, nome, g, obs).await?;
        }
        None => {
            let ficha = DadosDocumento {
                tipo: "laudo".into(),
                titulo: format!("Laudo {codigo} — {identificacao} — {}", i.resumo.obra_nome),
                numero: Some(codigo.to_string()),
                emitido_em: Some(laudo.emitido_em),
                validade: None,
                alvo: AlvoDocumento::Parceiro,
                alvo_id: Some(locadora),
                observacoes: Some(format!(
                    "Laudo técnico emitido pelo Eng ERP a partir da inspeção {}.",
                    i.resumo.codigo
                )),
            };
            let doc = eng_erp_documentos::servico::criar_na_transacao(tx, ficha, nome, g).await?;
            Laudos::ligar_documento(tx, id, doc).await?;
        }
    }
    Ok(())
}

/// Emite o laudo (a primeira vez cria, as seguintes emitem de novo), com o PDF nos documentos do cliente.
pub async fn emitir(db: &Db, inspecao_id: i64, dados: DadosLaudo) -> Resultado<Laudo> {
    let mut tx = db.begin().await?;
    let l = emitir_na_transacao(&mut tx, db, inspecao_id, dados).await?;
    tx.commit().await?;
    Ok(l)
}

/// O mesmo que [`emitir`], dentro da transação de quem chama (fase 16, F16-R02: o laudo que vem do celular). A
/// inspeção já tem de estar gravada (o `db` lê a ficha dela). Não faz o commit.
pub async fn emitir_na_transacao(
    tx: &mut Tx<'_>,
    db: &Db,
    inspecao_id: i64,
    dados: DadosLaudo,
) -> Resultado<Laudo> {
    let d = conferir(dados)?;
    let i = inspecoes::ver(db, inspecao_id).await?;
    if i.resumo.arquivada {
        return Err(Erro::Regra(
            "Inspeção arquivada: desarquive para fazer o laudo".into(),
        ));
    }
    let existente = Laudos::travar_da_inspecao(tx, inspecao_id).await?;
    let codigo = match &existente {
        Some(l) => l.codigo.clone(),
        None => proximo_codigo(tx, "LAU").await?,
    };
    let (pdf, locadora, identificacao) = gerar(tx, db, &i, &codigo, &d).await?;
    let nome = format!("laudo-{codigo}.pdf");
    let n2 = nome.clone();
    let g = tokio::task::spawn_blocking(move || arquivos::guardar_bytes(&n2, &pdf))
        .await
        .map_err(|e| Erro::Regra(e.to_string()))??;
    let e = Emissao {
        conclusao: d.conclusao.as_str(),
        parecer: &d.parecer,
        recomendacoes: &d.recomendacoes,
        emitido_em: hoje(),
    };
    let id = match existente {
        None => {
            let id = Laudos::inserir(tx, &codigo, inspecao_id, i.resumo.equipamento_id, &e).await?;
            auditar::<(), _>(tx, "laudo", id, "emitir", None, Some(&d)).await?;
            id
        }
        Some(l) => {
            Laudos::reemitir(tx, l.id, &e).await?;
            auditar(
                tx,
                "laudo",
                l.id,
                "emitir_de_novo",
                Some(&para_tela(&l).dados),
                Some(&d),
            )
            .await?;
            l.id
        }
    };
    guardar_documento(tx, &i, id, &codigo, &identificacao, locadora, &g).await?;
    let l = Laudos::travar_da_inspecao(tx, inspecao_id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Laudo".into()))?;
    Ok(para_tela(&l))
}
