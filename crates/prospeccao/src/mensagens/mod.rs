//! Mensagens prontas nas tarefas: cada tarefa de contato (follow-up, cobrança,
//! renovação, indicação…) abre com o texto já escrito a partir de um modelo
//! (editável) e dos dados do cliente. A IA, se ligada, só reescreve o rascunho.

#![allow(clippy::type_complexity)]

pub mod repositorio;

use chrono::NaiveDate;
use eng_base::agenda::{self, Tarefa};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tempo::data_br;
use eng_sistema::config::ConfigIa;
use eng_sistema::db::{self, Db};
use repositorio::ApoioMensagens;
use rust_decimal::Decimal;
use serde::Serialize;
use std::collections::BTreeMap;
use ts_rs::TS;

/// Modelos padrão: (tipo, assunto, texto). Tipos fora desta lista não têm mensagem.
pub const PADRAO: &[(&str, &str, &str)] = &[
    (
        "followup_proposta",
        "Proposta {proposta} — {empresa}",
        "Olá {primeiro_nome}, tudo bem?\n\nPassando para saber se recebeu a proposta {proposta}, enviada em {data_envio}, e se ficou alguma dúvida. Se precisar, ajusto o escopo ou o prazo.\n\nQual a previsão de decisão de vocês?\n\n{assinatura}",
    ),
    (
        "proposta_vencida",
        "Proposta {proposta} — renovar a validade?",
        "Olá {primeiro_nome}, tudo bem?\n\nA proposta {proposta} venceu em {validade}. Ainda faz sentido para vocês? Posso renovar a validade mantendo as condições, ou ajustar o que for preciso.\n\n{assinatura}",
    ),
    (
        "inicio_venda",
        "Para começarmos — {empresa}",
        "Olá {primeiro_nome}, tudo bem?\n\nObrigado pela confiança em fechar a proposta {proposta}! Para começarmos, preciso de:\n{pendencias}\n\nPode me mandar por aqui mesmo.\n\n{assinatura}",
    ),
    (
        "followup_lead",
        "Re: {assunto_original}",
        "Olá {primeiro_nome}, tudo bem?\n\nConseguiu ver minha mensagem sobre {servico}? Se fizer sentido, te ligo por 10 minutos esta semana. Se não for o momento, é só me avisar.\n\n{assinatura}",
    ),
    (
        "retorno_lead",
        "{servico} para a {empresa}",
        "Olá {primeiro_nome}, tudo bem?\n\nCombinamos de retomar a conversa agora. Ainda faz sentido falarmos sobre {servico}? Tenho horário esta semana.\n\n{assinatura}",
    ),
    (
        "lead_interessado",
        "{servico} para a {empresa}",
        "Olá {primeiro_nome}, obrigado pelo retorno!\n\nPara preparar a proposta, preciso de alguns dados rápidos. Podemos falar 10 minutos por telefone ou agendo uma visita técnica?\n\n{assinatura}",
    ),
    (
        "responder_procura",
        "Seu pedido — {empresa}",
        "Olá {primeiro_nome}, tudo bem?\n\nObrigado pelo contato. Para te atender rápido, me passe o endereço do serviço e o melhor horário para uma visita técnica (ou uma ligação de 10 minutos).\n\n{assinatura}",
    ),
    (
        "responder_entrada",
        "Seu contato — {servico}",
        "Olá {primeiro_nome}, tudo bem? Aqui é da {escritorio}.\n\nRecebi seu contato sobre {servico}. Para te atender rápido: qual o endereço do serviço e o melhor horário para uma visita técnica (ou uma ligação de 10 minutos)?\n\n{assinatura}",
    ),
    (
        "agradecer_parceiro",
        "Obrigado pela indicação!",
        "Olá {primeiro_nome}, tudo bem?\n\nFechamos o serviço da {empresa} que você indicou. Muito obrigado pela confiança! Pode contar comigo para o que precisar — e se lembrar de mais alguém, é só me chamar.\n\n{assinatura}",
    ),
    (
        "responder_email",
        "Re: {assunto_original}",
        "Olá {primeiro_nome}, obrigado pelo retorno!\n\n\n\n{assinatura}",
    ),
    (
        "renovacao",
        "Vencimento: {servico} ({empresa})",
        "Olá {primeiro_nome}, tudo bem?\n\nPassando para lembrar de um vencimento: {servico}, em {vencimento}. Para não ficar descoberto (fiscalização, auditoria, seguro), já posso deixar a renovação agendada. Mantemos as mesmas condições?\n\n{assinatura}",
    ),
    (
        "pedir_indicacao",
        "Como foi o serviço? — {empresa}",
        "Olá {primeiro_nome}, tudo bem?\n\nJá faz alguns dias que concluímos o serviço ({servico}). De 0 a 10, quanto você recomendaria o nosso trabalho? Se tiver algo a melhorar, quero saber. E se gostou, posso usar o seu comentário como depoimento?\n\nE se conhecer outra empresa que precise de algo parecido, eu agradeço muito a indicação.\n\n{assinatura}",
    ),
    (
        "proximo_servico",
        "{servicos} — {empresa}",
        "Olá {primeiro_nome}, tudo bem?\n\nQuem faz o que fizemos com vocês normalmente também precisa de {servicos}. Se fizer sentido, preparo uma proposta rápida.\n\n{assinatura}",
    ),
    (
        "proxima_atividade",
        "{titulo_oportunidade}",
        "Olá {primeiro_nome}, tudo bem?\n\n\n\n{assinatura}",
    ),
];

/// Campos que os modelos de mensagem aceitam (marcador, descrição)
pub const CAMPOS: &[(&str, &str)] = &[
    ("{primeiro_nome}", "primeiro nome do contato"),
    ("{empresa}", "nome da empresa"),
    ("{proposta}", "código da proposta"),
    ("{data_envio}", "quando a proposta foi enviada"),
    ("{validade}", "validade da proposta"),
    ("{valor}", "valor da proposta"),
    ("{servico}", "serviço"),
    ("{servicos}", "serviços relacionados"),
    ("{vencimento}", "quando vence o serviço vendido (renovação)"),
    (
        "{pendencias}",
        "o que falta o cliente mandar para começar (início da venda)",
    ),
    ("{assunto_original}", "assunto do e-mail anterior"),
    ("{assinatura}", "seu nome, escritório e telefone"),
    ("{escritorio}", "o nome do escritório"),
];

/// Modelo de mensagem de um tipo de tarefa (follow-up, cobrança…)
#[derive(Debug, Clone, Serialize, TS)]
#[ts(rename = "ModeloTarefa")]
pub struct Modelo {
    /// Tipo da tarefa.
    pub tipo: String,
    /// Nome do tipo para a tela.
    pub rotulo: &'static str,
    /// Assunto.
    pub assunto: String,
    /// Texto, com campos como `{primeiro_nome}`
    pub texto: String,
    /// O engenheiro mudou o modelo padrão.
    pub personalizado: bool,
}

/// Os modelos de mensagem das tarefas.
pub async fn modelos(db: &Db) -> Resultado<Vec<Modelo>> {
    let meus = agenda::modelos_de_tarefa(db).await?;
    Ok(PADRAO
        .iter()
        .map(|(t, a, x)| {
            let m = meus.iter().find(|m| m.0 == *t);
            Modelo {
                tipo: t.to_string(),
                rotulo: agenda::rotulo_tipo(t),
                assunto: m.and_then(|m| m.1.clone()).unwrap_or_else(|| a.to_string()),
                texto: m.map(|m| m.2.clone()).unwrap_or_else(|| x.to_string()),
                personalizado: m.is_some(),
            }
        })
        .collect())
}

/// Grava o modelo de mensagem de um tipo de tarefa.
pub async fn modelo_salvar(
    db: &Db,
    tipo: &str,
    assunto: Option<String>,
    texto: String,
) -> Resultado<()> {
    if !PADRAO.iter().any(|(t, _, _)| *t == tipo) {
        return Err(Erro::validacao("tipo", "Tipo de tarefa sem mensagem"));
    }
    let texto = db::obrigatorio("texto", "Texto", &texto)?;
    agenda::modelo_de_tarefa_gravar(db, tipo, db::opcional(&assunto), &texto).await
}

/// Volta o modelo de um tipo ao padrão.
pub async fn modelo_restaurar(db: &Db, tipo: &str) -> Resultado<()> {
    agenda::modelo_de_tarefa_restaurar(db, tipo).await
}

/// Mensagem pronta da tarefa, com destino resolvido.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct Rascunho {
    /// Tarefa da agenda (id).
    pub tarefa_id: i64,
    /// O tipo da tarefa tem mensagem.
    pub tem_mensagem: bool,
    /// "email" ou "whatsapp" (o que existe para este contato).
    pub canal_sugerido: Option<String>,
    /// Nome de quem recebe.
    pub para_nome: Option<String>,
    /// E-mail de quem recebe.
    pub para_email: Option<String>,
    /// WhatsApp.
    pub whatsapp: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// Assunto.
    pub assunto: String,
    /// Texto.
    pub texto: String,
    /// Message-ID do e-mail anterior (para responder na mesma conversa)
    pub em_resposta_a: Option<String>,
    /// Lead (id).
    pub lead_id: Option<i64>,
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Tipo do e-mail ao enviar: followup (lead), resposta ou tarefa.
    #[ts(as = "crate::email::TipoEnvio")]
    pub tipo_envio: String,
    /// "modelo" ou "ia".
    pub origem: String,
}

fn primeiro_nome(nome: Option<&str>) -> String {
    nome.and_then(|n| n.split_whitespace().next())
        .map(eng_base::cnpj::capitalizar)
        .unwrap_or_default()
}

fn aplicar(texto: &str, campos: &BTreeMap<&str, String>) -> String {
    let mut out = texto.to_string();
    for (k, v) in campos {
        out = out.replace(k, v);
    }
    // "Olá , tudo bem?" quando não há nome
    out.replace("Olá ,", "Olá,")
        .replace("Olá  ", "Olá ")
        .replace(" ,", ",")
}

/// Monta o rascunho a partir do modelo e dos dados da origem da tarefa.
pub async fn rascunho(db: &Db, t: &Tarefa) -> Resultado<Rascunho> {
    let mut r = Rascunho {
        tarefa_id: t.id,
        lead_id: t.lead_id,
        empresa_id: t.empresa_id,
        tipo_envio: "tarefa".into(),
        origem: "modelo".into(),
        ..Default::default()
    };
    let Some(modelo) = modelos(db).await?.into_iter().find(|m| m.tipo == t.tipo) else {
        return Ok(r);
    };
    r.tem_mensagem = true;
    let esc = eng_base::escritorio::ver(db).await?;
    let assinatura = assinatura(&esc);
    let mut c: Campos = BTreeMap::new();
    c.insert("{assinatura}", assinatura);

    c.insert("{empresa}", t.empresa_nome.clone().unwrap_or_default());
    c.insert("{titulo_oportunidade}", t.titulo.clone());
    c.insert("{servicos}", t.descricao.clone().unwrap_or_default());
    campos_da_tarefa(t, &esc, &mut c);

    // destino: lead, ou contato principal da empresa, ou a própria empresa
    if let Some(l) = t.lead_id {
        destino_lead(db, t, l, &mut r, &mut c).await?;
    } else if let Some(e) = t.empresa_id {
        destino_empresa(db, e, &mut r, &mut c).await?;
    }
    c.entry("{primeiro_nome}").or_default();

    // dados da origem
    match t.origem_tipo.as_str() {
        "proposta" => {
            if let Some(id) = t.origem_id {
                campos_da_proposta(db, id, &mut c).await?;
            }
        }
        "email" => {
            if let Some(id) = t.origem_id {
                campos_do_email(db, id, &mut r, &mut c).await?;
            }
        }
        "entrada" => {
            if let Some(id) = t.origem_id {
                campos_da_entrada(db, id, &mut r, &mut c).await?;
            }
        }
        "parceiro" => {
            if let Some(id) = t.origem_id {
                para_o_parceiro(db, id, &mut r, &mut c).await?;
            }
        }
        _ => {}
    }
    if let Some(oid) = t.oportunidade_id {
        let s: Option<(Option<String>, String)> = ApoioMensagens::oportunidade(db, oid).await?;
        if let Some((serv, tit)) = s {
            c.entry("{servico}")
                .or_insert(serv.unwrap_or_else(|| tit.clone()));
            c.insert("{titulo_oportunidade}", tit);
        }
    }
    completar(&mut c, t);
    r.assunto = aplicar(&modelo.assunto, &c).trim().to_string();
    r.texto = aplicar(&modelo.texto, &c);
    r.canal_sugerido = canal_do_toque(t, &r).or_else(|| canal_sugerido(&r));
    Ok(r)
}

/// O nome do escritório e os dados que a tarefa trouxe no `contexto` (vencimento da carteira,
/// serviço a oferecer).
fn campos_da_tarefa(t: &Tarefa, esc: &eng_base::escritorio::Escritorio, c: &mut Campos) {
    c.insert(
        "{escritorio}",
        esc.nome_fantasia
            .clone()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or(esc.razao_social.clone()),
    );
    if let Some(ctx) = t.contexto.as_ref().and_then(|j| j.0.as_object()) {
        for (k, campo) in [
            ("vencimento", "{vencimento}"),
            ("servicos", "{servicos}"),
            ("servico", "{servico}"),
            ("pendencias", "{pendencias}"),
        ] {
            if let Some(v) = ctx.get(k).and_then(|v| v.as_str()) {
                c.insert(campo, v.to_string());
            }
        }
    }
}

/// A mensagem vai para o parceiro (não para a empresa da venda, que continua em {empresa}).
async fn para_o_parceiro(db: &Db, id: i64, r: &mut Rascunho, c: &mut Campos) -> Resultado<()> {
    let p = eng_crm::parceiro::buscar(db, id).await?;
    let nome = p.contato.clone().unwrap_or(p.nome.clone());
    r.para_nome = Some(nome.clone());
    c.insert("{primeiro_nome}", primeiro_nome(Some(&nome)));
    r.para_email = p.email.clone();
    r.whatsapp = p
        .telefone
        .clone()
        .filter(|t| t.len() == 11 && t.as_bytes()[2] == b'9');
    r.telefone = p.telefone.clone();
    Ok(())
}

/// O contato que chegou: quem, o telefone (WhatsApp, se for celular), o e-mail e o serviço pedido.
async fn campos_da_entrada(db: &Db, id: i64, r: &mut Rascunho, c: &mut Campos) -> Resultado<()> {
    let e = eng_crm::entrada::buscar(db, id).await?;
    r.para_nome = e.nome.clone();
    c.insert("{primeiro_nome}", primeiro_nome(e.nome.as_deref()));
    c.insert(
        "{empresa}",
        e.empresa_nome
            .clone()
            .or(e.nome.clone())
            .unwrap_or_default(),
    );
    r.para_email = e.email.clone();
    r.whatsapp = e
        .telefone
        .clone()
        .filter(|t| t.len() == 11 && t.as_bytes()[2] == b'9');
    r.telefone = e.telefone.clone();
    if let Some(s) = e.servico_nome {
        c.insert("{servico}", s);
    }
    Ok(())
}

/// Os campos do modelo ({empresa}, {valor}…) e o que entra no lugar.
type Campos = BTreeMap<&'static str, String>;

/// A assinatura: responsável, escritório e telefone.
fn assinatura(esc: &eng_base::escritorio::Escritorio) -> String {
    let escritorio = esc
        .nome_fantasia
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or(esc.razao_social.clone());
    [
        esc.responsavel.clone(),
        Some(escritorio.clone()).filter(|e| !e.is_empty()),
        esc.telefone.clone(),
    ]
    .into_iter()
    .flatten()
    .filter(|x| !x.trim().is_empty())
    .collect::<Vec<_>>()
    .join("\n")
}

/// Destino do lead: o decisor e os contatos dele; o follow-up vai na conversa do último e-mail.
async fn destino_lead(
    db: &Db,
    t: &Tarefa,
    l: i64,
    r: &mut Rascunho,
    c: &mut Campos,
) -> Resultado<()> {
    let lead = crate::campanha::lead_buscar(db, l).await?;
    let decisor = lead
        .decisor
        .clone()
        .or_else(|| lead.decisor_receita().map(|(n, _)| n));
    r.para_nome = decisor.clone();
    c.insert("{primeiro_nome}", primeiro_nome(decisor.as_deref()));
    c.insert("{empresa}", lead.nome());
    r.para_email = crate::campanha::email_do_lead(&lead);
    r.whatsapp = crate::campanha::whatsapp_do_lead(&lead);
    r.telefone = crate::campanha::telefone_do_lead(&lead);
    let camp = crate::campanha::buscar(db, lead.campanha_id).await?;
    c.insert(
        "{servico}",
        camp.servico_nome
            .clone()
            .or(camp.oferta.clone())
            .unwrap_or_default()
            .to_lowercase(),
    );
    // último e-mail enviado ao lead: o follow-up vai na mesma conversa
    let anterior: Option<(String, String)> = ApoioMensagens::ultimo_email_ao_lead(db, l).await?;
    if let Some((mid, assunto)) = anterior {
        r.em_resposta_a = Some(mid);
        c.insert(
            "{assunto_original}",
            assunto.trim_start_matches("Re: ").to_string(),
        );
    }
    if t.tipo == "followup_lead" {
        r.tipo_envio = "followup".into();
    }
    Ok(())
}

/// Destino da empresa: o contato principal (ou os contatos da própria empresa).
async fn destino_empresa(db: &Db, e: i64, r: &mut Rascunho, c: &mut Campos) -> Resultado<()> {
    let contato: Option<(String, Option<String>, Option<String>, Option<String>)> =
        ApoioMensagens::contato_principal(db, e).await?;
    let emp: (Option<String>, Option<String>) = ApoioMensagens::contato_da_empresa(db, e).await?;
    if let Some((nome, email, wa, tel)) = contato {
        c.insert("{primeiro_nome}", primeiro_nome(Some(&nome)));
        r.para_nome = Some(nome);
        r.para_email = email.or(emp.0.clone());
        r.whatsapp = wa.or(tel.clone()).filter(|w| db::so_digitos(w).len() >= 10);
        r.telefone = tel.or(emp.1.clone());
    } else {
        r.para_email = emp.0;
        r.telefone = emp.1.clone();
        r.whatsapp = emp.1.filter(|w| db::so_digitos(w).len() == 11);
    }
    Ok(())
}

/// Campos da proposta: código, valor, envio e validade.
async fn campos_da_proposta(db: &Db, id: i64, c: &mut Campos) -> Resultado<()> {
    let p: Option<(
        String,
        i32,
        Decimal,
        Option<chrono::NaiveDateTime>,
        Option<NaiveDate>,
    )> = ApoioMensagens::proposta(db, id).await?;
    if let Some((cod, rev, total, env, val)) = p {
        c.insert("{proposta}", format!("{cod} Rev.{rev}"));
        c.insert(
            "{valor}",
            format!("R$ {}", eng_plataforma::dinheiro::valor(total)),
        );
        c.insert(
            "{data_envio}",
            env.map(|d| data_br(d.date())).unwrap_or_default(),
        );
        c.insert("{validade}", val.map(data_br).unwrap_or_default());
    }
    // checklist de início: o que ainda falta pedir ao cliente, como está agora
    if let Some(p) = ApoioMensagens::pendencias_inicio(db, id).await? {
        c.insert("{pendencias}", p);
    }
    Ok(())
}

/// Resposta a um e-mail recebido: quem mandou, o assunto e a conversa.
async fn campos_do_email(db: &Db, id: i64, r: &mut Rascunho, c: &mut Campos) -> Resultado<()> {
    let x: Option<(String, Option<String>, Option<String>, String)> =
        ApoioMensagens::email_recebido(db, id).await?;
    if let Some((de, nome, assunto, mid)) = x {
        r.para_email = Some(de);
        if let Some(n) = &nome {
            c.insert("{primeiro_nome}", primeiro_nome(Some(n)));
            r.para_nome = Some(n.clone());
        }
        c.insert(
            "{assunto_original}",
            assunto
                .unwrap_or_default()
                .trim_start_matches("Re: ")
                .to_string(),
        );
        r.em_resposta_a = Some(mid);
        r.tipo_envio = "resposta".into();
    }
    Ok(())
}

/// O que não veio da origem fica com o padrão (ou vazio).
fn completar(c: &mut Campos, t: &Tarefa) {
    if c.get("{servico}").is_none_or(|x| x.trim().is_empty()) {
        c.insert("{servico}", "o serviço".into());
    }
    c.entry("{assunto_original}")
        .or_insert_with(|| t.titulo.clone());
    // campos que só os tipos que saíram na 2.22 usavam ficam vazios (modelos antigos não mostram a chave)
    for k in [
        "{proposta}",
        "{valor}",
        "{data_envio}",
        "{validade}",
        "{titulo}",
        "{vencimento}",
        "{descricao_titulo}",
        "{vence}",
    ] {
        c.entry(k).or_default();
    }
}

/// Toque da cadência (ADR 0035): o canal do toque, se houver o contato dele.
fn canal_do_toque(t: &Tarefa, r: &Rascunho) -> Option<String> {
    let c = t.contexto.as_ref()?.0.get("canal")?.as_str()?;
    let tem = (c == "whatsapp" && r.whatsapp.is_some()) || (c == "email" && r.para_email.is_some());
    tem.then(|| c.to_string())
}

/// O canal sugerido: e-mail quando é conversa (follow-up, resposta), senão WhatsApp, senão e-mail.
fn canal_sugerido(r: &Rascunho) -> Option<String> {
    if r.para_email.is_some() && r.tipo_envio != "tarefa" {
        Some("email".into())
    } else if r.whatsapp.is_some() {
        Some("whatsapp".into())
    } else if r.para_email.is_some() {
        Some("email".into())
    } else {
        None
    }
}

/// Mesmo rascunho, reescrito pela IA com o histórico do cliente (o engenheiro revisa antes de enviar).
pub async fn rascunho_ia(
    db: &Db,
    ia: &eng_sistema::ia::Ia,
    cfg: &ConfigIa,
    t: &Tarefa,
) -> Resultado<Rascunho> {
    use eng_sistema::ia::Esquema;
    let mut r = rascunho(db, t).await?;
    if !r.tem_mensagem {
        return Ok(r);
    }
    let historico: Vec<(String, String)> = match t.empresa_id {
        Some(e) => ApoioMensagens::historico(db, e).await?,
        None => vec![],
    };
    let hist = historico
        .iter()
        .map(|(t, d)| format!("- {t}: {d}"))
        .collect::<Vec<_>>()
        .join("\n");
    let sistema = "Você escreve mensagens comerciais curtas e cordiais em português do Brasil para um engenheiro autônomo. \
                   Nunca invente valores, datas ou fatos que não estejam no rascunho ou no histórico. Responda só o JSON.";
    let usuario = format!(
        "TAREFA: {}\n{}\n\nHISTÓRICO COM O CLIENTE:\n{}\n\nRASCUNHO:\nAssunto: {}\n{}\n\nReescreva o rascunho deixando-o natural e direto \
         (no máximo 120 palavras), mantendo os fatos, números, a pergunta final e a assinatura.",
        t.titulo,
        t.descricao.clone().unwrap_or_default(),
        if hist.is_empty() { "(sem histórico)".into() } else { hist },
        r.assunto,
        r.texto
    );
    let g = ia
        .gerar(
            cfg,
            sistema,
            &usuario,
            &Esquema::Objeto(vec![
                ("assunto", Esquema::Mensagem),
                ("texto", Esquema::Mensagem),
            ]),
            420,
        )
        .await?;
    if let Some(a) = g.json["assunto"].as_str().filter(|a| !a.trim().is_empty()) {
        if !r.assunto.starts_with("Re: ") {
            r.assunto = a.trim().to_string();
        }
    }
    if let Some(x) = g.json["texto"].as_str().filter(|x| x.trim().len() > 20) {
        r.texto = x.trim().to_string();
        r.origem = "ia".into();
    }
    Ok(r)
}

/// A mensagem pronta da tarefa.
pub async fn rascunho_da_tarefa(db: &Db, id: i64) -> Resultado<Rascunho> {
    let t = agenda::buscar(db, id).await?;
    rascunho(db, &t).await
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn preenche_campos_e_limpa_sem_nome() {
        let mut c = BTreeMap::new();
        c.insert("{primeiro_nome}", String::new());
        c.insert("{empresa}", "Alfa".to_string());
        assert_eq!(
            aplicar("Olá {primeiro_nome}, tudo bem? {empresa}", &c),
            "Olá, tudo bem? Alfa"
        );
        c.insert("{primeiro_nome}", "Maria".to_string());
        assert_eq!(
            aplicar("Olá {primeiro_nome}, tudo bem?", &c),
            "Olá Maria, tudo bem?"
        );
        assert_eq!(primeiro_nome(Some("JOÃO DA SILVA")), "João");
    }

    #[test]
    fn todo_modelo_tem_rotulo_e_assinatura() {
        for (t, _, x) in PADRAO {
            assert_ne!(agenda::rotulo_tipo(t), "Tarefa", "{t} sem rótulo");
            assert!(x.contains("{assinatura}"), "{t}");
        }
    }
}
