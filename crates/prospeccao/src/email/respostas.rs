//! Leitura das respostas (IMAP): só as que respondem a envios do Eng; classificação por regras
//! (e IA, se houver), parada da fila para quem respondeu e tarefa para responder.

use super::*;

pub(super) trait Fluxo:
    tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + std::fmt::Debug
{
}
impl<T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + std::fmt::Debug> Fluxo for T {}

pub(super) type Sessao = async_imap::Session<Box<dyn Fluxo>>;

pub(super) fn config_tls() -> Arc<tokio_rustls::rustls::ClientConfig> {
    use tokio_rustls::rustls;
    let mut raizes = rustls::RootCertStore::empty();
    for c in rustls_native_certs::load_native_certs().certs {
        let _ = raizes.add(c);
    }
    let provedor = Arc::new(rustls::crypto::ring::default_provider());
    let cfg = rustls::ClientConfig::builder_with_provider(provedor)
        .with_safe_default_protocol_versions()
        .expect("protocolos TLS")
        .with_root_certificates(raizes)
        .with_no_client_auth();
    Arc::new(cfg)
}

pub(super) async fn sessao_imap(cfg: &ConfigEmail) -> Resultado<Sessao> {
    let tcp = tokio::time::timeout(
        std::time::Duration::from_secs(20),
        tokio::net::TcpStream::connect((cfg.imap_host.as_str(), cfg.imap_porta)),
    )
    .await
    .map_err(|_| Erro::Regra("Leitura de e-mail: tempo esgotado ao conectar".into()))?
    .map_err(|e| Erro::Regra(format!("Leitura de e-mail: {e}")))?;
    let fluxo: Box<dyn Fluxo> = if cfg.seguranca == "nenhuma" {
        Box::new(tcp)
    } else {
        let nome = tokio_rustls::rustls::pki_types::ServerName::try_from(cfg.imap_host.clone())
            .map_err(|_| Erro::Regra("Servidor IMAP inválido".into()))?;
        let tls = tokio_rustls::TlsConnector::from(config_tls())
            .connect(nome, tcp)
            .await
            .map_err(|e| Erro::Regra(format!("Leitura de e-mail (TLS): {e}")))?;
        Box::new(tls)
    };
    let mut cliente = async_imap::Client::new(fluxo);
    match cliente.read_response().await {
        Some(Ok(_)) => {}
        Some(Err(e)) => return Err(Erro::Regra(format!("IMAP: {e}"))),
        None => return Err(Erro::Regra("IMAP: o servidor fechou a conexão".into())),
    }
    cliente
        .login(cfg.endereco.trim(), cfg.senha_app.replace(' ', ""))
        .await
        .map_err(|(e, _)| {
            let m = e.to_string();
            if m.to_lowercase().contains("auth") || m.contains("credentials") || m.contains("Invalid") {
                Erro::Regra("O Gmail recusou o login na leitura: confira a senha de app e se o IMAP está ativo".into())
            } else {
                Erro::Regra(format!("IMAP: {m}"))
            }
        })
}

/// O que a leitura da caixa de entrada fez.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct ResultadoLeitura {
    /// Mensagens olhadas.
    pub verificados: u32,
    /// Respostas a e-mails do Eng.
    pub respostas: u32,
    /// Respostas que esperam a confirmação do engenheiro.
    pub pendentes: u32,
    /// E-mails do formulário do site que viraram contatos que chegaram.
    pub formularios: u32,
}

/// Mensagem já lida da caixa (separada do IMAP para poder testar).
#[derive(Debug, Clone, Default)]
pub struct MensagemLida {
    /// Identificador da mensagem no IMAP.
    pub uid: Option<u32>,
    /// Message-ID.
    pub message_id: String,
    /// Message-ID da mensagem que esta responde.
    pub in_reply_to: Option<String>,
    /// Message-IDs da conversa (cabeçalho References)
    pub referencias: Vec<String>,
    /// Remetente.
    pub de: String,
    /// Nome do remetente.
    pub nome_de: Option<String>,
    /// Assunto.
    pub assunto: String,
    /// Texto (sem HTML)
    pub texto: String,
    /// Data da mensagem.
    pub data: Option<NaiveDateTime>,
}

/// Lê uma mensagem bruta (RFC 822)
pub fn ler_mensagem(bruto: &[u8], uid: Option<u32>) -> Option<MensagemLida> {
    let m = mail_parser::MessageParser::default().parse(bruto)?;
    let de = m
        .from()
        .and_then(|f| f.first())
        .and_then(|a| a.address())?
        .to_lowercase();
    let nome_de = m
        .from()
        .and_then(|f| f.first())
        .and_then(|a| a.name())
        .map(String::from);
    let mid = m
        .message_id()
        .map(|x| format!("<{}>", x.trim_matches(['<', '>'])))?;
    let irt = m
        .in_reply_to()
        .as_text()
        .map(|x| format!("<{}>", x.trim_matches(['<', '>'])));
    let refs: Vec<String> = match m.references() {
        mail_parser::HeaderValue::Text(t) => vec![format!("<{}>", t.trim_matches(['<', '>']))],
        mail_parser::HeaderValue::TextList(l) => l
            .iter()
            .map(|t| format!("<{}>", t.trim_matches(['<', '>'])))
            .collect(),
        _ => vec![],
    };
    let texto = m.body_text(0).map(|t| t.to_string()).unwrap_or_default();
    let data = m
        .date()
        .and_then(|d| chrono::DateTime::from_timestamp(d.to_timestamp(), 0))
        .map(|d| d.with_timezone(&chrono::Local).naive_local());
    Some(MensagemLida {
        uid,
        message_id: mid,
        in_reply_to: irt,
        referencias: refs,
        de,
        nome_de,
        assunto: m.subject().unwrap_or("").to_string(),
        texto,
        data,
    })
}

/// Lê as mensagens novas da caixa de entrada e processa as que respondem a envios do Eng.
pub async fn ler_respostas(
    db: &Db,
    cfg: &ConfigEmail,
    ia: Option<(&eng_sistema::ia::Ia, &ConfigIa)>,
) -> Resultado<ResultadoLeitura> {
    let mut s = sessao_imap(cfg).await?;
    let caixa = s
        .select("INBOX")
        .await
        .map_err(|e| Erro::Regra(format!("IMAP: {e}")))?;
    let validade = caixa.uid_validity.unwrap_or(0).to_string();
    let ultimo = ultimo_uid(db, &validade).await?;
    let consulta = if ultimo > 0 {
        format!("UID {}:*", ultimo + 1)
    } else {
        format!(
            "SINCE {}",
            (db::hoje() - Duration::days(14)).format("%d-%b-%Y")
        )
    };
    let uids: Vec<u32> = s
        .uid_search(&consulta)
        .await
        .map_err(|e| Erro::Regra(format!("IMAP: {e}")))?
        .into_iter()
        .filter(|u| *u > ultimo)
        .collect();
    let mut r = ResultadoLeitura::default();
    let mut maior = ultimo;
    let mut lidas = vec![];
    if !uids.is_empty() {
        lidas = baixar_respostas(&mut s, db, cfg, &uids, (&mut r, &mut maior)).await?;
    }
    let _ = s.logout().await;
    for m in lidas {
        if cfg.eh_formulario(&m.de, &m.assunto) {
            if registrar_formulario(db, &m).await? {
                r.formularios += 1;
            }
            continue;
        }
        if let Some(p) = processar_resposta(db, cfg, &m, ia).await? {
            r.respostas += 1;
            if p {
                r.pendentes += 1;
            }
        }
    }
    eng_sistema::parametros::gravar(db, "email_uidvalidity", &validade).await?;
    eng_sistema::parametros::gravar(db, "email_ultimo_uid", &maior.to_string()).await?;
    eng_sistema::parametros::gravar(db, "email_lido_em", &db::agora().to_string()).await?;
    Ok(r)
}

/// O e-mail do formulário do site vira um contato que chegou (com a tarefa de responder). Devolve
/// `true` se era novo.
pub async fn registrar_formulario(db: &Db, m: &MensagemLida) -> Resultado<bool> {
    let mut d = eng_crm::entrada::ler_formulario(&m.texto);
    d.recebido_em = m.data;
    d.email_message_id = Some(m.message_id.clone());
    if d.mensagem.is_none() && d.nome.is_none() && d.telefone.is_none() && d.email.is_none() {
        // formulário sem os rótulos conhecidos: guarda o texto inteiro
        d.mensagem = Some(format!("{}\n\n{}", m.assunto, m.texto.trim()));
    }
    match eng_crm::entrada::registrar(db, d.clone()).await {
        Ok(e) => Ok(e.is_some()),
        // telefone ou e-mail esquisito no formulário: guarda sem eles, com o texto
        Err(Erro::Validacao { .. }) => Ok(eng_crm::entrada::registrar(
            db,
            eng_crm::entrada::DadosEntrada {
                telefone: None,
                email: None,
                cnpj: None,
                mensagem: Some(format!("{}\n\n{}", m.assunto, m.texto.trim())),
                ..d
            },
        )
        .await?
        .is_some()),
        Err(e) => Err(e),
    }
}

/// A mensagem responde a um envio do Eng? (pelos cabeçalhos ou pelo remetente)
pub(super) async fn casar(
    db: &Db,
    cfg: &ConfigEmail,
    m: &MensagemLida,
) -> Resultado<Option<Envio>> {
    if m.de == cfg.endereco.trim().to_lowercase() {
        return Ok(None);
    }
    let mut ids: Vec<&String> = m.referencias.iter().collect();
    if let Some(i) = &m.in_reply_to {
        ids.push(i);
    }
    for id in ids {
        let e = Envios::pelo_message_id(db, id).await?;
        if e.is_some() {
            return Ok(e);
        }
    }
    Envios::ultimo_enviado_para(db, &m.de).await
}

/// Registra a resposta, classifica e cria a tarefa. Devolve `Some(pendente)` se era resposta.
pub async fn processar_resposta(
    db: &Db,
    cfg: &ConfigEmail,
    m: &MensagemLida,
    ia: Option<(&eng_sistema::ia::Ia, &ConfigIa)>,
) -> Resultado<Option<bool>> {
    let Some(envio) = casar(db, cfg, m).await? else {
        return Ok(None);
    };
    if Recebidos::ja_registrado(db, &m.message_id).await? {
        return Ok(None);
    }
    let texto = sem_citacao(&m.texto);
    let (classe, forte, por) = classificar(&m.assunto, &texto, ia).await;
    let estado = if classe == Classificacao::AutoResposta {
        "ignorado"
    } else if forte {
        "confirmado"
    } else {
        "pendente"
    };
    let id = Recebidos::inserir(
        db,
        &RecebidoNovo {
            mensagem: m,
            texto: &texto,
            envio: &envio,
            classificacao: classe.as_str(),
            classificado_por: por,
            estado,
        },
    )
    .await?;
    if classe == Classificacao::AutoResposta {
        return Ok(Some(false));
    }
    // respondeu: para tudo o que estava na fila para esta pessoa
    Envios::cancelar_da_pessoa(db, &m.de, envio.lead_id).await?;
    if let Some(l) = envio.lead_id {
        crate::campanha::Leads::marcar_respondeu(db, l).await?;
        let _ = campanha::evento_db(
            db,
            l,
            "contato",
            &format!(
                "Respondeu por e-mail ({}): {}",
                classe.rotulo().to_lowercase(),
                resumo(&texto)
            ),
        )
        .await;
    }
    if forte {
        aplicar(db, id, classe).await?;
        return Ok(Some(false));
    }
    tarefa_de_resposta(db, m, &texto, &envio, (id, classe)).await?;
    Ok(Some(true))
}

/// O último UID lido (zero se a caixa mudou de UIDVALIDITY ou nunca foi lida).
async fn ultimo_uid(db: &Db, validade: &str) -> Resultado<u32> {
    Ok(
        match (
            eng_sistema::parametros::ler(db, "email_uidvalidity").await?,
            eng_sistema::parametros::ler(db, "email_ultimo_uid").await?,
        ) {
            (Some(v), Some(u)) if v == validade => u.parse().unwrap_or(0),
            _ => 0,
        },
    )
}

/// Baixa os cabeçalhos das mensagens novas e o corpo só das que respondem a envios do Eng.
async fn baixar_respostas(
    s: &mut Sessao,
    db: &Db,
    cfg: &ConfigEmail,
    uids: &[u32],
    (r, maior): (&mut ResultadoLeitura, &mut u32),
) -> Resultado<Vec<MensagemLida>> {
    let mut lidas = vec![];
    let lista = uids
        .iter()
        .map(|u| u.to_string())
        .collect::<Vec<_>>()
        .join(",");
    // cabeçalhos primeiro: só baixa o corpo do que é resposta a um envio do Eng
    let mut candidatos = vec![];
    {
        let mut f = s
            .uid_fetch(&lista, "(UID BODY.PEEK[HEADER])")
            .await
            .map_err(|e| Erro::Regra(format!("IMAP: {e}")))?;
        while let Some(x) = f.next().await {
            let x = x.map_err(|e| Erro::Regra(format!("IMAP: {e}")))?;
            let Some(uid) = x.uid else { continue };
            *maior = (*maior).max(uid);
            r.verificados += 1;
            if let Some(m) = x.header().and_then(|h| ler_mensagem(h, Some(uid))) {
                candidatos.push(m);
            }
        }
    }
    let mut quero = vec![];
    for m in candidatos {
        if cfg.eh_formulario(&m.de, &m.assunto) || casar(db, cfg, &m).await?.is_some() {
            quero.push(m.uid.unwrap_or(0));
        }
    }
    if !quero.is_empty() {
        let lista = quero
            .iter()
            .map(|u| u.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let mut f = s
            .uid_fetch(&lista, "(UID BODY.PEEK[])")
            .await
            .map_err(|e| Erro::Regra(format!("IMAP: {e}")))?;
        while let Some(x) = f.next().await {
            let x = x.map_err(|e| Erro::Regra(format!("IMAP: {e}")))?;
            if let Some(m) = x.body().and_then(|b| ler_mensagem(b, x.uid)) {
                lidas.push(m);
            }
        }
    }
    Ok(lidas)
}

/// Classifica a resposta pelas regras; se não for certeiro, pela IA (quando há). Devolve (classe, certeira, por quem).
async fn classificar(
    assunto: &str,
    texto: &str,
    ia: Option<(&eng_sistema::ia::Ia, &ConfigIa)>,
) -> (Classificacao, bool, &'static str) {
    let (mut classe, forte) = classificar_regras(assunto, texto);
    let mut por = "regra";
    if !forte {
        if let Some((ia, cfg_ia)) = ia {
            if let Ok(c) = classificar_ia(ia, cfg_ia, assunto, texto).await {
                classe = c;
                por = "ia";
            }
        }
    }
    (classe, forte, por)
}

/// A tarefa para responder (ou confirmar a classificação) do e-mail recebido.
async fn tarefa_de_resposta(
    db: &Db,
    m: &MensagemLida,
    texto: &str,
    envio: &Envio,
    (id, classe): (i64, Classificacao),
) -> Resultado<()> {
    let quem = m.nome_de.clone().unwrap_or_else(|| m.de.clone());
    let mut tx = db.begin().await?;
    let tarefa = eng_base::agenda::criar_tx(
        &mut tx,
        eng_base::agenda::NovaTarefa {
            tipo: "responder_email".into(),
            titulo: format!(
                "Responder e-mail de {quem} ({})",
                classe.rotulo().to_lowercase()
            ),
            descricao: Some(format!("{}\n\n{}", m.assunto, resumo(texto))),
            prioridade: if classe == Classificacao::Interessado {
                1
            } else {
                2
            },
            origem_tipo: "email".into(),
            origem_id: Some(id),
            lead_id: envio.lead_id,
            empresa_id: envio.empresa_id,
            chave_unica: Some(format!("responder_email:{id}")),
            ..Default::default()
        },
    )
    .await?;
    tx.commit().await?;
    Recebidos::ligar_tarefa(db, id, tarefa).await?;
    Ok(())
}

pub(super) fn resumo(t: &str) -> String {
    let s: String = t.chars().take(400).collect();
    if t.chars().count() > 400 {
        format!("{s}…")
    } else {
        s
    }
}

pub(super) async fn classificar_ia(
    ia: &eng_sistema::ia::Ia,
    cfg: &ConfigIa,
    assunto: &str,
    texto: &str,
) -> Resultado<Classificacao> {
    use eng_sistema::ia::Esquema;
    let sistema = "Você classifica respostas de e-mail a uma prospecção comercial de um engenheiro. Responda só o JSON.";
    let usuario = format!(
        "RESPOSTA RECEBIDA\nAssunto: {assunto}\n{texto}\n\nTAREFA: classifique em uma destas classes (escreva exatamente): \
         interessado (quer saber mais, pede proposta, valor, ligação ou visita), retornar (pede contato mais tarde), \
         sem_interesse (não quer ou já tem fornecedor), sair (pede para não receber mais), auto_resposta (resposta automática), \
         outro (outro assunto)."
    );
    let g = ia
        .gerar(
            cfg,
            sistema,
            &usuario,
            &Esquema::Objeto(vec![("classe", Esquema::Texto)]),
            30,
        )
        .await?;
    let c = g.json["classe"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_lowercase()
        .replace(' ', "_");
    Classificacao::de_texto(&c)
}

/// Uma resposta recebida.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Resposta {
    /// Identificador no banco.
    pub id: i64,
    /// Remetente.
    pub de: String,
    /// Nome do remetente.
    pub nome_de: Option<String>,
    /// Assunto.
    pub assunto: Option<String>,
    /// Texto, sem a citação do e-mail original.
    pub texto: Option<String>,
    /// Quando chegou.
    pub recebido_em: Option<NaiveDateTime>,
    /// E-mail enviado (id).
    pub envio_id: Option<i64>,
    /// Lead (id).
    pub lead_id: Option<i64>,
    /// Nome do lead (para mostrar).
    pub lead_nome: Option<String>,
    /// Como o Eng entendeu a resposta.
    #[ts(as = "Classificacao")]
    pub classificacao: String,
    /// Quem classificou: `regra`, `ia` ou `engenheiro`
    pub classificado_por: String,
    /// Pendente (espera o engenheiro), ignorado ou confirmado.
    #[ts(type = "\"pendente\" | \"ignorado\" | \"confirmado\"")]
    pub estado: String,
    /// Tarefa da agenda (id).
    pub tarefa_id: Option<i64>,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
}

/// As respostas, as pendentes primeiro.
pub async fn respostas(db: &Db, estado: Option<String>) -> Resultado<Vec<Resposta>> {
    Recebidos::listar(db, db::opcional(&estado)).await
}

/// Aplica a classificação ao lead (descarta, bloqueia, cria retorno…).
pub(super) async fn aplicar(db: &Db, id: i64, c: Classificacao) -> Resultado<()> {
    let (lead, texto) = Recebidos::lead_e_texto(db, id).await?;
    let Some(l) = lead else { return Ok(()) };
    let resultado = match c {
        Classificacao::Interessado => "interessado",
        Classificacao::Retornar => "retornar",
        Classificacao::SemInteresse => "sem_interesse",
        Classificacao::Sair => "nao_contatar",
        Classificacao::AutoResposta | Classificacao::Outro => return Ok(()),
    };
    let lead_atual = campanha::lead_buscar(db, l).await?;
    if matches!(lead_atual.etapa.as_str(), "descartado" | "convertido") {
        return Ok(());
    }
    campanha::lead_registrar_contato(
        db,
        l,
        DadosContatoLead {
            canal: Some(Canal::Email),
            resultado: Some(resultado.into()),
            descricao: texto.map(|t| resumo(&t)),
            retornar_em: None,
        },
    )
    .await?;
    Ok(())
}

/// O engenheiro confirma (ou corrige) a classificação de uma resposta.
pub async fn confirmar(db: &Db, id: i64, c: Classificacao) -> Resultado<()> {
    let (estado, tarefa) = Recebidos::estado_e_tarefa(db, id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Resposta".into()))?;
    if estado != "pendente" {
        return Err(Erro::Regra("Esta resposta já foi tratada".into()));
    }
    let estado = if c == Classificacao::AutoResposta {
        "ignorado"
    } else {
        "confirmado"
    };
    Recebidos::confirmar(db, id, c.as_str(), estado).await?;
    aplicar(db, id, c).await?;
    // sem interesse/sair/automática: não há o que responder
    if matches!(
        c,
        Classificacao::SemInteresse | Classificacao::Sair | Classificacao::AutoResposta
    ) {
        if let Some(t) = tarefa {
            let _ = eng_base::agenda::concluir(
                db,
                t,
                Some(format!("Resposta: {}", c.rotulo().to_lowercase())),
            )
            .await;
        }
    }
    Ok(())
}
