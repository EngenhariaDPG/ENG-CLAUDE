//! CRM: atividades (a timeline da empresa) e oportunidades (o funil de vendas).
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | atividade, oportunidade, estágios, origens, motivos e o funil |
//! | repositório | [`repositorio`] | todo o SQL ([`Atividades`], [`Oportunidades`]) |
//! | serviço | este arquivo | registrar, mover no funil, perder, reabrir, listar; reação às tarefas |

pub mod modelo;
pub mod repositorio;

pub use modelo::{
    montar_funil, Atividade, ColunaFunil, DadosOportunidade, Estagio, FiltroAtividade,
    FiltroOportunidade, MotivoPerda, NovaAtividade, Oportunidade, OrigemComercial, TipoAtividade,
};
pub use repositorio::{Atividades, Oportunidades};

use eng_base::agenda::TarefaConcluida;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::evento::{self, Evento, Reacao};
use eng_plataforma::{Estado, Repositorio};
use eng_sistema::db::{agora, auditar, auditar_acao, obrigatorio, proximo_codigo, Db, Tx};
use rust_decimal::Decimal;

/// A oportunidade foi ganha (aceite da proposta ou "ganha" no funil): a carteira guarda o que foi
/// vendido.
#[derive(Debug, Clone)]
pub struct OportunidadeGanha {
    /// a oportunidade ganha
    pub oportunidade_id: i64,
    /// a empresa cliente
    pub empresa_id: i64,
}

impl Evento for OportunidadeGanha {
    const NOME: &'static str = "oportunidade ganha";
}

// ==================================================================== atividades

/// Reação a [`TarefaConcluida`]: tarefa ligada a uma empresa vira atividade concluída na história
/// dela (com a oportunidade, se houver).
pub fn ao_concluir_tarefa<'a>(tx: &'a mut Tx<'_>, e: &'a TarefaConcluida) -> Reacao<'a> {
    Box::pin(async move {
        let Some(empresa_id) = e.empresa_id else {
            return Ok(());
        };
        Atividades::inserir(
            tx,
            empresa_id,
            e.oportunidade_id,
            None,
            TipoAtividade::Tarefa,
            &e.descricao,
            agora(),
            true,
        )
        .await?;
        Ok(())
    })
}

/// Registra uma atividade (a oportunidade, se houver, tem de ser da empresa). Agendada ou com
/// próximo contato, marca o follow-up da oportunidade.
pub async fn atividade_registrar(db: &Db, n: NovaAtividade) -> Resultado<Atividade> {
    let descricao = obrigatorio("descricao", "Descrição", &n.descricao)?;
    let tipo = n.tipo.unwrap_or(TipoAtividade::Nota);
    let data = n.data.unwrap_or_else(agora);
    let concluida = n.concluida.unwrap_or(true);
    let mut tx = db.begin().await?;
    eng_base::empresa::empresa_tx(&mut tx, n.empresa_id).await?;
    if let Some(op) = n.oportunidade_id {
        if op_tx(&mut tx, op).await?.empresa_id != n.empresa_id {
            return Err(Erro::validacao(
                "oportunidade_id",
                "Oportunidade não pertence a esta empresa",
            ));
        }
    }
    let id = Atividades::inserir(
        &mut tx,
        n.empresa_id,
        n.oportunidade_id,
        n.projeto_id,
        tipo,
        &descricao,
        data,
        concluida,
    )
    .await?;
    if let (Some(op), Some(d)) = (
        n.oportunidade_id,
        n.proxima_da_oportunidade(data, concluida),
    ) {
        Oportunidades::marcar_proxima_atividade(&mut tx, op, d).await?;
    }
    let a = Atividades::travar(&mut tx, id).await?;
    auditar(&mut tx, "atividade", id, "criar", None::<&()>, Some(&a)).await?;
    tx.commit().await?;
    Ok(a)
}

/// Conclui a atividade agendada.
pub async fn atividade_concluir(db: &Db, id: i64) -> Resultado<Atividade> {
    let mut tx = db.begin().await?;
    if !Atividades::concluir(&mut tx, id).await? {
        return Err(Erro::Regra(
            "Atividade não encontrada ou já concluída".into(),
        ));
    }
    auditar_acao(&mut tx, "atividade", id, "concluir").await?;
    let a = Atividades::travar(&mut tx, id).await?;
    tx.commit().await?;
    Ok(a)
}

/// Arquiva a atividade (continua guardada).
pub async fn atividade_arquivar(db: &Db, id: i64) -> Resultado<()> {
    Atividades::arquivar(db, id).await
}

/// As atividades com filtro.
pub async fn atividade_listar(db: &Db, f: FiltroAtividade) -> Resultado<Vec<Atividade>> {
    Atividades::listar(db, &f).await
}

// ==================================================================== oportunidades

/// Cria a oportunidade: serviço do catálogo e origem obrigatórios, estágio aberto. Cliente que
/// procurou ganha a tarefa de responder em até 2 horas.
pub async fn op_criar(db: &Db, d: DadosOportunidade) -> Resultado<Oportunidade> {
    let servico_id = servico_do_catalogo(db, d.servico_id).await?;
    conferir_parceiro(db, d.parceiro_id).await?;
    let mut tx = db.begin().await?;
    let o = op_criar_tx(&mut tx, &d, servico_id).await?;
    tx.commit().await?;
    Ok(o)
}

/// O parceiro que indicou tem de existir.
async fn conferir_parceiro(db: &Db, parceiro_id: Option<i64>) -> Resultado<()> {
    if let Some(p) = parceiro_id {
        crate::parceiro::buscar(db, p)
            .await
            .map_err(|_| Erro::validacao("parceiro_id", "Parceiro não encontrado"))?;
    }
    Ok(())
}

/// Cria a oportunidade na transação de quem chama (o serviço já conferido por
/// [`servico_do_catalogo`]); cliente que procurou ganha a tarefa de responder em 2 horas.
pub async fn op_criar_tx(
    tx: &mut Tx<'_>,
    d: &DadosOportunidade,
    servico_id: i64,
) -> Resultado<Oportunidade> {
    let titulo = obrigatorio("titulo", "Título", &d.titulo)?;
    let estagio = d.estagio_inicial()?;
    let valor = d.valor()?;
    let origem = d.origem_obrigatoria()?;
    eng_base::empresa::empresa_tx(tx, d.empresa_id).await?;
    let codigo = proximo_codigo(tx, "OP").await?;
    let id =
        Oportunidades::inserir(tx, &codigo, &titulo, d, servico_id, origem, valor, estagio).await?;
    if origem == OrigemComercial::Procura {
        // cliente procurou: responder em até 2 horas
        eng_base::agenda::criar_tx(
            tx,
            eng_base::agenda::NovaTarefa {
                tipo: "responder_procura".into(),
                titulo: format!("Responder {codigo} em até 2 horas: {titulo}"),
                data: eng_base::agenda::hoje(),
                prioridade: 1,
                origem_tipo: "oportunidade".into(),
                origem_id: Some(id),
                empresa_id: Some(d.empresa_id),
                oportunidade_id: Some(id),
                chave_unica: Some(format!("responder_procura:{id}")),
                ..Default::default()
            },
        )
        .await?;
    }
    let o = op_tx(tx, id).await?;
    auditar(tx, "oportunidade", id, "criar", None::<&()>, Some(&o)).await?;
    Ok(o)
}

/// Edita a oportunidade (o estágio muda por [`op_mover`], [`op_perder`] e [`op_reabrir`]).
pub async fn op_editar(db: &Db, id: i64, d: DadosOportunidade) -> Resultado<Oportunidade> {
    let titulo = obrigatorio("titulo", "Título", &d.titulo)?;
    let valor = d.valor()?;
    let servico_id = servico_do_catalogo(db, d.servico_id).await?;
    conferir_parceiro(db, d.parceiro_id).await?;
    let mut tx = db.begin().await?;
    let antiga = op_tx(&mut tx, id).await?;
    Oportunidades::atualizar(&mut tx, id, &titulo, &d, servico_id, valor).await?;
    let nova = op_tx(&mut tx, id).await?;
    auditar(
        &mut tx,
        "oportunidade",
        id,
        "editar",
        Some(&antiga),
        Some(&nova),
    )
    .await?;
    tx.commit().await?;
    Ok(nova)
}

/// O valor estimado da oportunidade passa a ser `valor` (proposta enviada ou aceita). Audita.
pub async fn op_valor_estimado_tx(tx: &mut Tx<'_>, id: i64, valor: Decimal) -> Resultado<()> {
    let o = op_tx(tx, id).await?;
    if o.valor_estimado == valor {
        return Ok(());
    }
    Oportunidades::gravar_valor_estimado(tx, id, valor).await?;
    auditar(
        tx,
        "oportunidade",
        id,
        "valor_estimado",
        Some(&serde_json::json!({ "valor_estimado": o.valor_estimado })),
        Some(&serde_json::json!({ "valor_estimado": valor })),
    )
    .await
}

/// Única porta de mudança de estágio. Valida a regra e grava auditoria.
pub async fn op_transicao(
    tx: &mut Tx<'_>,
    id: i64,
    para: Estagio,
    motivo: Option<MotivoPerda>,
) -> Resultado<Oportunidade> {
    let o = op_tx(tx, id).await?;
    let de = Estagio::de_texto(&o.estagio)?;
    if de == para {
        return Ok(o);
    }
    if de.aberto() && para == Estagio::Perdida && motivo.is_none() {
        return Err(Erro::validacao("motivo_perda", "Informe o motivo da perda"));
    }
    de.conferir(para)?;
    Oportunidades::gravar_estagio(tx, id, para, motivo).await?;
    let nova = op_tx(tx, id).await?;
    if para == Estagio::Ganha {
        evento::avisar(
            tx,
            &OportunidadeGanha {
                oportunidade_id: id,
                empresa_id: nova.empresa_id,
            },
        )
        .await?;
    }
    auditar(
        tx,
        "oportunidade",
        id,
        "estagio",
        Some(&serde_json::json!({ "estagio": de })),
        Some(&serde_json::json!({ "estagio": para, "motivo_perda": motivo })),
    )
    .await?;
    Ok(nova)
}

/// Move a oportunidade aberta para outro estágio (perder tem comando próprio, com motivo).
pub async fn op_mover(db: &Db, id: i64, para: Estagio) -> Resultado<Oportunidade> {
    if para == Estagio::Perdida {
        return Err(Erro::Regra(
            "Para perder a oportunidade use \"Marcar como perdida\" e informe o motivo".into(),
        ));
    }
    let mut tx = db.begin().await?;
    let atual = op_tx(&mut tx, id).await?;
    if !Estagio::de_texto(&atual.estagio)?.aberto() {
        return Err(Erro::TransicaoInvalida {
            de: atual.estagio,
            para: para.as_str().into(),
        });
    }
    let o = op_transicao(&mut tx, id, para, None).await?;
    tx.commit().await?;
    Ok(o)
}

/// Marca a oportunidade como perdida, com o motivo.
pub async fn op_perder(db: &Db, id: i64, motivo: MotivoPerda) -> Resultado<Oportunidade> {
    let mut tx = db.begin().await?;
    let o = op_transicao(&mut tx, id, Estagio::Perdida, Some(motivo)).await?;
    tx.commit().await?;
    Ok(o)
}

/// Reabre a oportunidade fechada (volta para qualificação).
pub async fn op_reabrir(db: &Db, id: i64) -> Resultado<Oportunidade> {
    let mut tx = db.begin().await?;
    let atual = op_tx(&mut tx, id).await?;
    if Estagio::de_texto(&atual.estagio)?.aberto() {
        return Err(Erro::Regra("Oportunidade já está aberta".into()));
    }
    let o = op_transicao(&mut tx, id, Estagio::Qualificacao, None).await?;
    tx.commit().await?;
    Ok(o)
}

/// Arquiva a oportunidade (continua guardada).
pub async fn op_arquivar(db: &Db, id: i64) -> Resultado<()> {
    Oportunidades::arquivar(db, id).await
}

/// A oportunidade `id`.
pub async fn op_buscar(db: &Db, id: i64) -> Resultado<Oportunidade> {
    Oportunidades::buscar(db, id).await
}

/// A oportunidade travada para alteração até o fim da transação.
pub async fn op_tx(tx: &mut Tx<'_>, id: i64) -> Resultado<Oportunidade> {
    Oportunidades::travar(tx, id).await
}

/// As oportunidades com filtro.
pub async fn op_listar(db: &Db, f: FiltroOportunidade) -> Resultado<Vec<Oportunidade>> {
    Oportunidades::listar(db, &f).await
}

/// Funil: colunas abertas com todos os itens, e ganhas/perdidas dos últimos 90 dias.
pub async fn funil(db: &Db) -> Resultado<Vec<ColunaFunil>> {
    montar_funil(Oportunidades::do_funil(db).await?)
}

/// Serviço obrigatório e do catálogo (ativo). Devolve o id.
pub async fn servico_do_catalogo(db: &Db, servico_id: Option<i64>) -> Resultado<i64> {
    let sid = servico_id.ok_or_else(|| {
        Erro::validacao(
            "servico_id",
            "Escolha o serviço do catálogo (Configurações → Catálogo de serviços)",
        )
    })?;
    let nao_achou = || {
        Erro::validacao(
            "servico_id",
            "Serviço não encontrado no catálogo (ou arquivado)",
        )
    };
    match crate::catalogo::buscar(db, sid).await {
        Ok(s) if s.arquivado_em.is_none() => Ok(sid),
        Ok(_) | Err(Erro::NaoEncontrado(_)) => Err(nao_achou()),
        Err(e) => Err(e),
    }
}
