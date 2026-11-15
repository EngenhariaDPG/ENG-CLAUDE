//! Carteira (ADR 0030, fase 1 do Eng como apoiador de vendas): o que cada cliente comprou, quando
//! foi entregue, quando vence e o pós-venda. A venda ganha entra sozinha (reação a
//! [`crate::crm::OportunidadeGanha`]); você marca a entrega, e o vencimento sai da validade do
//! catálogo. Daí saem a renovação (uma oportunidade no funil, com origem "renovação"), o pedido
//! de avaliação e de indicação e os serviços relacionados para oferecer.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | o item, a situação, o filtro, os números, a oferta |
//! | repositório | [`repositorio`] | todo o SQL ([`Carteira`]) |
//! | serviço | este arquivo | entrar da venda, entregar, renovar, não renovar, avaliar, indicação |

pub mod modelo;
pub mod repositorio;

pub use modelo::{
    vencimento, DadosItemCarteira, Depoimento, FiltroCarteira, ItemCarteira, OfertaRelacionada,
    ResumoCarteira, SituacaoItem,
};
pub use repositorio::{Carteira, VISOES};

use crate::crm::{self, DadosOportunidade, OportunidadeGanha, OrigemComercial};
use chrono::NaiveDate;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::evento::Reacao;
use eng_plataforma::tempo::data_br;
use eng_plataforma::{Estado, Repositorio};
use eng_sistema::db::{self, auditar, auditar_acao, Db, Tx};
use serde::Serialize;
use ts_rs::TS;

/// Reação a [`OportunidadeGanha`]: os itens da venda entram na carteira (a entregar) e os itens
/// que esperavam esta renovação ficam renovados.
pub fn ao_ganhar_oportunidade<'a>(tx: &'a mut Tx<'_>, e: &'a OportunidadeGanha) -> Reacao<'a> {
    Box::pin(entrar_na_carteira(tx, e.oportunidade_id, e.empresa_id))
}

/// Põe a venda na carteira (na transação de quem ganhou a oportunidade).
pub async fn entrar_na_carteira(
    tx: &mut Tx<'_>,
    oportunidade_id: i64,
    empresa_id: i64,
) -> Resultado<()> {
    for item in Carteira::itens_da_venda(tx, oportunidade_id).await? {
        if let Some(id) = Carteira::inserir(tx, empresa_id, oportunidade_id, &item).await? {
            auditar_acao(tx, "carteira_item", id, "criar").await?;
        }
    }
    for id in Carteira::renovados_por(tx, oportunidade_id).await? {
        mudar(tx, id, SituacaoItem::Renovado, None).await?;
    }
    Ok(())
}

/// Muda a situação do item validando o caminho, e audita.
async fn mudar(
    tx: &mut Tx<'_>,
    id: i64,
    para: SituacaoItem,
    motivo: Option<&str>,
) -> Resultado<ItemCarteira> {
    let item = Carteira::travar(tx, id).await?;
    let de = item.situacao()?;
    de.conferir(para)?;
    Carteira::gravar_situacao(tx, id, para, motivo).await?;
    auditar(tx, "carteira_item", id, "situacao", Some(&de), Some(&para)).await?;
    Ok(item)
}

/// O item `id`.
pub async fn buscar(db: &Db, id: i64) -> Resultado<ItemCarteira> {
    Carteira::buscar(db, id).await
}

/// Os itens da carteira com filtro.
pub async fn listar(db: &Db, f: &FiltroCarteira) -> Resultado<Vec<ItemCarteira>> {
    Carteira::listar(db, f).await
}

/// A carteira na tela: os números, quantos em cada aba e as ofertas para quem já é cliente.
#[derive(Debug, Clone, Serialize, TS)]
pub struct PainelCarteira {
    /// Os números.
    pub resumo: ResumoCarteira,
    /// Quantos itens em cada visão (`a_entregar`, `vencendo`…).
    pub visoes: Vec<(String, i64)>,
    /// Serviços relacionados para oferecer.
    pub ofertas: Vec<OfertaRelacionada>,
    /// Depoimentos autorizados (para propostas e para o site).
    pub depoimentos: Vec<Depoimento>,
}

/// Os números, as abas e as ofertas.
pub async fn painel(db: &Db, dias: i64) -> Resultado<PainelCarteira> {
    Ok(PainelCarteira {
        resumo: Carteira::resumo(db).await?,
        visoes: Carteira::contagem(db, dias).await?,
        ofertas: Carteira::ofertas(db, None).await?,
        depoimentos: Carteira::depoimentos(db).await?,
    })
}

/// Os serviços relacionados para oferecer a um cliente.
pub async fn ofertas(db: &Db, empresa_id: Option<i64>) -> Resultado<Vec<OfertaRelacionada>> {
    Carteira::ofertas(db, empresa_id).await
}

/// Edita o item: descrição, recorrência, valor mensal, validade, entrega e vencimento (sem
/// vencimento informado, ele sai da entrega mais a validade).
pub async fn editar(db: &Db, id: i64, d: DadosItemCarteira) -> Resultado<ItemCarteira> {
    d.conferir()?;
    let mut tx = db.begin().await?;
    let antes = Carteira::travar(&mut tx, id).await?;
    let descricao = db::opcional(&d.descricao).unwrap_or(antes.descricao.clone());
    let validade = d.validade_meses.or(antes.validade_meses);
    Carteira::gravar_dados(
        &mut tx,
        id,
        &descricao.chars().take(300).collect::<String>(),
        d.recorrente.unwrap_or(antes.recorrente),
        d.valor_mensal.or(antes.valor_mensal),
        validade,
    )
    .await?;
    let entregue = d.entregue_em.or(antes.entregue_em);
    if let Some(e) = entregue {
        let vence = d.vence_em.or_else(|| vencimento(e, validade));
        Carteira::gravar_entrega(&mut tx, id, Some(e), vence).await?;
        if antes.situacao()? == SituacaoItem::AEntregar {
            mudar(&mut tx, id, SituacaoItem::Entregue, None).await?;
        }
    }
    let depois = Carteira::travar(&mut tx, id).await?;
    auditar(
        &mut tx,
        "carteira_item",
        id,
        "editar",
        Some(&antes),
        Some(&depois),
    )
    .await?;
    tx.commit().await?;
    Ok(depois)
}

/// Quantos itens a ação em lote fez e os que ficaram de fora.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct ResultadoCarteira {
    /// Itens em que a ação foi feita.
    pub feitos: u32,
    /// Os que ficaram de fora, com o motivo.
    pub pulados: Vec<String>,
    /// Oportunidades criadas (renovações).
    pub oportunidades: Vec<i64>,
}

impl ResultadoCarteira {
    fn conta(&mut self, r: Resultado<()>, item: i64) {
        match r {
            Ok(()) => self.feitos += 1,
            Err(e) => self.pulados.push(format!("item {item}: {e}")),
        }
    }
}

/// Os itens da ação: os da seleção (`ids`) ou os do filtro, até 5.000.
pub async fn ids_do_lote(db: &Db, f: &FiltroCarteira) -> Resultado<Vec<i64>> {
    let ids = Carteira::ids(db, f).await?;
    if ids.len() > 5000 {
        return Err(Erro::Regra(
            "O grupo passa de 5.000 itens. Filtre mais e faça em partes.".into(),
        ));
    }
    Ok(ids)
}

/// Marca os itens como entregues na data; o vencimento sai da validade de cada um.
pub async fn entregar(db: &Db, ids: &[i64], em: NaiveDate) -> Resultado<ResultadoCarteira> {
    let mut r = ResultadoCarteira::default();
    for id in ids {
        let feito = async {
            let mut tx = db.begin().await?;
            let item = mudar(&mut tx, *id, SituacaoItem::Entregue, None).await?;
            Carteira::gravar_entrega(&mut tx, *id, Some(em), vencimento(em, item.validade_meses))
                .await?;
            tx.commit().await?;
            Ok(())
        }
        .await;
        r.conta(feito, *id);
    }
    Ok(r)
}

/// Abre a renovação de cada item: uma oportunidade no funil (origem "renovação", o mesmo serviço
/// e o valor da última venda), ligada ao item, que fica "em renovação".
pub async fn renovar(db: &Db, ids: &[i64]) -> Resultado<ResultadoCarteira> {
    let mut r = ResultadoCarteira::default();
    for id in ids {
        match renovar_um(db, *id).await {
            Ok(op) => {
                r.feitos += 1;
                r.oportunidades.push(op);
            }
            Err(e) => r.pulados.push(format!("item {id}: {e}")),
        }
    }
    Ok(r)
}

/// Abre a renovação de um item; devolve a oportunidade criada.
async fn renovar_um(db: &Db, id: i64) -> Resultado<i64> {
    // o serviço da renovação tem de estar no catálogo (como em toda oportunidade)
    let servico = crm::servico_do_catalogo(db, buscar(db, id).await?.servico_id).await?;
    let mut tx = db.begin().await?;
    let item = mudar(&mut tx, id, SituacaoItem::Renovacao, None).await?;
    let detalhe = match item.vence_em {
        Some(v) => format!(
            "Vence em {} (venda {})",
            data_br(v),
            item.oportunidade_codigo
        ),
        None => format!("Venda {}", item.oportunidade_codigo),
    };
    let d = DadosOportunidade {
        empresa_id: item.empresa_id,
        titulo: format!("Renovação: {}", item.descricao)
            .chars()
            .take(200)
            .collect(),
        servico_id: item.servico_id,
        valor_estimado: Some(item.valor),
        proxima_atividade_em: Some(db::hoje()),
        origem_comercial: Some(OrigemComercial::Renovacao),
        origem_detalhe: Some(detalhe.chars().take(200).collect()),
        ..Default::default()
    };
    let op = crm::op_criar_tx(&mut tx, &d, servico).await?;
    Carteira::ligar_renovacao(&mut tx, id, op.id).await?;
    tx.commit().await?;
    Ok(op.id)
}

/// O cliente não vai renovar (com o motivo). Desfazer: [`voltar_para_entregue`].
pub async fn nao_renova(
    db: &Db,
    ids: &[i64],
    motivo: Option<String>,
) -> Resultado<ResultadoCarteira> {
    let motivo = db::opcional(&motivo).map(|m| m.chars().take(200).collect::<String>());
    let mut r = ResultadoCarteira::default();
    for id in ids {
        let feito = async {
            let mut tx = db.begin().await?;
            mudar(&mut tx, *id, SituacaoItem::NaoRenova, motivo.as_deref()).await?;
            tx.commit().await?;
            Ok(())
        }
        .await;
        r.conta(feito, *id);
    }
    Ok(r)
}

/// Volta o item para "entregue" (renovação perdida ou "não renova" desfeito).
pub async fn voltar_para_entregue(db: &Db, id: i64) -> Resultado<ItemCarteira> {
    let mut tx = db.begin().await?;
    mudar(&mut tx, id, SituacaoItem::Entregue, None).await?;
    tx.commit().await?;
    buscar(db, id).await
}

/// A avaliação do cliente (0 a 10), que entra também na história da empresa.
pub async fn avaliar(
    db: &Db,
    id: i64,
    nota: i16,
    obs: Option<String>,
    autorizou: bool,
) -> Resultado<ItemCarteira> {
    if !(0..=10).contains(&nota) {
        return Err(Erro::validacao("avaliacao", "Nota de 0 a 10"));
    }
    let obs = db::opcional(&obs);
    let mut tx = db.begin().await?;
    let item = Carteira::travar(&mut tx, id).await?;
    if item.situacao()? == SituacaoItem::AEntregar {
        return Err(Erro::Regra(
            "Marque a entrega antes de registrar a avaliação".into(),
        ));
    }
    if autorizou && obs.is_none() {
        return Err(Erro::validacao(
            "obs",
            "Escreva o que o cliente disse para usar como depoimento",
        ));
    }
    Carteira::gravar_avaliacao(&mut tx, id, nota, obs.as_deref(), autorizou).await?;
    crm::Atividades::inserir(
        &mut tx,
        item.empresa_id,
        Some(item.oportunidade_id),
        None,
        crm::TipoAtividade::Nota,
        &format!(
            "Avaliação de {}: {nota}/10{}",
            item.descricao,
            obs.as_ref().map(|o| format!(" — {o}")).unwrap_or_default()
        ),
        db::agora(),
        true,
    )
    .await?;
    auditar_acao(&mut tx, "carteira_item", id, "avaliar").await?;
    tx.commit().await?;
    buscar(db, id).await
}

/// Anota que o pedido de indicação foi feito (depois de mandar a mensagem).
pub async fn indicacao_pedida(db: &Db, ids: &[i64]) -> Resultado<ResultadoCarteira> {
    let mut r = ResultadoCarteira::default();
    for id in ids {
        let feito = async {
            let mut tx = db.begin().await?;
            let item = Carteira::travar(&mut tx, *id).await?;
            if item.situacao()? == SituacaoItem::AEntregar {
                return Err(Erro::Regra("ainda não entregue".into()));
            }
            if !Carteira::anotar_indicacao(&mut tx, *id).await? {
                return Err(Erro::Regra("indicação já pedida".into()));
            }
            auditar_acao(&mut tx, "carteira_item", *id, "indicacao_pedida").await?;
            tx.commit().await?;
            Ok(())
        }
        .await;
        r.conta(feito, *id);
    }
    Ok(r)
}

/// Arquiva o item (continua guardado).
pub async fn arquivar(db: &Db, id: i64) -> Resultado<()> {
    Carteira::arquivar(db, id).await
}
