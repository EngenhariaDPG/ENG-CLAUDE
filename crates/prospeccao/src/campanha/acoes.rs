//! O que o engenheiro faz com o lead: descartar, reprocessar, pedir mensagens, escrever a
//! mensagem, pesquisar à mão, aprovar e registrar o contato. Toda mudança de etapa passa por
//! [`mover`].

use super::leads::{lead_buscar, mensagens, Lead, Mensagem};
use super::modelo::{Canal, EtapaLead};
use super::repositorio::{Leads, PesquisaManual};
use chrono::NaiveDate;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Estado;
use eng_sistema::db::{self, auditar, auditar_acao, obrigatorio, Db, Tx};
use serde::Deserialize;
use ts_rs::TS;

/// Muda a etapa (validando a transição) e registra na linha do tempo.
pub(super) async fn mover(
    tx: &mut Tx<'_>,
    lead: &Lead,
    para: EtapaLead,
    nota: &str,
) -> Resultado<()> {
    let de = lead.etapa();
    de.conferir(para)?;
    Leads::gravar_etapa(tx, lead.id, para).await?;
    Leads::registrar_evento(tx, lead.id, "etapa", None, nota).await?;
    auditar(
        tx,
        "campanha_lead",
        lead.id,
        "etapa",
        Some(&de),
        Some(&para),
    )
    .await?;
    Ok(())
}

/// Descarta o lead (e, se pedido, põe na lista de não contatar).
pub async fn lead_descartar(
    db: &Db,
    id: i64,
    motivo: Option<String>,
    nao_contatar: bool,
) -> Resultado<Lead> {
    let lead = lead_buscar(db, id).await?;
    let motivo = db::opcional(&motivo);
    let mut tx = db.begin().await?;
    mover(
        &mut tx,
        &lead,
        EtapaLead::Descartado,
        &format!(
            "Descartado{}",
            motivo
                .as_ref()
                .map(|m| format!(": {m}"))
                .unwrap_or_default()
        ),
    )
    .await?;
    Leads::anotar_descarte(&mut tx, id, motivo.as_deref()).await?;
    if nao_contatar {
        let porque = motivo
            .clone()
            .unwrap_or_else(|| "Pediu para não ser contatado".into());
        Leads::nao_contatar(&mut tx, &lead.cnpj, &porque).await?;
        Leads::registrar_evento(
            &mut tx,
            id,
            "nota",
            None,
            "Incluído na lista de não contatar",
        )
        .await?;
    }
    auditar_acao(&mut tx, "campanha_lead", id, "descartar").await?;
    tx.commit().await?;
    lead_buscar(db, id).await
}

/// Volta um lead descartado (ou com erro) para a fila.
pub async fn lead_reprocessar(db: &Db, id: i64) -> Resultado<Lead> {
    let lead = lead_buscar(db, id).await?;
    let mut tx = db.begin().await?;
    if lead.etapa() != EtapaLead::Novo {
        mover(
            &mut tx,
            &lead,
            EtapaLead::Novo,
            "Enviado de novo para pesquisa",
        )
        .await?;
    } else {
        Leads::registrar_evento(&mut tx, id, "etapa", None, "Enviado de novo para pesquisa")
            .await?;
    }
    Leads::reprocessar(&mut tx, id).await?;
    Leads::liberar_contato(&mut tx, &lead.cnpj).await?;
    auditar_acao(&mut tx, "campanha_lead", id, "reprocessar").await?;
    tx.commit().await?;
    lead_buscar(db, id).await
}

/// Pede mensagens para um lead já pesquisado (mesmo abaixo da nota mínima), ou refaz as existentes.
pub async fn lead_pedir_mensagens(db: &Db, id: i64) -> Resultado<Lead> {
    let lead = lead_buscar(db, id).await?;
    let mut tx = db.begin().await?;
    match lead.etapa() {
        EtapaLead::Pesquisado => {}
        EtapaLead::Mensagens | EtapaLead::Aprovado => {
            Leads::gravar_etapa(&mut tx, id, EtapaLead::Pesquisado).await?;
        }
        e => {
            return Err(Erro::Regra(format!(
                "Só dá para gerar mensagens de um lead já pesquisado (etapa atual: {e})"
            )))
        }
    }
    Leads::pedir_mensagens(&mut tx, id).await?;
    Leads::registrar_evento(&mut tx, id, "nota", None, "Mensagens pedidas manualmente").await?;
    tx.commit().await?;
    lead_buscar(db, id).await
}

/// O que a tela manda para escrever a mensagem de um canal.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosMensagem {
    /// Canal da mensagem.
    pub canal: Option<Canal>,
    /// Assunto (e-mail)
    pub assunto: Option<String>,
    /// Texto da mensagem.
    #[ts(optional = nullable, as = "Option<String>")]
    pub conteudo: String,
}

/// Grava a mensagem escrita pelo engenheiro (o lead novo ou pesquisado passa a "mensagens").
pub async fn mensagem_salvar(db: &Db, lead_id: i64, d: DadosMensagem) -> Resultado<Vec<Mensagem>> {
    let canal = d
        .canal
        .ok_or_else(|| Erro::validacao("canal", "Canal obrigatório"))?;
    let conteudo = obrigatorio("conteudo", "Mensagem", &d.conteudo)?;
    let lead = lead_buscar(db, lead_id).await?;
    let mut tx = db.begin().await?;
    if matches!(lead.etapa(), EtapaLead::Novo | EtapaLead::Pesquisado) {
        mover(
            &mut tx,
            &lead,
            EtapaLead::Mensagens,
            "Mensagem escrita pelo engenheiro",
        )
        .await?;
        Leads::marcar_mensagens_feitas(&mut tx, lead_id).await?;
    }
    let assunto = db::opcional(&d.assunto);
    // a mensagem era da IA: a correção ensina as próximas (ADR 0038)
    if let Some((assunto_ia, texto_ia, true, editada)) =
        Leads::mensagem_atual(&mut tx, lead_id, canal).await?
    {
        let m = crate::treino::MensagemCorrigida {
            canal: canal.as_str(),
            campanha_id: Some(lead.campanha_id),
            lead_id: Some(lead_id),
            assunto_antes: assunto_ia.as_deref(),
            antes: &texto_ia,
            assunto_depois: assunto.as_deref(),
            depois: &conteudo,
        };
        crate::treino::registrar(&mut tx, &m, !editada).await?;
    }
    Leads::gravar_mensagem_editada(&mut tx, lead_id, canal, assunto, &conteudo).await?;
    auditar_acao(&mut tx, "campanha_lead", lead_id, "mensagem_editar").await?;
    tx.commit().await?;
    mensagens(db, lead_id).await
}

/// O que o engenheiro preenche na pesquisa feita à mão.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosPesquisaLead {
    /// Site.
    pub site: Option<String>,
    /// O que a empresa faz, em poucas linhas.
    pub resumo: Option<String>,
    /// Anotações livres.
    pub notas: Option<String>,
    /// Nota 0–100 dada pelo engenheiro (substitui a da IA).
    pub nota: Option<i32>,
    /// Quem decide a compra (nome e cargo)
    pub decisor: Option<String>,
    /// Telefones achados.
    pub telefones: Option<Vec<String>>,
    /// E-mails achados.
    pub emails: Option<Vec<String>>,
    /// WhatsApp.
    pub whatsapp: Option<Vec<String>>,
}

/// Pesquisa feita à mão: o engenheiro preenche site, resumo, notas, nota e contatos.
/// Um lead novo passa a "pesquisado".
pub async fn lead_editar_pesquisa(db: &Db, id: i64, d: DadosPesquisaLead) -> Resultado<Lead> {
    let lead = lead_buscar(db, id).await?;
    if let Some(n) = d.nota {
        if !(0..=100).contains(&n) {
            return Err(Erro::validacao("nota", "Nota entre 0 e 100"));
        }
    }
    let limpar = |v: &Option<Vec<String>>| {
        v.as_ref().map(|l| {
            l.iter()
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
        })
    };
    let mut contatos = lead
        .contatos
        .as_ref()
        .map(|c| c.0.clone())
        .unwrap_or_default();
    if let Some(t) = limpar(&d.telefones) {
        contatos.telefones = t;
    }
    if let Some(e) = limpar(&d.emails) {
        contatos.emails = e;
    }
    if let Some(w) = limpar(&d.whatsapp) {
        contatos.whatsapp = w;
    }
    let mut tx = db.begin().await?;
    if matches!(lead.etapa(), EtapaLead::Novo | EtapaLead::Pesquisando) {
        if lead.etapa() == EtapaLead::Pesquisando {
            Leads::gravar_etapa(&mut tx, id, EtapaLead::Novo).await?;
        }
        let mut l2 = lead.clone();
        l2.etapa = "novo".into();
        mover(
            &mut tx,
            &l2,
            EtapaLead::Pesquisado,
            "Pesquisa feita pelo engenheiro",
        )
        .await?;
        Leads::marcar_pesquisado(&mut tx, id).await?;
    }
    let pesquisa = PesquisaManual {
        site: db::opcional(&d.site)
            .or(lead.site.clone())
            .filter(|_| d.site.as_deref() != Some("")),
        resumo: db::opcional(&d.resumo)
            .or(lead.resumo.clone())
            .filter(|_| d.resumo.as_deref() != Some("")),
        notas: db::opcional(&d.notas)
            .or(lead.notas.clone())
            .filter(|_| d.notas.as_deref() != Some("")),
        nota: d.nota,
        decisor: db::opcional(&d.decisor)
            .or(lead.decisor.clone())
            .filter(|_| d.decisor.as_deref() != Some("")),
        contatos,
    };
    Leads::gravar_pesquisa_manual(&mut tx, id, &pesquisa).await?;
    Leads::registrar_evento(
        &mut tx,
        id,
        "nota",
        None,
        "Pesquisa editada pelo engenheiro",
    )
    .await?;
    auditar_acao(&mut tx, "campanha_lead", id, "pesquisa_editar").await?;
    tx.commit().await?;
    lead_buscar(db, id).await
}

/// Aprova as mensagens do lead (fica pronto para o contato).
pub async fn lead_aprovar(db: &Db, id: i64) -> Resultado<Lead> {
    let lead = lead_buscar(db, id).await?;
    let mut tx = db.begin().await?;
    mover(&mut tx, &lead, EtapaLead::Aprovado, "Mensagens aprovadas").await?;
    Leads::aprovar_mensagens(&mut tx, id).await?;
    tx.commit().await?;
    lead_buscar(db, id).await
}

/// O contato feito com o lead.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosContatoLead {
    /// Canal do contato.
    pub canal: Option<Canal>,
    /// "enviado", "sem_resposta", "interessado", "sem_interesse", "retornar", "nao_contatar"
    pub resultado: Option<String>,
    /// O que aconteceu.
    pub descricao: Option<String>,
    /// Quando retornar (resultado "retornar"); vira tarefa na agenda.
    pub retornar_em: Option<NaiveDate>,
}

/// O rótulo do resultado do contato (para o histórico e o descarte).
fn rotulo_do_resultado(resultado: &str) -> Resultado<&'static str> {
    Ok(match resultado {
        "enviado" => "mensagem enviada",
        "sem_resposta" => "sem resposta",
        "interessado" => "demonstrou interesse",
        "sem_interesse" => "sem interesse",
        "retornar" => "pediu retorno depois",
        "nao_contatar" => "pediu para não ser contatado",
        _ => return Err(Erro::validacao("resultado", "Resultado inválido")),
    })
}

/// Retorno combinado e interesse viram tarefa com data na agenda.
async fn tarefa_do_resultado(
    tx: &mut Tx<'_>,
    lead: &Lead,
    resultado: &str,
    d: &DadosContatoLead,
) -> Resultado<()> {
    match resultado {
        "retornar" => {
            let quando = d
                .retornar_em
                .unwrap_or_else(|| eng_base::agenda::hoje() + chrono::Duration::days(7));
            eng_base::agenda::criar_tx(
                tx,
                eng_base::agenda::NovaTarefa {
                    tipo: "retorno_lead".into(),
                    titulo: format!("Retornar para {}", lead.nome()),
                    descricao: db::opcional(&d.descricao),
                    data: quando,
                    prioridade: 2,
                    origem_tipo: "lead".into(),
                    origem_id: Some(lead.id),
                    lead_id: Some(lead.id),
                    chave_unica: Some(format!("retorno_lead:{}:{quando}", lead.id)),
                    ..Default::default()
                },
            )
            .await?;
        }
        "interessado" => {
            eng_base::agenda::criar_tx(
                tx,
                eng_base::agenda::NovaTarefa {
                    tipo: "lead_interessado".into(),
                    titulo: format!(
                        "{} demonstrou interesse: converter em oportunidade",
                        lead.nome()
                    ),
                    descricao: db::opcional(&d.descricao),
                    data: eng_base::agenda::hoje(),
                    prioridade: 1,
                    origem_tipo: "lead".into(),
                    origem_id: Some(lead.id),
                    lead_id: Some(lead.id),
                    chave_unica: Some(format!("lead_interessado:{}", lead.id)),
                    ..Default::default()
                },
            )
            .await?;
        }
        _ => {}
    }
    Ok(())
}

/// Registra um contato feito (mensagem enviada, ligação, visita).
pub async fn lead_registrar_contato(db: &Db, id: i64, d: DadosContatoLead) -> Resultado<Lead> {
    let lead = lead_buscar(db, id).await?;
    let canal = d
        .canal
        .ok_or_else(|| Erro::validacao("canal", "Canal obrigatório"))?;
    let resultado = d.resultado.clone().unwrap_or_else(|| "enviado".into());
    let rotulo = rotulo_do_resultado(&resultado)?;
    let texto = format!(
        "{}: {rotulo}{}",
        canal.rotulo(),
        db::opcional(&d.descricao)
            .map(|t| format!(" — {t}"))
            .unwrap_or_default()
    );
    let mut tx = db.begin().await?;
    if lead.etapa() != EtapaLead::Contatado {
        mover(
            &mut tx,
            &lead,
            EtapaLead::Contatado,
            "Primeiro contato feito",
        )
        .await?;
    }
    Leads::registrar_evento(&mut tx, id, "contato", Some(canal.as_str()), &texto).await?;
    let respondeu = matches!(
        resultado.as_str(),
        "interessado" | "sem_interesse" | "retornar" | "nao_contatar"
    );
    Leads::anotar_contato(&mut tx, id, respondeu, &resultado).await?;
    // nada cai no chão: retorno e interesse viram tarefa com data
    tarefa_do_resultado(&mut tx, &lead, &resultado, &d).await?;
    Leads::marcar_mensagem_enviada(&mut tx, id, canal.as_str()).await?;
    auditar_acao(&mut tx, "campanha_lead", id, "contato").await?;
    tx.commit().await?;
    if resultado == "nao_contatar" || resultado == "sem_interesse" {
        return lead_descartar(
            db,
            id,
            Some(rotulo.to_string()),
            resultado == "nao_contatar",
        )
        .await;
    }
    lead_buscar(db, id).await
}
