//! O serviço do orçamento: abre a transação, confere as regras, grava, audita.

use crate::aceite::{self, Acao, Aceite, Recusa};
use crate::calculo::{self, TotaisOpcao};
use crate::documento::{self, Documento};
use crate::modelo::{self, DadosOrcamento, ItemOrcamento, OpcaoOrcamento, StatusOrcamento};
use crate::repositorio::{Linha, Orcamentos};
use chrono::{NaiveDate, NaiveDateTime};
use eng_erp_cadastro::parceiro::Contato;
use eng_erp_catalogo::servico::UnidadeServico;
use eng_plataforma::banco::{auditar, auditar_acao, proximo_codigo};
use eng_plataforma::dinheiro::reais;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tempo::data_br;
use eng_sistema::db::{hoje, Db};
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Uma revisão do mesmo orçamento.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Revisao {
    /// Id.
    pub id: i64,
    /// Número da revisão.
    pub revisao: i16,
    /// Status.
    pub status: String,
}

/// O orçamento como a tela o vê: dados, conta, situação e revisões.
#[derive(Debug, Clone, Serialize, TS)]
pub struct OrcamentoCompleto {
    /// Id.
    pub id: i64,
    /// Código (ORC-2026-0001).
    pub codigo: String,
    /// Revisão.
    pub revisao: i16,
    /// Status.
    pub status: StatusOrcamento,
    /// Enviado e passou da validade sem resposta.
    pub vencido: bool,
    /// Válido até.
    pub valido_ate: NaiveDate,
    /// Os dados editáveis.
    pub dados: DadosOrcamento,
    /// A conta de cada opção.
    pub totais: Vec<TotaisOpcao>,
    /// Nome do cliente.
    pub parceiro_nome: String,
    /// Quando foi enviado.
    pub enviado_em: Option<NaiveDateTime>,
    /// O aceite.
    pub aceite: Option<Aceite>,
    /// A recusa.
    pub recusa: Option<Recusa>,
    /// Todas as revisões deste código (a mais nova primeiro).
    pub revisoes: Vec<Revisao>,
    /// A revisão que substituiu esta.
    pub substituido_por: Option<i64>,
}

/// Uma linha da lista de orçamentos.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ResumoOrcamento {
    /// Id.
    pub id: i64,
    /// Código.
    pub codigo: String,
    /// Revisão.
    pub revisao: i16,
    /// Título.
    pub titulo: String,
    /// Status.
    pub status: StatusOrcamento,
    /// Enviado e vencido.
    pub vencido: bool,
    /// Cliente.
    pub parceiro_nome: String,
    /// Id do cliente (a ficha do cliente filtra por ele, F3-R04).
    pub parceiro_id: i64,
    /// Data.
    pub data: NaiveDate,
    /// Válido até.
    pub valido_ate: NaiveDate,
    /// O valor: o aceito; senão o da opção recomendada (ou da primeira).
    #[ts(type = "string")]
    pub valor: Decimal,
    /// Quantas opções.
    pub opcoes: usize,
}

/// O orçamento marcado como enviado e o texto pronto para mandar ao cliente.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Envio {
    /// O orçamento atualizado.
    pub orcamento: OrcamentoCompleto,
    /// A mensagem para o WhatsApp ou o e-mail.
    pub mensagem: String,
    /// Telefone do contato (ou do cliente) para o link do WhatsApp.
    pub telefone: Option<String>,
    /// E-mail do contato (ou do cliente).
    pub email: Option<String>,
}

fn valido_ate(l: &Linha) -> NaiveDate {
    l.data() + chrono::Duration::days(i64::from(l.dados().validade_dias))
}

/// O valor que representa o orçamento: o aceito; senão o da opção recomendada (ou da primeira).
fn valor(d: &DadosOrcamento, totais: &[TotaisOpcao], aceite: Option<&Aceite>) -> Decimal {
    if let Some(v) = aceite.and_then(|a| a.valor) {
        return v;
    }
    let i = d.opcoes.iter().position(|o| o.recomendada).unwrap_or(0);
    totais.get(i).map(|t| t.preco).unwrap_or_default()
}

/// A lista de orçamentos.
pub async fn listar(
    db: &Db,
    busca: Option<&str>,
    status: Option<&str>,
) -> Resultado<Vec<ResumoOrcamento>> {
    let hoje = hoje();
    let mut l = Vec::new();
    for o in Orcamentos::listar(db, busca, status).await? {
        let d = o.dados();
        let totais = calculo::totais(&d);
        let status = o.status()?;
        let ate = valido_ate(&o);
        l.push(ResumoOrcamento {
            id: o.id,
            codigo: o.codigo.clone(),
            revisao: o.revisao,
            titulo: d.titulo.clone(),
            status,
            vencido: status == StatusOrcamento::Enviado && ate < hoje,
            parceiro_nome: o.parceiro_nome.clone(),
            parceiro_id: d.parceiro_id,
            data: o.data(),
            valido_ate: ate,
            valor: valor(&d, &totais, o.aceite().as_ref()),
            opcoes: d.opcoes.len(),
        });
    }
    Ok(l)
}

/// Monta o orçamento completo a partir da linha.
async fn completo(db: &Db, l: Linha) -> Resultado<OrcamentoCompleto> {
    let dados = l.dados();
    let status = l.status()?;
    let ate = valido_ate(&l);
    let revisoes = Orcamentos::revisoes(db, &l.codigo)
        .await?
        .into_iter()
        .map(|(id, revisao, status)| Revisao {
            id,
            revisao,
            status,
        })
        .collect();
    Ok(OrcamentoCompleto {
        id: l.id,
        totais: calculo::totais(&dados),
        vencido: status == StatusOrcamento::Enviado && ate < hoje(),
        valido_ate: ate,
        aceite: l.aceite(),
        recusa: l.recusa(),
        codigo: l.codigo,
        revisao: l.revisao,
        status,
        parceiro_nome: l.parceiro_nome,
        enviado_em: l.enviado_em,
        substituido_por: l.substituido_por,
        revisoes,
        dados,
    })
}

/// Lê um orçamento (fora de transação).
async fn ler(db: &Db, id: i64) -> Resultado<Linha> {
    let mut tx = db.begin().await?;
    let l = Orcamentos::travar(&mut tx, id).await?;
    tx.rollback().await?;
    Ok(l)
}

/// O orçamento completo.
pub async fn ver(db: &Db, id: i64) -> Resultado<OrcamentoCompleto> {
    completo(db, ler(db, id).await?).await
}

/// Um orçamento novo em branco: impostos da empresa, margem de 30 %, validade de 15 dias e uma opção.
pub async fn novo(db: &Db) -> Resultado<DadosOrcamento> {
    let empresa = eng_erp_cadastro::empresa::ver(db).await?;
    Ok(DadosOrcamento {
        validade_dias: 15,
        impostos_percentual: empresa.impostos_percentual.unwrap_or_default(),
        margem_percentual: Decimal::from(30),
        opcoes: vec![OpcaoOrcamento::default()],
        ..Default::default()
    })
}

/// Congela o valor da hora nas linhas de horas que ainda não têm custo (o valor de hoje do custo
/// da hora escolhido): mudar o custo da hora depois não mexe neste orçamento.
async fn congelar_horas(db: &Db, d: &mut DadosOrcamento) -> Resultado<()> {
    let falta = d
        .opcoes
        .iter()
        .flat_map(|o| &o.itens)
        .flat_map(|i| &i.composicao)
        .any(|l| l.custo_unitario.is_none() && l.custo_hora_id.is_some());
    if !falta {
        return Ok(());
    }
    let horas = eng_erp_cadastro::custo_hora::valores(db).await?;
    for l in d
        .opcoes
        .iter_mut()
        .flat_map(|o| &mut o.itens)
        .flat_map(|i| &mut i.composicao)
    {
        if let (None, Some(h)) = (l.custo_unitario, l.custo_hora_id) {
            let (_, v, _) = horas.get(&h).ok_or_else(|| {
                Erro::validacao(
                    "opcoes",
                    format!("{}: custo da hora não encontrado", l.descricao),
                )
            })?;
            l.custo_unitario = Some(*v);
        }
    }
    Ok(())
}

/// O cliente existe, está ativo, e o contato (se houver) é dele.
async fn conferir_cliente(db: &Db, d: &DadosOrcamento) -> Resultado<()> {
    let p = eng_erp_cadastro::parceiro::ver(db, d.parceiro_id).await?;
    if p.arquivado_em.is_some() {
        return Err(Erro::validacao(
            "parceiro_id",
            "Esse cliente está arquivado",
        ));
    }
    if let Some(c) = d.contato_id {
        if !p.dados.contatos.iter().any(|x| x.id == Some(c)) {
            return Err(Erro::validacao(
                "contato_id",
                "Esse contato não é deste cliente",
            ));
        }
    }
    Ok(())
}

/// Confere e grava. Sem `id`, cria o rascunho com o próximo código (ORC-ano-nº); com `id`, só o
/// rascunho se edita (enviado pede nova revisão). Auditado com o antes e o depois.
pub async fn salvar(
    db: &Db,
    id: Option<i64>,
    mut dados: DadosOrcamento,
) -> Resultado<OrcamentoCompleto> {
    congelar_horas(db, &mut dados).await?;
    let d = modelo::conferir(dados)?;
    conferir_cliente(db, &d).await?;
    let mut tx = db.begin().await?;
    let id = match id {
        Some(id) => {
            let antes = Orcamentos::travar(&mut tx, id).await?;
            aceite::permite(antes.status()?, Acao::Editar)?;
            Orcamentos::atualizar(&mut tx, id, &d).await?;
            auditar(
                &mut tx,
                "orcamento",
                id,
                "editar",
                Some(&antes.dados()),
                Some(&d),
            )
            .await?;
            id
        }
        None => {
            let codigo = proximo_codigo(&mut tx, "ORC").await?;
            let id = Orcamentos::criar(&mut tx, &codigo, 1, &d).await?;
            auditar::<(), _>(&mut tx, "orcamento", id, "criar", None, Some(&d)).await?;
            id
        }
    };
    tx.commit().await?;
    ver(db, id).await
}

/// A conta das opções enquanto você edita (não grava nada).
pub async fn calcular(db: &Db, mut dados: DadosOrcamento) -> Resultado<Vec<TotaisOpcao>> {
    congelar_horas(db, &mut dados).await?;
    Ok(calculo::totais(&dados))
}

/// Como a unidade do catálogo aparece na proposta.
fn unidade(u: UnidadeServico) -> &'static str {
    match u {
        UnidadeServico::Servico => "serviço",
        UnidadeServico::Mes => "mês",
        UnidadeServico::Visita => "visita",
        UnidadeServico::Hora => "h",
        UnidadeServico::Metro => "m",
        UnidadeServico::MetroQuadrado => "m²",
        UnidadeServico::Ponto => "ponto",
        UnidadeServico::Unidade => "un",
    }
}

/// Um item novo a partir do serviço do catálogo: nome, escopo, documentos, ART, recorrência e a
/// composição com o valor da hora de hoje congelado. O preço começa no preço base do catálogo (ou
/// vazio = o sugerido pela margem).
pub async fn item_do_catalogo(db: &Db, servico_id: i64) -> Resultado<ItemOrcamento> {
    let s = eng_erp_catalogo::servico::ver(db, servico_id).await?;
    if s.arquivado_em.is_some() {
        return Err(Erro::Regra(
            "Esse serviço está arquivado no catálogo".into(),
        ));
    }
    let d = s.dados;
    let mut item = ItemOrcamento {
        servico_id: Some(servico_id),
        descricao: d.nome,
        detalhe: d.descricao,
        quantidade: Decimal::ONE,
        unidade: Some(unidade(d.unidade).into()),
        composicao: d.composicao,
        preco_unitario: d.preco_base,
        exige_art: d.exige_art,
        documentos: d.documentos,
        recorrente: d.recorrente,
        periodicidade_meses: d.periodicidade_meses,
    };
    let mut so_o_item = DadosOrcamento {
        opcoes: vec![OpcaoOrcamento {
            itens: vec![item.clone()],
            ..Default::default()
        }],
        ..Default::default()
    };
    congelar_horas(db, &mut so_o_item).await?;
    item.composicao = std::mem::take(&mut so_o_item.opcoes[0].itens[0].composicao);
    Ok(item)
}

/// A mensagem para mandar a proposta (WhatsApp ou e-mail).
fn mensagem(
    o: &OrcamentoCompleto,
    contato: Option<&Contato>,
    cliente: &str,
    assinatura: &str,
) -> String {
    let nome = contato.map(|c| c.nome.as_str()).unwrap_or(cliente);
    let v = valor(&o.dados, &o.totais, None);
    let opcoes = if o.dados.opcoes.len() > 1 {
        format!(" (há {} opções na proposta)", o.dados.opcoes.len())
    } else {
        String::new()
    };
    format!(
        "Olá, {nome}! Segue a proposta {} (rev. {}) — {}.\nValor: {}{opcoes}.\nVálida até {}.\nQualquer dúvida, estou à disposição.\n{assinatura}",
        o.codigo,
        o.revisao,
        o.dados.titulo,
        reais(v),
        data_br(o.valido_ate)
    )
}

/// Marca como enviado (o rascunho precisa estar completo) e devolve a mensagem pronta e o telefone
/// e o e-mail de quem recebe. O PDF você anexa (o Eng não manda nada sozinho).
pub async fn enviar(db: &Db, id: i64) -> Resultado<Envio> {
    let mut tx = db.begin().await?;
    let l = Orcamentos::travar(&mut tx, id).await?;
    aceite::permite(l.status()?, Acao::Enviar)?;
    let d = l.dados();
    let precos: Vec<Decimal> = calculo::totais(&d).iter().map(|t| t.preco).collect();
    aceite::pronto_para_enviar(&d, &precos)?;
    Orcamentos::enviar(&mut tx, id).await?;
    auditar_acao(&mut tx, "orcamento", id, "enviar").await?;
    tx.commit().await?;
    let o = ver(db, id).await?;
    let p = eng_erp_cadastro::parceiro::ver(db, o.dados.parceiro_id).await?;
    let contato = p.dados.contatos.iter().find(|c| c.id == o.dados.contato_id);
    let empresa = eng_erp_cadastro::empresa::ver(db).await?;
    let assinatura = empresa
        .responsavel_tecnico
        .clone()
        .or(empresa.nome_fantasia.clone())
        .unwrap_or(empresa.razao_social.clone());
    let nome_cliente = p
        .dados
        .nome_fantasia
        .clone()
        .unwrap_or(p.dados.nome.clone());
    Ok(Envio {
        mensagem: mensagem(&o, contato, &nome_cliente, &assinatura),
        telefone: contato
            .and_then(|c| c.telefone.clone())
            .or(p.dados.telefone.clone()),
        email: contato
            .and_then(|c| c.email.clone())
            .or(p.dados.email.clone()),
        orcamento: o,
    })
}

/// Registra o aceite: a opção, quem, quando e por onde; o valor é o preço da opção aceita.
pub async fn aceitar(db: &Db, id: i64, a: Aceite) -> Resultado<OrcamentoCompleto> {
    let mut tx = db.begin().await?;
    let l = Orcamentos::travar(&mut tx, id).await?;
    aceite::permite(l.status()?, Acao::Responder)?;
    let d = l.dados();
    let precos: Vec<Decimal> = calculo::totais(&d).iter().map(|t| t.preco).collect();
    aceite::pronto_para_enviar(&d, &precos)?;
    let a = aceite::conferir_aceite(a, &precos, l.data(), hoje())?;
    Orcamentos::aceitar(&mut tx, id, &a).await?;
    auditar::<(), _>(&mut tx, "orcamento", id, "aceitar", None, Some(&a)).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Registra a recusa com o motivo.
pub async fn recusar(db: &Db, id: i64, r: Recusa) -> Resultado<OrcamentoCompleto> {
    let mut tx = db.begin().await?;
    let l = Orcamentos::travar(&mut tx, id).await?;
    aceite::permite(l.status()?, Acao::Responder)?;
    let r = aceite::conferir_recusa(r, hoje())?;
    Orcamentos::recusar(&mut tx, id, &r).await?;
    auditar::<(), _>(&mut tx, "orcamento", id, "recusar", None, Some(&r)).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Abre a revisão seguinte (rascunho com os mesmos dados e a data de hoje); a atual fica como
/// substituída. Devolve a revisão nova.
pub async fn revisar(db: &Db, id: i64) -> Resultado<OrcamentoCompleto> {
    let mut tx = db.begin().await?;
    let l = Orcamentos::travar(&mut tx, id).await?;
    aceite::permite(l.status()?, Acao::Revisar)?;
    let mut d = l.dados();
    d.data = None;
    let nova = Orcamentos::criar(&mut tx, &l.codigo, l.revisao + 1, &d).await?;
    Orcamentos::substituir(&mut tx, id, nova).await?;
    auditar::<(), _>(
        &mut tx,
        "orcamento",
        id,
        "revisar",
        None,
        Some(&serde_json::json!({ "nova": nova })),
    )
    .await?;
    auditar::<(), _>(&mut tx, "orcamento", nova, "criar", None, Some(&d)).await?;
    tx.commit().await?;
    ver(db, nova).await
}

/// Descarta o rascunho (arquivado: nada é apagado).
pub async fn arquivar(db: &Db, id: i64) -> Resultado<()> {
    let mut tx = db.begin().await?;
    let l = Orcamentos::travar(&mut tx, id).await?;
    aceite::permite(l.status()?, Acao::Arquivar)?;
    Orcamentos::arquivar(&mut tx, id).await?;
    auditar_acao(&mut tx, "orcamento", id, "arquivar").await?;
    tx.commit().await?;
    Ok(())
}

/// A proposta em HTML para imprimir ou salvar em PDF.
pub async fn documento(db: &Db, id: i64) -> Resultado<String> {
    let l = ler(db, id).await?;
    let o = completo(db, l.clone()).await?;
    let empresa = eng_erp_cadastro::empresa::ver(db).await?;
    let p = eng_erp_cadastro::parceiro::ver(db, o.dados.parceiro_id).await?;
    let contato = p.dados.contatos.iter().find(|c| c.id == o.dados.contato_id);
    Ok(documento::html(&Documento {
        empresa: &empresa,
        cliente: &p.dados,
        contato,
        codigo: &o.codigo,
        revisao: o.revisao,
        status: o.status,
        data: l.data(),
        valido_ate: o.valido_ate,
        dados: &o.dados,
        totais: &o.totais,
        aceite: o.aceite.as_ref(),
    }))
}
