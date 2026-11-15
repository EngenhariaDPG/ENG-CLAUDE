//! E-mail pelo Gmail (senha de app): fila de envio com ritmo seguro e leitura das
//! respostas aos e-mails que o próprio Eng enviou.
//!
//! Regras de convivência com o Gmail pessoal: poucos primeiros contatos por dia
//! (20, subindo até 40), só em dia útil e horário comercial, intervalo entre envios,
//! texto simples, "responda SAIR" no primeiro contato e parada imediata quando a
//! pessoa responde. A caixa de entrada só é olhada para achar respostas a envios do Eng.

use crate::campanha::{self, Canal, DadosContatoLead};
use chrono::{Duration, NaiveDateTime, Timelike};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::config::{ConfigEmail, ConfigIa};
use eng_sistema::db::{self, Db};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::sync::Arc;
use ts_rs::TS;

mod repositorio;
mod respostas;
#[cfg(test)]
mod testes;

use repositorio::{ApoioEmail, EnvioNovo, Envios, RecebidoNovo, Recebidos};
pub use respostas::*;

/// Teto de e-mails por dia (todos os tipos), para não passar do limite do Gmail.
pub const LIMITE_TOTAL_DIA: i64 = 400;

enum_texto!(
    /// Tipo do envio: primeiro contato, follow-up, de tarefa, resposta ou manual.
    TipoEnvio {
        PrimeiroContato => "primeiro_contato",
        Followup => "followup",
        Tarefa => "tarefa",
        Resposta => "resposta",
        Manual => "manual",
    }
);

enum_texto!(
    /// Como o Eng entendeu a resposta.
    Classificacao {
        Interessado => "interessado",
        Retornar => "retornar",
        SemInteresse => "sem_interesse",
        Sair => "sair",
        AutoResposta => "auto_resposta",
        Outro => "outro",
    }
);

impl Classificacao {
    /// O nome da classificação para a tela.
    pub fn rotulo(&self) -> &'static str {
        match self {
            Classificacao::Interessado => "Interessado",
            Classificacao::Retornar => "Pediu retorno depois",
            Classificacao::SemInteresse => "Sem interesse",
            Classificacao::Sair => "Pediu para sair",
            Classificacao::AutoResposta => "Resposta automática",
            Classificacao::Outro => "Outro assunto",
        }
    }
}

// ============================================================== texto

/// Confere a configuração de e-mail vinda da tela. Senha vazia mantém a atual.
pub fn conferir_config(mut e: ConfigEmail, atual: &ConfigEmail) -> Resultado<ConfigEmail> {
    e.endereco = e.endereco.trim().to_lowercase();
    if !e.endereco.is_empty() && normalizar_endereco(&e.endereco).is_none() {
        return Err(Erro::validacao("endereco", "E-mail inválido"));
    }
    if e.senha_app.trim().is_empty() {
        e.senha_app = atual.senha_app.clone();
    }
    // o Google mostra a senha de app em blocos de 4 letras
    e.senha_app = e.senha_app.replace(' ', "");
    if e.hora_inicio >= e.hora_fim || e.hora_fim > 24 {
        return Err(Erro::validacao("hora_fim", "Janela de horário inválida"));
    }
    if e.limite_inicial == 0 || e.limite_maximo < e.limite_inicial || e.limite_maximo > 200 {
        return Err(Erro::validacao(
            "limite_maximo",
            "Limites entre 1 e 200, máximo ≥ inicial",
        ));
    }
    if e.ativo && !e.configurado() {
        return Err(Erro::validacao(
            "senha_app",
            "Informe o endereço e a senha de app para ligar o e-mail",
        ));
    }
    Ok(e)
}

/// O endereço de e-mail conferido e em minúsculas (`None` se inválido)
pub fn normalizar_endereco(s: &str) -> Option<String> {
    let e = s.trim().trim_matches(['<', '>']).to_lowercase();
    let (u, d) = e.split_once('@')?;
    (!u.is_empty() && d.contains('.') && !e.contains(' ')).then_some(e)
}

const RODAPE: &str =
    "Se não fizer sentido para vocês, é só responder SAIR que não envio mais mensagens.";

/// Acrescenta o "responda SAIR" se o texto ainda não oferece saída.
pub fn com_rodape(corpo: &str) -> String {
    let b = corpo.to_lowercase();
    if b.contains("sair") || b.contains("não envio mais") || b.contains("nao envio mais") {
        corpo.to_string()
    } else {
        format!("{}\n\n{RODAPE}", corpo.trim_end())
    }
}

/// Tira a parte citada de uma resposta ("> …", "Em … escreveu:", "On … wrote:").
pub fn sem_citacao(texto: &str) -> String {
    let mut out = vec![];
    for l in texto.lines() {
        let t = l.trim();
        let baixo = t.to_lowercase();
        if t.starts_with('>')
            || (baixo.starts_with("em ") && baixo.ends_with("escreveu:"))
            || (baixo.starts_with("on ") && baixo.ends_with("wrote:"))
            || baixo.starts_with("-----original message")
            || baixo.starts_with("-----mensagem original")
            || baixo.starts_with("de: ") && out.len() > 1
        {
            break;
        }
        out.push(l);
    }
    out.join("\n").trim().to_string()
}

fn tem(t: &str, palavras: &[&str]) -> bool {
    palavras.iter().any(|p| t.contains(p))
}

/// Classificação por regras (sem IA). Devolve a classe e se a regra é forte o
/// bastante para aplicar sem confirmar (só SAIR e resposta automática).
pub fn classificar_regras(assunto: &str, texto: &str) -> (Classificacao, bool) {
    let a = assunto.to_lowercase();
    let t = texto.to_lowercase();
    let t = t.trim();
    if tem(
        &a,
        &[
            "resposta automática",
            "resposta automatica",
            "automatic reply",
            "auto:",
            "out of office",
            "ausência",
            "ausencia",
        ],
    ) || tem(
        t,
        &[
            "estou de férias",
            "estou de ferias",
            "fora do escritório",
            "fora do escritorio",
            "out of office",
            "mensagem automática",
            "mensagem automatica",
            "retornarei em",
            "estarei ausente",
        ],
    ) {
        return (Classificacao::AutoResposta, true);
    }
    let primeira = t
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches(['.', '!']);
    if primeira == "sair"
        || t == "sair"
        || tem(
            t,
            &[
                "descadastr",
                "remover meu e-mail",
                "remova meu",
                "não quero receber",
                "nao quero receber",
                "não me envie",
                "nao me envie",
                "pare de enviar",
            ],
        )
    {
        return (Classificacao::Sair, true);
    }
    if tem(
        t,
        &[
            "não temos interesse",
            "nao temos interesse",
            "não tenho interesse",
            "nao tenho interesse",
            "sem interesse",
            "não precisamos",
            "nao precisamos",
            "já temos fornecedor",
            "ja temos fornecedor",
            "já temos empresa",
            "ja temos empresa",
            "não há interesse",
            "nao ha interesse",
        ],
    ) {
        return (Classificacao::SemInteresse, false);
    }
    if tem(
        t,
        &[
            "mais para frente",
            "mais pra frente",
            "próximo mês",
            "proximo mes",
            "próximo ano",
            "proximo ano",
            "retorne em",
            "entre em contato em",
            "no momento não",
            "no momento nao",
            "agora não",
            "agora nao",
            "depois do",
        ],
    ) {
        return (Classificacao::Retornar, false);
    }
    if tem(
        t,
        &[
            "interesse",
            "pode enviar",
            "pode mandar",
            "me envie",
            "me envia",
            "manda ",
            "orçamento",
            "orcamento",
            "proposta",
            "valor",
            "quanto custa",
            "preço",
            "preco",
            "ligar",
            "telefone",
            "whatsapp",
            "agendar",
            "visita",
            "reunião",
            "reuniao",
            "conversar",
        ],
    ) {
        return (Classificacao::Interessado, false);
    }
    (Classificacao::Outro, false)
}

// ============================================================== fila de envio

/// Um e-mail na fila (ou já enviado)
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Envio {
    /// Identificador no banco.
    pub id: i64,
    /// Tipo do envio.
    #[ts(as = "TipoEnvio")]
    pub tipo: String,
    /// Lead (id).
    pub lead_id: Option<i64>,
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Tarefa da agenda (id).
    pub tarefa_id: Option<i64>,
    /// Destinatário.
    pub para: String,
    /// Nome do destinatário.
    pub nome_para: Option<String>,
    /// Assunto.
    pub assunto: String,
    /// Texto.
    pub corpo: String,
    /// Message-ID do e-mail (para casar as respostas)
    pub message_id: String,
    /// Message-ID do e-mail que este responde.
    pub em_resposta_a: Option<String>,
    /// Na fila, enviado, erro ou cancelado.
    pub estado: String,
    /// Tentativas de envio.
    pub tentativas: i32,
    /// O último erro de envio.
    pub erro: Option<String>,
    /// A partir de quando pode sair.
    pub agendado_para: NaiveDateTime,
    /// Quando saiu.
    pub enviado_em: Option<NaiveDateTime>,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
}

/// O que a tela manda para pôr um e-mail na fila.
#[derive(Debug, Clone, Default, Deserialize, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct NovoEnvio {
    /// Tipo do envio (padrão: manual)
    pub tipo: Option<TipoEnvio>,
    /// Lead (id).
    pub lead_id: Option<i64>,
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Tarefa da agenda (id).
    pub tarefa_id: Option<i64>,
    /// Destinatário.
    #[ts(optional = nullable, as = "Option<String>")]
    pub para: String,
    /// Nome do destinatário.
    pub nome_para: Option<String>,
    /// Assunto.
    #[ts(optional = nullable, as = "Option<String>")]
    pub assunto: String,
    /// Texto.
    #[ts(optional = nullable, as = "Option<String>")]
    pub corpo: String,
    /// Message-ID do e-mail que este responde.
    pub em_resposta_a: Option<String>,
}

fn novo_message_id(endereco: &str) -> String {
    let dominio = endereco.split_once('@').map(|x| x.1).unwrap_or("eng.local");
    let mut b = [0u8; 9];
    let _ = getrandom::getrandom(&mut b);
    let r: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("<eng.{}.{r}@{dominio}>", db::agora().format("%Y%m%d%H%M%S"))
}

async fn bloqueado(db: &Db, para: &str) -> Resultado<bool> {
    Ok(ApoioEmail::nao_contatar(db, para).await? || Recebidos::pediu_para_sair(db, para).await?)
}

/// Põe um e-mail na fila. O envio acontece no ritmo configurado.
pub async fn enfileirar(db: &Db, cfg: &ConfigEmail, n: NovoEnvio) -> Resultado<Envio> {
    if !cfg.configurado() {
        return Err(Erro::Regra(
            "Configure o e-mail em Configurações → E-mail".into(),
        ));
    }
    let para = normalizar_endereco(&n.para)
        .ok_or_else(|| Erro::validacao("para", "E-mail de destino inválido"))?;
    let assunto = db::obrigatorio("assunto", "Assunto", &n.assunto)?;
    let mut corpo = db::obrigatorio("corpo", "Mensagem", &n.corpo)?;
    let tipo = n.tipo.unwrap_or(TipoEnvio::Manual);
    if bloqueado(db, &para).await? {
        return Err(Erro::Regra(format!("{para} pediu para não ser contatado")));
    }
    if tipo == TipoEnvio::PrimeiroContato {
        if let Some(l) = n.lead_id {
            if Envios::tem_primeiro_contato(db, l).await? {
                return Err(Erro::Regra(
                    "O primeiro e-mail deste lead já está na fila ou foi enviado".into(),
                ));
            }
        }
        if cfg.rodape_sair {
            corpo = com_rodape(&corpo);
        }
    }
    let mid = novo_message_id(&cfg.endereco);
    let r = Envios::inserir(
        db,
        &EnvioNovo {
            tipo: tipo.as_str(),
            lead_id: n.lead_id,
            empresa_id: n.empresa_id,
            tarefa_id: n.tarefa_id,
            para: &para,
            nome_para: db::opcional(&n.nome_para),
            assunto: &assunto,
            corpo: &corpo,
            message_id: &mid,
            em_resposta_a: db::opcional(&n.em_resposta_a),
        },
    )
    .await?;
    buscar(db, r).await
}

/// O e-mail pelo id.
pub async fn buscar(db: &Db, id: i64) -> Resultado<Envio> {
    Envios::buscar(db, id).await
}

/// Primeiro e-mail do lead (mensagem de e-mail aprovada → fila).
pub async fn enfileirar_lead(db: &Db, cfg: &ConfigEmail, lead_id: i64) -> Resultado<Envio> {
    let lead = campanha::lead_buscar(db, lead_id).await?;
    if matches!(lead.etapa.as_str(), "descartado" | "convertido") {
        return Err(Erro::Regra(format!("Lead {}", lead.etapa)));
    }
    let para = campanha::email_do_lead(&lead).ok_or_else(|| {
        Erro::Regra(if campanha::email_descartado(&lead) {
            "O e-mail deste lead foi descartado na validação dos contatos (contador ou inválido). \
             Confirme o e-mail na tela do lead se ele estiver certo"
                .into()
        } else {
            "Este lead não tem e-mail".into()
        })
    })?;
    if lead.validacao.as_deref() == Some("fechada") {
        return Err(Erro::Regra(
            "O Google Maps diz que esta empresa fechou. Confira antes de enviar".into(),
        ));
    }
    let m = ApoioEmail::mensagem_de_email(db, lead_id).await?;
    let (assunto, corpo) = m.ok_or_else(|| {
        Erro::Regra("Escreva (ou gere) a mensagem de e-mail do lead primeiro".into())
    })?;
    enfileirar(
        db,
        cfg,
        NovoEnvio {
            tipo: Some(TipoEnvio::PrimeiroContato),
            lead_id: Some(lead_id),
            para,
            nome_para: lead.decisor.clone(),
            assunto: assunto.unwrap_or_else(|| format!("Engenharia para a {}", lead.nome())),
            corpo,
            ..Default::default()
        },
    )
    .await
}

/// O que a fila de uma campanha fez.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct ResultadoLote {
    /// E-mails postos na fila.
    pub enfileirados: u32,
    /// Leads sem e-mail.
    pub sem_email: u32,
    /// Leads sem a mensagem de e-mail escrita.
    pub sem_mensagem: u32,
    /// Já estavam na fila (ou já foram enviados)
    pub ja_na_fila: u32,
    /// Pediram para não ser contatados.
    pub bloqueados: u32,
    /// E-mail descartado na validação (contador, inválido) ou empresa fechada.
    pub contato_invalido: u32,
}

/// Todos os leads aprovados da campanha com mensagem de e-mail e endereço.
pub async fn enfileirar_campanha(
    db: &Db,
    cfg: &ConfigEmail,
    campanha_id: i64,
) -> Resultado<ResultadoLote> {
    let ids = ApoioEmail::aprovados_da_campanha(db, campanha_id).await?;
    let mut r = ResultadoLote::default();
    for id in ids {
        match enfileirar_lead(db, cfg, id).await {
            Ok(_) => r.enfileirados += 1,
            Err(Erro::Regra(m)) if m.contains("não tem e-mail") => r.sem_email += 1,
            Err(Erro::Regra(m)) if m.contains("validação dos contatos") || m.contains("fechou") => {
                r.contato_invalido += 1
            }
            Err(Erro::Regra(m)) if m.contains("mensagem de e-mail") => r.sem_mensagem += 1,
            Err(Erro::Regra(m)) if m.contains("já está na fila") => r.ja_na_fila += 1,
            Err(Erro::Regra(m)) if m.contains("não ser contatado") => r.bloqueados += 1,
            Err(Erro::Validacao { .. }) => r.sem_email += 1,
            Err(e) => return Err(e),
        }
    }
    Ok(r)
}

/// Cancela o e-mail que ainda não saiu.
pub async fn cancelar(db: &Db, id: i64) -> Resultado<Envio> {
    if !Envios::cancelar(db, id).await? {
        return Err(Erro::Regra(
            "Só dá para cancelar e-mail que ainda não saiu".into(),
        ));
    }
    buscar(db, id).await
}

/// Devolve à fila um e-mail que deu erro.
pub async fn reenviar(db: &Db, id: i64) -> Resultado<Envio> {
    Envios::reenviar(db, id).await?;
    buscar(db, id).await
}

/// Filtro da lista de e-mails.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct FiltroEnvio {
    /// Só os e-mails nesta situação.
    pub estado: Option<String>,
    /// Lead (id).
    pub lead_id: Option<i64>,
    /// Máximo de linhas.
    pub limite: Option<i64>,
}

/// Os e-mails, a fila primeiro.
pub async fn listar(db: &Db, f: FiltroEnvio) -> Resultado<Vec<Envio>> {
    Envios::listar(db, &f).await
}

/// Primeiros contatos permitidos hoje: começa em `limite_inicial` e sobe por semana.
pub async fn limite_hoje(db: &Db, cfg: &ConfigEmail) -> Resultado<i64> {
    let primeiro = Envios::primeiro_contato_enviado_em(db).await?;
    let semanas = primeiro
        .map(|p| (db::agora() - p).num_days() / 7)
        .unwrap_or(0);
    let l = cfg.limite_inicial as i64 + cfg.aumento_semanal as i64 * semanas;
    Ok(l.min(cfg.limite_maximo as i64).max(1))
}

/// Os números do e-mail para a tela.
#[derive(Debug, Clone, Serialize, Default, TS)]
#[ts(rename = "ContagemEmail")]
pub struct Contagem {
    /// Na fila.
    pub fila: i64,
    /// Enviados hoje.
    pub enviados_hoje: i64,
    /// Primeiros contatos enviados hoje.
    pub primeiros_hoje: i64,
    /// Limite de primeiros contatos hoje.
    pub limite_hoje: i64,
    /// Com erro.
    pub erros: i64,
    /// Respostas esperando a confirmação do engenheiro.
    pub respostas_pendentes: i64,
}

/// Os números do e-mail.
pub async fn contagem(db: &Db, cfg: &ConfigEmail) -> Resultado<Contagem> {
    let (fila, hoje, prim, erros) = Envios::contagem(db).await?;
    let pend = Recebidos::pendentes(db).await?;
    Ok(Contagem {
        fila,
        enviados_hoje: hoje,
        primeiros_hoje: prim,
        limite_hoje: limite_hoje(db, cfg).await?,
        erros,
        respostas_pendentes: pend,
    })
}

/// Pode enviar agora? (dia útil, janela de horário, intervalo e limites). Devolve o próximo envio.
pub async fn proximo(db: &Db, cfg: &ConfigEmail, agora: NaiveDateTime) -> Resultado<Option<Envio>> {
    let cal = eng_base::calendario::Calendario::carregar(db).await?;
    if !cal.util(agora.date()) || agora.hour() < cfg.hora_inicio || agora.hour() >= cfg.hora_fim {
        return Ok(None);
    }
    let ultimo = Envios::ultimo_enviado_em(db).await?;
    if let Some(u) = ultimo {
        if agora - u < Duration::seconds(cfg.intervalo_min_s as i64) {
            return Ok(None);
        }
    }
    let c = contagem(db, cfg).await?;
    if c.enviados_hoje >= LIMITE_TOTAL_DIA {
        return Ok(None);
    }
    let pode_frio = c.primeiros_hoje < c.limite_hoje;
    Envios::proximo_da_fila(db, agora, pode_frio).await
}

// ============================================================== SMTP

fn remetente(
    cfg: &ConfigEmail,
    nome_padrao: Option<String>,
) -> Resultado<lettre::message::Mailbox> {
    let nome = cfg
        .nome_remetente
        .clone()
        .filter(|n| !n.trim().is_empty())
        .or(nome_padrao);
    let addr: lettre::Address = cfg
        .endereco
        .trim()
        .parse()
        .map_err(|_| Erro::validacao("endereco", "Endereço de e-mail inválido"))?;
    Ok(lettre::message::Mailbox::new(nome, addr))
}

fn transporte(cfg: &ConfigEmail) -> Resultado<lettre::AsyncSmtpTransport<lettre::Tokio1Executor>> {
    use lettre::transport::smtp::authentication::Credentials;
    use lettre::{AsyncSmtpTransport, Tokio1Executor};
    let cred = Credentials::new(
        cfg.endereco.trim().to_string(),
        cfg.senha_app.replace(' ', ""),
    );
    let b = match cfg.seguranca.as_str() {
        "nenhuma" => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&cfg.smtp_host),
        "starttls" => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&cfg.smtp_host)
            .map_err(|e| Erro::Regra(format!("SMTP: {e}")))?,
        _ => AsyncSmtpTransport::<Tokio1Executor>::relay(&cfg.smtp_host)
            .map_err(|e| Erro::Regra(format!("SMTP: {e}")))?,
    };
    Ok(b.port(cfg.smtp_porta)
        .credentials(cred)
        .timeout(Some(std::time::Duration::from_secs(30)))
        .build())
}

fn erro_smtp(e: impl std::fmt::Display) -> Erro {
    let m = e.to_string();
    if m.contains("535")
        || m.to_lowercase().contains("username and password")
        || m.to_lowercase().contains("authentication")
    {
        Erro::Regra("O Gmail recusou o login: confira o endereço e a senha de app (Conta Google → Segurança → Senhas de app)".into())
    } else {
        Erro::Regra(format!("Falha ao enviar: {m}"))
    }
}

/// O erro é de login no Gmail (senha de app errada)? Esse não conta tentativa.
pub fn falha_de_login(e: &Erro) -> bool {
    e.to_string().contains("recusou o login")
}

/// Envia um e-mail da fila e registra os efeitos (lead contatado, tarefa concluída).
pub async fn enviar(db: &Db, cfg: &ConfigEmail, e: &Envio) -> Resultado<()> {
    use lettre::message::{header::ContentType, Mailbox};
    use lettre::AsyncTransport;
    let esc = eng_base::escritorio::ver(db).await?;
    let de = remetente(
        cfg,
        esc.responsavel.clone().filter(|r| !r.trim().is_empty()),
    )?;
    let para_addr: lettre::Address = e
        .para
        .parse()
        .map_err(|_| Erro::validacao("para", "Destino inválido"))?;
    let para = Mailbox::new(
        e.nome_para.clone().filter(|n| !n.contains(['(', ')'])),
        para_addr,
    );
    let mut b = lettre::Message::builder()
        .from(de)
        .to(para)
        .subject(e.assunto.clone())
        .message_id(Some(e.message_id.clone()))
        .header(ContentType::TEXT_PLAIN);
    if let Some(r) = &e.em_resposta_a {
        b = b.in_reply_to(r.clone()).references(r.clone());
    }
    let msg = b
        .body(e.corpo.clone())
        .map_err(|x| Erro::Regra(format!("Mensagem inválida: {x}")))?;
    let r = transporte(cfg)?.send(msg).await;
    match r {
        Ok(_) => {
            Envios::marcar_enviado(db, e.id).await?;
            efeitos_do_envio(db, e).await;
            Ok(())
        }
        Err(x) => {
            let err = erro_smtp(&x);
            if !falha_de_login(&err) {
                Envios::anotar_falha(db, e.id, &err.to_string()).await?;
            }
            Err(err)
        }
    }
}

async fn efeitos_do_envio(db: &Db, e: &Envio) {
    if let Some(l) = e.lead_id {
        if matches!(e.tipo.as_str(), "primeiro_contato" | "followup") {
            let r = campanha::lead_registrar_contato(
                db,
                l,
                DadosContatoLead {
                    canal: Some(Canal::Email),
                    resultado: Some("enviado".into()),
                    descricao: Some(format!("E-mail enviado pelo Eng: {}", e.assunto)),
                    retornar_em: None,
                },
            )
            .await;
            if let Err(x) = r {
                tracing::warn!("lead {l} após envio: {x}");
            }
        }
    }
    if let Some(t) = e.tarefa_id {
        let _ =
            eng_base::agenda::concluir(db, t, Some(format!("E-mail enviado: {}", e.assunto))).await;
    }
}

/// Testa login no SMTP e no IMAP.
/// Resultado do teste da conta de e-mail.
#[derive(Debug, Clone, Serialize, TS)]
pub struct TesteEmail {
    /// envio e leitura funcionaram
    pub ok: bool,
    /// texto para a tela
    pub mensagem: String,
}

/// Testa o envio (SMTP) e a leitura (IMAP) da conta configurada.
pub async fn testar(cfg: &ConfigEmail) -> Resultado<TesteEmail> {
    if !cfg.configurado() {
        return Err(Erro::Regra("Informe o endereço e a senha de app".into()));
    }
    let smtp = match transporte(cfg)?.test_connection().await {
        Ok(true) => Ok(()),
        Ok(false) => Err("o servidor não respondeu".to_string()),
        Err(e) => Err(erro_smtp(e).to_string()),
    };
    let imap = match sessao_imap(cfg).await {
        Ok(mut s) => {
            let r = s
                .select("INBOX")
                .await
                .map(|_| ())
                .map_err(|e| e.to_string());
            let _ = s.logout().await;
            r
        }
        Err(e) => Err(e.to_string()),
    };
    match (smtp, imap) {
        (Ok(()), Ok(())) => {}
        (Err(a), Err(b)) => return Err(Erro::Regra(format!("Envio: {a}. Leitura: {b}"))),
        (Err(a), Ok(())) => return Err(Erro::Regra(format!("Envio: {a}"))),
        (Ok(()), Err(b)) => return Err(Erro::Regra(format!("Leitura: {b}"))),
    }
    Ok(TesteEmail {
        ok: true,
        mensagem: "Envio e leitura funcionando".into(),
    })
}
