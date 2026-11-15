//! Propostas: itens do catálogo, revisões (Rev.0, Rev.1…), envio, aceite e impressão.
//!
//! Regras: proposta enviada nunca é editada (gera revisão); o aceite fecha a venda (proposta aceita,
//! oportunidade ganha), na mesma transação.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | documento, estados, itens, modelos de proposta e as regras sem banco |
//! | repositório | [`repositorio`] | todo o SQL ([`Propostas`], [`Itens`], [`ModelosDeProposta`]) |
//! | aceite | [`aceite`] | proposta aceita → oportunidade ganha |
//! | opções | [`opcoes`] | opções lado a lado (básica, completa…) e o total de cada uma |
//! | início | [`inicio`] | checklist de início depois do aceite |
//! | modelos | [`modelos`] | modelos de documento de proposta |
//! | impressão | [`impressao`] | o documento para imprimir |
//! | serviço | este arquivo | criar, editar, itens, enviar, revisar, recusar, expirar, ver, listar |

pub mod aceite;
pub mod impressao;
pub mod inicio;
pub mod modelo;
pub mod modelos;
pub mod opcoes;
pub mod repositorio;

pub use aceite::{aceitar, nome_canal_aceite, Aceite, CANAIS_ACEITE};
pub use impressao::{formatar_cnpj, html};
pub use inicio::PassoInicio;
pub use modelo::{
    parcelas_em_valores, validar_escolha, validar_parcelas, validar_secoes, DadosItem, DadosModelo,
    DadosProposta, Demanda, FiltroProposta, ItemProposta, ModeloProposta, ParcelaProposta,
    Proposta, PropostaCompleta, PropostaLista, RevisaoResumo, Secao, StatusProposta,
    CANAIS_DEMANDA, CONDICOES_PADRAO, MOTIVOS_REVISAO,
};
pub use modelos::{aplicar_modelo, modelo_arquivar, modelo_salvar, modelos, salvar_como_modelo};
pub use opcoes::{OpcaoProposta, TotalOpcao};
pub use repositorio::{Itens, ModelosDeProposta, Propostas};

use crate::crm::{op_transicao, op_tx, op_valor_estimado_tx, Estagio, MotivoPerda};
use crate::precificacao::{self, Composicao};
use chrono::Duration;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::{Estado, Repositorio};
use eng_sistema::db::{auditar, auditar_acao, hoje, opcional, proximo_codigo, Db, Tx};
use rust_decimal::Decimal;

/// A proposta travada até o fim da transação.
async fn proposta_tx(tx: &mut Tx<'_>, id: i64) -> Resultado<Proposta> {
    Propostas::travar(tx, id).await
}

/// A proposta `id`.
pub async fn buscar(db: &Db, id: i64) -> Resultado<Proposta> {
    Propostas::buscar(db, id).await
}

/// Única porta de mudança de status da proposta.
async fn transicao(tx: &mut Tx<'_>, p: &Proposta, para: StatusProposta) -> Resultado<()> {
    let de = p.status()?;
    de.conferir(para)?;
    Propostas::gravar_status(tx, p.id, para).await?;
    auditar(
        tx,
        "proposta",
        p.id,
        "status",
        Some(&serde_json::json!({ "status": de })),
        Some(&serde_json::json!({ "status": para })),
    )
    .await
}

/// Cria a Rev.0 de uma proposta a partir da oportunidade.
pub async fn criar(db: &Db, oportunidade_id: i64) -> Resultado<PropostaCompleta> {
    let mut tx = db.begin().await?;
    let op = op_tx(&mut tx, oportunidade_id).await?;
    if !Estagio::de_texto(&op.estagio)?.aberto() {
        return Err(Erro::Regra(
            "Só é possível criar proposta para oportunidade aberta".into(),
        ));
    }
    let codigo = proximo_codigo(&mut tx, "PR").await?;
    let id = Propostas::inserir(
        &mut tx,
        &codigo,
        oportunidade_id,
        hoje() + Duration::days(30),
    )
    .await?;
    // o documento nasce do modelo do serviço (ou do modelo padrão)
    if let Some(m) = ModelosDeProposta::para_servico(&mut tx, op.servico_id).await? {
        Propostas::aplicar_modelo(&mut tx, id, &m).await?;
    }
    // e o primeiro item é o serviço da oportunidade, pelo valor estimado (ou o preço do catálogo)
    if let Some(sid) = op.servico_id {
        if let Some(s) = Itens::servico(&mut tx, sid, true).await? {
            let valor = if op.valor_estimado > Decimal::ZERO {
                op.valor_estimado
            } else {
                s.preco_base
            };
            let item = DadosItem {
                servico_id: Some(sid),
                valor_unitario: Some(valor),
                ..Default::default()
            }
            .conferir(Some(&s))?;
            Itens::inserir(&mut tx, id, &item).await?;
            Propostas::recalcular(&mut tx, id).await?;
        }
    }
    let p = proposta_tx(&mut tx, id).await?;
    auditar(&mut tx, "proposta", id, "criar", None::<&()>, Some(&p)).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Edita o rascunho (validade, condições, documento, desconto).
pub async fn editar(db: &Db, id: i64, d: DadosProposta) -> Resultado<PropostaCompleta> {
    let mut tx = db.begin().await?;
    let p = proposta_tx(&mut tx, id).await?;
    p.exigir_rascunho()?;
    let grupos = Itens::por_opcao(&mut tx, id).await?;
    let soma = opcoes::menor_soma(&grupos, p.opcoes.0.len());
    let d = d.conferir(soma)?;
    let n_opcoes = d.opcoes.as_ref().map(Vec::len);
    Propostas::atualizar(&mut tx, id, d).await?;
    if let Some(n) = n_opcoes {
        Itens::soltar_opcoes_acima(&mut tx, id, n).await?;
    }
    Propostas::recalcular(&mut tx, id).await?;
    let nova = proposta_tx(&mut tx, id).await?;
    auditar(&mut tx, "proposta", id, "editar", Some(&p), Some(&nova)).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Cria ou altera um item do rascunho (o serviço do catálogo é obrigatório).
pub async fn item_salvar(
    db: &Db,
    proposta_id: i64,
    item_id: Option<i64>,
    d: DadosItem,
) -> Resultado<PropostaCompleta> {
    let mut tx = db.begin().await?;
    let p = proposta_tx(&mut tx, proposta_id).await?;
    p.exigir_rascunho()?;
    opcoes::conferir_opcao(d.opcao, p.opcoes.0.len())?;
    // editar um item sem mandar o serviço mantém o que já está nele
    let d = match (d.servico_id, item_id) {
        (None, Some(iid)) => DadosItem {
            servico_id: Itens::servico_do_item(&mut tx, proposta_id, iid).await?,
            ..d
        },
        _ => d,
    };
    let servico = match d.servico_id {
        Some(sid) => Some(
            Itens::servico(&mut tx, sid, false)
                .await?
                .ok_or_else(|| Erro::NaoEncontrado("Serviço".into()))?,
        ),
        None => None,
    };
    let item = d.conferir(servico.as_ref())?;
    match item_id {
        None => Itens::inserir(&mut tx, proposta_id, &item).await?,
        Some(iid) => {
            if !Itens::atualizar(&mut tx, proposta_id, iid, &item).await? {
                return Err(Erro::NaoEncontrado("Item".into()));
            }
        }
    }
    Propostas::recalcular(&mut tx, proposta_id).await?;
    auditar_acao(&mut tx, "proposta", proposta_id, "item_salvar").await?;
    tx.commit().await?;
    ver(db, proposta_id).await
}

/// Tira o item do rascunho (fica guardado, arquivado).
pub async fn item_remover(db: &Db, proposta_id: i64, item_id: i64) -> Resultado<PropostaCompleta> {
    let mut tx = db.begin().await?;
    proposta_tx(&mut tx, proposta_id).await?.exigir_rascunho()?;
    if !Itens::arquivar_da_proposta(&mut tx, proposta_id, item_id).await? {
        return Err(Erro::NaoEncontrado("Item".into()));
    }
    Propostas::recalcular(&mut tx, proposta_id).await?;
    auditar_acao(&mut tx, "proposta", proposta_id, "item_remover").await?;
    tx.commit().await?;
    ver(db, proposta_id).await
}

/// Envia ao cliente: a oportunidade avança para "proposta" e o valor estimado passa a ser o total.
pub async fn enviar(db: &Db, id: i64) -> Resultado<PropostaCompleta> {
    let mut tx = db.begin().await?;
    let p = proposta_tx(&mut tx, id).await?;
    let (itens, _) = Itens::contar_e_somar(&mut tx, id).await?;
    p.conferir_envio(itens, hoje())?;
    opcoes::conferir_envio(&p.opcoes.0, &Itens::por_opcao(&mut tx, id).await?)?;
    transicao(&mut tx, &p, StatusProposta::Enviada).await?;
    // a oportunidade avança para "proposta" se ainda estiver antes disso
    let op = op_tx(&mut tx, p.oportunidade_id).await?;
    let est = Estagio::de_texto(&op.estagio)?;
    if est.aberto() && est.ordem() < Estagio::Proposta.ordem() {
        op_transicao(&mut tx, op.id, Estagio::Proposta, None).await?;
    }
    op_valor_estimado_tx(&mut tx, p.oportunidade_id, p.total).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Gera nova revisão (rascunho) copiando dados e itens; a atual vira "substituída". `motivo`:
/// desconto, escopo, prazo, pagamento, correcao ou outro (vai para o histórico da negociação).
pub async fn revisar(
    db: &Db,
    id: i64,
    motivo: Option<String>,
    nota: Option<String>,
) -> Resultado<PropostaCompleta> {
    let motivo = validar_escolha("motivo", &motivo, MOTIVOS_REVISAO)?;
    let nota: Option<String> = opcional(&nota).map(|n| n.chars().take(300).collect());
    let mut tx = db.begin().await?;
    let p = proposta_tx(&mut tx, id).await?;
    if p.status == StatusProposta::Rascunho.as_str() {
        return Err(Erro::Regra(
            "Rascunho pode ser editado diretamente; não precisa de revisão".into(),
        ));
    }
    transicao(&mut tx, &p, StatusProposta::Substituida).await?;
    let validade = hoje() + Duration::days(30);
    let novo =
        Propostas::copiar_como_revisao(&mut tx, id, &p.codigo, validade, motivo, nota).await?;
    Itens::copiar(&mut tx, id, novo).await?;
    let np = proposta_tx(&mut tx, novo).await?;
    auditar(&mut tx, "proposta", novo, "revisar", Some(&p), Some(&np)).await?;
    // se a oportunidade estava fechada (recusa não fecha, mas por garantia), reabre
    let op = op_tx(&mut tx, p.oportunidade_id).await?;
    if op.estagio == Estagio::Perdida.as_str() {
        op_transicao(&mut tx, op.id, Estagio::Negociacao, None).await?;
    }
    tx.commit().await?;
    ver(db, novo).await
}

/// O cliente recusou; com motivo, a recusa é definitiva e a oportunidade é perdida.
pub async fn recusar(db: &Db, id: i64, motivo: Option<MotivoPerda>) -> Resultado<PropostaCompleta> {
    let mut tx = db.begin().await?;
    let p = proposta_tx(&mut tx, id).await?;
    transicao(&mut tx, &p, StatusProposta::Recusada).await?;
    if let Some(m) = motivo {
        op_transicao(&mut tx, p.oportunidade_id, Estagio::Perdida, Some(m)).await?;
    }
    tx.commit().await?;
    ver(db, id).await
}

/// Marca como expiradas as propostas enviadas com validade vencida.
pub async fn expirar_vencidas(db: &Db) -> Resultado<u64> {
    let mut n = 0;
    for id in Propostas::enviadas_vencidas(db).await? {
        let mut tx = db.begin().await?;
        let p = proposta_tx(&mut tx, id).await?;
        if p.status == StatusProposta::Enviada.as_str() {
            transicao(&mut tx, &p, StatusProposta::Expirada).await?;
            n += 1;
        }
        tx.commit().await?;
    }
    Ok(n)
}

/// A proposta completa: itens, revisões e o preço calculado.
pub async fn ver(db: &Db, id: i64) -> Resultado<PropostaCompleta> {
    let proposta = buscar(db, id).await?;
    let itens = Itens::da_proposta(db, id).await?;
    let revisoes = Propostas::revisoes(db, &proposta.codigo).await?;
    let soma_itens: Decimal = itens.iter().map(|i| i.subtotal).sum();
    let custo_hora = match &proposta.composicao {
        Some(_) => eng_base::escritorio::ver(db).await?.custo_hora,
        None => None,
    };
    let preco = proposta
        .composicao
        .as_ref()
        .map(|c| precificacao::calcular(&c.0, custo_hora, proposta.total));
    let opcoes = opcoes::totais(&proposta.opcoes.0, &itens, proposta.desconto);
    // com opções, a "soma dos itens" é a da recomendada (a que dá o total)
    let soma_itens = opcoes
        .iter()
        .find(|o| o.recomendada)
        .map(|o| o.soma)
        .unwrap_or(soma_itens);
    let inicio =
        (proposta.status == StatusProposta::Aceita.as_str()).then(|| match &proposta.inicio {
            Some(j) => j.0.clone(),
            None => {
                inicio::passos_padrao(&proposta, proposta.aceite_valor.unwrap_or(proposta.total))
            }
        });
    Ok(PropostaCompleta {
        editavel: proposta.status == StatusProposta::Rascunho.as_str(),
        proposta,
        itens,
        revisoes,
        soma_itens,
        preco,
        opcoes,
        inicio,
    })
}

/// A lista de propostas com filtro.
pub async fn listar(db: &Db, f: FiltroProposta) -> Resultado<Vec<Proposta>> {
    Propostas::listar(db, &f).await
}

/// De onde veio o pedido (vale em qualquer situação da proposta; não sai no documento).
pub async fn demanda(db: &Db, id: i64, d: Demanda) -> Resultado<PropostaCompleta> {
    let canal = validar_escolha("canal", &d.canal, CANAIS_DEMANDA)?;
    let mut tx = db.begin().await?;
    let p = proposta_tx(&mut tx, id).await?;
    // a demanda é do pedido, não da revisão: vale para todas as revisões
    Propostas::gravar_demanda(&mut tx, &p.codigo, canal, d.data, opcional(&d.resumo)).await?;
    auditar_acao(&mut tx, "proposta", id, "demanda").await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Composição interna do preço (horas, despesas, impostos, margem). Vale em qualquer situação.
pub async fn composicao(db: &Db, id: i64, c: Option<Composicao>) -> Resultado<PropostaCompleta> {
    let c = c.as_ref().map(precificacao::validar).transpose()?;
    let mut tx = db.begin().await?;
    proposta_tx(&mut tx, id).await?;
    Propostas::gravar_composicao(&mut tx, id, c).await?;
    auditar_acao(&mut tx, "proposta", id, "composicao").await?;
    tx.commit().await?;
    ver(db, id).await
}
