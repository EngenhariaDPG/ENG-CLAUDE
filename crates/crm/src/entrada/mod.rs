//! Entradas (ADR 0031, fase 2 do Eng como apoiador de vendas): o contato que chegou — formulário do
//! site (lido do e-mail), WhatsApp, telefone, Instagram, indicação. Cada um ganha a tarefa de
//! responder em até 2 horas (com a mensagem pronta), vira oportunidade com a origem certa e entra
//! nos números por canal: tempo de resposta, oportunidades, vendas e custo dos anúncios.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | o contato, canais, situação, a leitura do formulário, números e custos |
//! | repositório | [`repositorio`] | todo o SQL ([`Entradas`]) |
//! | serviço | este arquivo | registrar, responder, virar oportunidade, descartar, custos, painel |

pub mod modelo;
pub mod repositorio;

pub use modelo::{
    ler_formulario, CanalEntrada, CustoCanal, DadosConversaoEntrada, DadosEntrada, Entrada,
    FiltroEntrada, NumerosCanal, SituacaoEntrada,
};
pub use repositorio::Entradas;

use crate::crm::{self, DadosOportunidade, OrigemComercial, TipoAtividade};
use chrono::Datelike;
use eng_base::agenda::{self, NovaTarefa, TarefaConcluida};
use eng_base::empresa::{self as base_empresa, DadosContato, DadosEmpresa};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::evento::Reacao;
use eng_plataforma::{Estado, Repositorio};
use eng_sistema::db::{self, auditar, auditar_acao, Db, Tx};
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// O tipo da tarefa de responder o contato.
pub const TAREFA_RESPONDER: &str = "responder_entrada";

/// Registra o contato que chegou e cria a tarefa de responder em até 2 horas. `None` quando é o
/// mesmo e-mail de formulário já registrado.
pub async fn registrar(db: &Db, d: DadosEntrada) -> Resultado<Option<Entrada>> {
    let d = d.conferir()?;
    if let Some(s) = d.servico_id {
        crm::servico_do_catalogo(db, Some(s)).await?;
    }
    let mut tx = db.begin().await?;
    let Some(id) = Entradas::inserir(&mut tx, &d).await? else {
        return Ok(None);
    };
    let canal = d.canal.map(|c| c.rotulo()).unwrap_or("contato");
    let tarefa = agenda::criar_tx(
        &mut tx,
        NovaTarefa {
            tipo: TAREFA_RESPONDER.into(),
            titulo: format!("Responder {} ({canal}) em até 2 horas", d.quem()),
            descricao: d.mensagem.as_ref().map(|m| m.chars().take(300).collect()),
            data: agenda::hoje(),
            prioridade: 1,
            origem_tipo: "entrada".into(),
            origem_id: Some(id),
            chave_unica: Some(format!("{TAREFA_RESPONDER}:{id}")),
            ..Default::default()
        },
    )
    .await?;
    if let Some(t) = tarefa {
        Entradas::ligar_tarefa(&mut tx, id, t).await?;
    }
    let e = Entradas::travar(&mut tx, id).await?;
    auditar(&mut tx, "entrada", id, "criar", None::<&()>, Some(&e)).await?;
    tx.commit().await?;
    Ok(Some(e))
}

/// Muda a situação validando o caminho, e audita.
async fn mudar(
    tx: &mut Tx<'_>,
    id: i64,
    para: SituacaoEntrada,
    motivo: Option<&str>,
) -> Resultado<Entrada> {
    let e = Entradas::travar(tx, id).await?;
    let de = SituacaoEntrada::de_texto(&e.situacao)?;
    de.conferir(para)?;
    Entradas::gravar_situacao(tx, id, para, motivo).await?;
    auditar(tx, "entrada", id, "situacao", Some(&de), Some(&para)).await?;
    Ok(e)
}

/// Reação a [`TarefaConcluida`]: concluir a tarefa "responder" marca o contato como respondido.
pub fn ao_concluir_tarefa<'a>(tx: &'a mut Tx<'_>, e: &'a TarefaConcluida) -> Reacao<'a> {
    Box::pin(async move {
        let (TAREFA_RESPONDER, Some(id)) = (e.tipo.as_str(), e.origem_id) else {
            return Ok(());
        };
        let atual = Entradas::travar(tx, id).await?;
        if atual.situacao == SituacaoEntrada::Nova.as_str() {
            mudar(tx, id, SituacaoEntrada::Respondida, None).await?;
        }
        Ok(())
    })
}

/// O contato `id`.
pub async fn buscar(db: &Db, id: i64) -> Resultado<Entrada> {
    Entradas::buscar(db, id).await
}

/// Os contatos com filtro.
pub async fn listar(db: &Db, f: &FiltroEntrada) -> Resultado<Vec<Entrada>> {
    Entradas::listar(db, f).await
}

/// Os contatos do lote: a seleção (`ids`) ou os do filtro, até 5.000.
pub async fn ids_do_lote(db: &Db, f: &FiltroEntrada) -> Resultado<Vec<i64>> {
    let ids = Entradas::ids(db, f).await?;
    if ids.len() > 5000 {
        return Err(Erro::Regra(
            "O grupo passa de 5.000 contatos. Filtre mais.".into(),
        ));
    }
    Ok(ids)
}

/// Quantos o lote fez e os que ficaram de fora.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct ResultadoEntradas {
    /// Feitos.
    pub feitos: u32,
    /// De fora, com o motivo.
    pub pulados: Vec<String>,
}

/// Marca os contatos como respondidos (agora).
pub async fn responder(db: &Db, ids: &[i64]) -> Resultado<ResultadoEntradas> {
    lote(db, ids, SituacaoEntrada::Respondida, None).await
}

/// Descarta os contatos (spam, engano, fora da área), com o motivo.
pub async fn descartar(
    db: &Db,
    ids: &[i64],
    motivo: Option<String>,
) -> Resultado<ResultadoEntradas> {
    let motivo = db::opcional(&motivo).map(|m| m.chars().take(200).collect::<String>());
    lote(db, ids, SituacaoEntrada::Descartada, motivo.as_deref()).await
}

/// Volta um contato descartado para "nova".
pub async fn reabrir(db: &Db, id: i64) -> Resultado<Entrada> {
    let mut tx = db.begin().await?;
    mudar(&mut tx, id, SituacaoEntrada::Nova, None).await?;
    tx.commit().await?;
    buscar(db, id).await
}

/// A mesma mudança em vários contatos (cada um na sua transação).
async fn lote(
    db: &Db,
    ids: &[i64],
    para: SituacaoEntrada,
    motivo: Option<&str>,
) -> Resultado<ResultadoEntradas> {
    let mut r = ResultadoEntradas::default();
    for id in ids {
        let feito: Resultado<()> = async {
            let mut tx = db.begin().await?;
            mudar(&mut tx, *id, para, motivo).await?;
            tx.commit().await?;
            Ok(())
        }
        .await;
        match feito {
            Ok(()) => r.feitos += 1,
            Err(e) => r.pulados.push(format!("contato {id}: {e}")),
        }
    }
    Ok(r)
}

/// A empresa do contato: a escolhida, a do CNPJ, ou uma nova (sem cidade, se a cidade não for de
/// um município conhecido).
async fn empresa_do_contato(db: &Db, e: &Entrada, escolhida: Option<i64>) -> Resultado<i64> {
    if let Some(id) = escolhida {
        return Ok(base_empresa::empresa_buscar(db, id).await?.id);
    }
    if let Some(c) = &e.cnpj {
        if let Some(x) = base_empresa::empresa_por_cnpj(db, c).await? {
            return Ok(x.id);
        }
    }
    let nome =
        e.empresa_nome.clone().or(e.nome.clone()).ok_or_else(|| {
            Erro::validacao("empresa_id", "Escolha a empresa ou informe o nome dela")
        })?;
    let dados = DadosEmpresa {
        razao_social: nome,
        cnpj: e.cnpj.clone(),
        cidade: e.cidade.clone(),
        telefone: e.telefone.clone(),
        email: e.email.clone(),
        origem: Some(origem_da_empresa(e).into()),
        ..Default::default()
    };
    match base_empresa::empresa_criar(db, dados.clone()).await {
        Ok(x) => Ok(x.id),
        // cidade sem UF ou que não é município conhecido: cadastra sem a cidade
        Err(Erro::Validacao { campo, .. }) if campo == "cidade" || campo == "uf" => {
            Ok(base_empresa::empresa_criar(
                db,
                DadosEmpresa {
                    cidade: None,
                    ..dados
                },
            )
            .await?
            .id)
        }
        Err(err) => Err(err),
    }
}

/// A origem da empresa nova (a lista do cadastro de empresas), pelo canal e pelo anúncio.
fn origem_da_empresa(e: &Entrada) -> &'static str {
    let anuncio = e.anuncio.as_deref().unwrap_or("").to_lowercase();
    if anuncio.contains("ads") || anuncio.contains("google") {
        return "google_ads";
    }
    match e.canal.as_str() {
        "site" => "site",
        "whatsapp" => "whatsapp",
        "indicacao" => "indicacao",
        _ => "outro",
    }
}

/// O contato vira oportunidade no funil (origem "cliente procurou", com o canal e o anúncio no
/// detalhe): acha ou cadastra a empresa, guarda a pessoa como contato principal e liga tudo.
pub async fn converter(db: &Db, id: i64, d: DadosConversaoEntrada) -> Resultado<crm::Oportunidade> {
    let e = buscar(db, id).await?;
    SituacaoEntrada::de_texto(&e.situacao)?.conferir(SituacaoEntrada::Oportunidade)?;
    let servico = crm::servico_do_catalogo(db, d.servico_id.or(e.servico_id)).await?;
    let empresa_id = empresa_do_contato(db, &e, d.empresa_id).await?;
    if let Some(nome) = &e.nome {
        // a pessoa vira contato da empresa (se já existir com o mesmo nome, o cadastro recusa e segue)
        let _ = base_empresa::contato_salvar(
            db,
            None,
            DadosContato {
                empresa_id,
                nome: nome.clone(),
                telefone: e.telefone.clone(),
                whatsapp: e.telefone.clone().filter(|t| t.len() == 11),
                email: e.email.clone(),
                principal: true,
                ..Default::default()
            },
        )
        .await;
    }
    let canal = CanalEntrada::de_texto(&e.canal)?;
    let detalhe = match &e.anuncio {
        Some(a) => format!("{} · {a}", canal.rotulo()),
        None => canal.rotulo().to_string(),
    };
    let mut tx = db.begin().await?;
    mudar(&mut tx, id, SituacaoEntrada::Oportunidade, None).await?;
    let dados = DadosOportunidade {
        empresa_id,
        titulo: db::opcional(&d.titulo).unwrap_or_else(|| {
            format!(
                "{} — {}",
                e.servico_nome.clone().unwrap_or_else(|| "Pedido".into()),
                e.empresa_nome
                    .clone()
                    .or(e.nome.clone())
                    .unwrap_or_default()
            )
        }),
        servico_id: Some(servico),
        valor_estimado: d.valor_estimado,
        origem_comercial: Some(OrigemComercial::Procura),
        origem_detalhe: Some(detalhe.chars().take(200).collect()),
        proxima_atividade_em: Some(db::hoje()),
        ..Default::default()
    };
    let op = crm::op_criar_tx(&mut tx, &dados, servico).await?;
    Entradas::ligar_oportunidade(&mut tx, id, empresa_id, op.id).await?;
    if e.respondida_em.is_some() {
        // já respondido: a tarefa de responder em 2 horas da oportunidade se resolve sozinha
        crm::Atividades::inserir(
            &mut tx,
            empresa_id,
            Some(op.id),
            None,
            tipo_da_resposta(canal),
            &format!("Respondeu o contato ({})", canal.rotulo()),
            db::agora(),
            true,
        )
        .await?;
    }
    auditar_acao(&mut tx, "entrada", id, "converter").await?;
    tx.commit().await?;
    Ok(op)
}

/// Como a resposta foi dada, pelo canal do contato.
fn tipo_da_resposta(c: CanalEntrada) -> TipoAtividade {
    match c {
        CanalEntrada::Whatsapp | CanalEntrada::Instagram | CanalEntrada::Site => {
            TipoAtividade::Whatsapp
        }
        CanalEntrada::Email => TipoAtividade::Email,
        _ => TipoAtividade::Ligacao,
    }
}

/// O painel das entradas: sem resposta, os números por canal e os custos.
#[derive(Debug, Clone, Serialize, TS)]
pub struct PainelEntradas {
    /// Contatos novos sem resposta.
    pub sem_resposta: i64,
    /// Destes, os que esperam há mais de 2 horas.
    pub atrasados: i64,
    /// Os números de cada canal no período.
    pub canais: Vec<NumerosCanal>,
    /// Os custos de anúncio dos últimos 12 meses.
    pub custos: Vec<CustoCanal>,
}

/// O painel dos últimos `dias` dias.
pub async fn painel(db: &Db, dias: i64) -> Resultado<PainelEntradas> {
    let (sem_resposta, atrasados) = Entradas::sem_resposta(db).await?;
    Ok(PainelEntradas {
        sem_resposta,
        atrasados,
        canais: Entradas::por_canal(db, dias.clamp(1, 3650)).await?,
        custos: Entradas::custos(db).await?,
    })
}

/// Grava o custo de anúncio do canal no mês (o dia é ignorado; valor zero apaga o efeito).
pub async fn salvar_custo(db: &Db, c: CustoCanal) -> Resultado<Vec<CustoCanal>> {
    CanalEntrada::de_texto(&c.canal)
        .map_err(|_| Erro::validacao("canal", "Escolha o canal da lista"))?;
    if c.valor < Decimal::ZERO {
        return Err(Erro::validacao("valor", "O custo não pode ser negativo"));
    }
    let c = CustoCanal {
        mes: c.mes.with_day(1).unwrap_or(c.mes),
        anuncio: c.anuncio.trim().chars().take(120).collect(),
        ..c
    };
    let mut tx = db.begin().await?;
    Entradas::gravar_custo(&mut tx, &c).await?;
    auditar(&mut tx, "custo_canal", 0, "gravar", None::<&()>, Some(&c)).await?;
    tx.commit().await?;
    Entradas::custos(db).await
}

/// Arquiva o contato (continua guardado).
pub async fn arquivar(db: &Db, id: i64) -> Resultado<()> {
    Entradas::arquivar(db, id).await
}
