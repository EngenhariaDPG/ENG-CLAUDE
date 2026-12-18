//! Coleta das notícias: Google Notícias (pelas buscas) e os feeds RSS/Atom cadastrados.

use super::*;

/// Um item de um feed RSS ou Atom.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemFeed {
    /// Título.
    pub titulo: String,
    /// Endereço.
    pub url: String,
    /// Resumo (sem HTML)
    pub resumo: String,
    /// Veículo.
    pub veiculo: Option<String>,
    /// Data de publicação.
    pub publicada: Option<NaiveDateTime>,
}

/// Texto sem as marcas de HTML (as descrições do RSS vêm com HTML escapado).
pub fn sem_html(s: &str) -> String {
    let s = eng_sistema::navegador::entidades(s);
    let mut out = String::with_capacity(s.len());
    let mut dentro = false;
    for c in s.chars() {
        match c {
            '<' => dentro = true,
            '>' => {
                dentro = false;
                out.push(' ');
            }
            c if !dentro => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn data_feed(s: &str) -> Option<NaiveDateTime> {
    let s = s.trim();
    DateTime::parse_from_rfc2822(s)
        .or_else(|_| DateTime::parse_from_rfc3339(s))
        .ok()
        .map(|d| d.with_timezone(&chrono::Local).naive_local())
}

/// Lê um feed RSS 2.0 ou Atom.
pub fn ler_feed(xml: &str) -> Vec<ItemFeed> {
    use quick_xml::events::Event;
    use quick_xml::Reader;
    let mut r = Reader::from_str(xml);
    // sem trim: "A &amp; B" chega em pedaços e o espaço entre eles importa
    r.config_mut().trim_text(false);
    let mut itens = Vec::new();
    let mut atual: Option<ItemFeed> = None;
    let mut campo = String::new();
    let mut buf = String::new();
    loop {
        match r.read_event() {
            Ok(Event::Start(e)) => {
                let nome = AsRef::<str>::as_ref(&e.local_name()).to_string();
                if nome == "item" || nome == "entry" {
                    atual = Some(ItemFeed::default());
                } else if atual.is_some() {
                    if nome == "link" {
                        // Atom: <link href="…"/> pode vir como Start também
                        if let Some(h) = href(&e) {
                            if let Some(a) = atual.as_mut() {
                                if a.url.is_empty() {
                                    a.url = h;
                                }
                            }
                        }
                    }
                    campo = nome;
                    buf.clear();
                }
            }
            Ok(Event::Empty(e)) => {
                if let Some(a) = atual.as_mut() {
                    if AsRef::<str>::as_ref(&e.local_name()) == "link" && a.url.is_empty() {
                        if let Some(h) = href(&e) {
                            a.url = h;
                        }
                    }
                }
            }
            Ok(Event::Text(t)) => {
                if atual.is_some() && !campo.is_empty() {
                    buf.push_str(&t);
                }
            }
            Ok(Event::GeneralRef(r)) => {
                if atual.is_some() && !campo.is_empty() {
                    entidade(&r, &mut buf);
                }
            }
            Ok(Event::CData(t)) => {
                if atual.is_some() && !campo.is_empty() {
                    buf.push_str(&t);
                }
            }
            Ok(Event::End(e)) => {
                let nome = AsRef::<str>::as_ref(&e.local_name()).to_string();
                if nome == "item" || nome == "entry" {
                    if let Some(a) = atual.take() {
                        if !a.titulo.is_empty() && a.url.starts_with("http") {
                            itens.push(a);
                        }
                    }
                } else if let Some(a) = atual.as_mut() {
                    if nome == campo {
                        let v = buf.trim().to_string();
                        guardar_campo(a, &nome, &v);
                        campo.clear();
                        buf.clear();
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    tirar_veiculo_do_titulo(&mut itens);
    itens
}

/// O endereço do atributo `href` (link do Atom).
fn href(e: &quick_xml::events::BytesStart<'_>) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|x| AsRef::<str>::as_ref(&x.key) == "href")
        .map(|h| h.value.to_string())
}

/// Entidade no meio do texto (`&amp;`, `&#233;`…).
fn entidade(r: &quick_xml::events::BytesRef<'_>, buf: &mut String) {
    match r.resolve_char_ref() {
        Ok(Some(c)) => buf.push(c),
        _ => buf.push_str(match &*r.xml10_content() {
            "amp" => "&",
            "lt" => "<",
            "gt" => ">",
            "quot" => "\"",
            "apos" => "'",
            "nbsp" => " ",
            _ => "",
        }),
    }
}

/// Guarda o texto de um campo do item (título, link, resumo, data, veículo).
fn guardar_campo(a: &mut ItemFeed, nome: &str, v: &str) {
    let v = v.to_string();
    match nome {
        "title" => a.titulo = sem_html(&v),
        "link" if !v.is_empty() => a.url = v,
        "description" | "summary" | "content" if a.resumo.is_empty() => {
            a.resumo = sem_html(&v).chars().take(1200).collect()
        }
        "pubDate" | "published" | "updated" if a.publicada.is_none() => a.publicada = data_feed(&v),
        "source" => a.veiculo = Some(sem_html(&v)).filter(|s| !s.is_empty()),
        _ => {}
    }
}

/// O Google Notícias põe " - Veículo" no fim do título.
fn tirar_veiculo_do_titulo(itens: &mut [ItemFeed]) {
    for a in itens.iter_mut() {
        if let Some(v) = a.veiculo.clone() {
            let fim = format!(" - {v}");
            if a.titulo.ends_with(&fim) {
                a.titulo.truncate(a.titulo.len() - fim.len());
            }
        }
    }
}

pub(super) fn cliente_http() -> Resultado<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent(eng_sistema::navegador::AGENTE)
        .build()
        .map_err(|e| Erro::Io(e.to_string()))
}

/// Baixa as notícias de todas as buscas e guarda as novas (dos últimos 45 dias).
pub async fn coletar(db: &Db, r: &mut Resumo) -> Resultado<()> {
    let http = cliente_http()?;
    let lista = buscas(db).await?;
    r.buscas = lista.len();
    let limite = eng_sistema::db::agora() - Duration::days(45);
    let mut sem_rede = 0;
    for b in lista {
        // três falhas de conexão seguidas: sem internet agora, tenta na próxima rodada
        if sem_rede >= 3 {
            r.erros
                .push("Sem conexão com a internet: as notícias ficam para a próxima rodada".into());
            break;
        }
        let url = b.rss.clone().unwrap_or_else(|| url_busca(&b.texto));
        let xml = match http.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => {
                sem_rede = 0;
                resp.text().await.unwrap_or_default()
            }
            Ok(resp) => {
                sem_rede = 0;
                r.erros.push(format!("{}: HTTP {}", b.texto, resp.status()));
                continue;
            }
            Err(e) => {
                sem_rede += 1;
                r.erros.push(format!("{}: {e}", b.texto));
                continue;
            }
        };
        for it in ler_feed(&xml).into_iter().take(30) {
            if it.publicada.is_some_and(|p| p < limite) {
                continue;
            }
            r.noticias_novas +=
                guardar(db, &it, &format!("{} ({})", b.texto, b.motivo)).await? as usize;
        }
        // não martelar o servidor de notícias
        tokio::time::sleep(std::time::Duration::from_millis(700)).await;
    }
    Ok(())
}

/// [F26-R06] Baixa as notícias das primeiras buscas do radar, sem guardar (o relatório de funcionamento). Devolve,
/// por busca, quantas notícias o feed trouxe ou o erro.
pub async fn sondar(db: &Db, quantas: usize) -> Resultado<Vec<(String, std::result::Result<usize, String>)>> {
    let http = cliente_http()?;
    let mut saida = Vec::new();
    for b in buscas(db).await?.into_iter().take(quantas) {
        let url = b.rss.clone().unwrap_or_else(|| url_busca(&b.texto));
        let r = match http.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => {
                Ok(ler_feed(&resp.text().await.unwrap_or_default()).len())
            }
            Ok(resp) => Err(format!("respondeu {}", resp.status())),
            Err(e) => Err(e.without_url().to_string()),
        };
        saida.push((b.texto, r));
    }
    Ok(saida)
}

/// Guarda a notícia (a mesma URL ou o mesmo título no mesmo dia não entram duas vezes).
pub async fn guardar(db: &Db, it: &ItemFeed, origem: &str) -> Resultado<bool> {
    if Noticias::repetida(db, &it.titulo).await? {
        return Ok(false);
    }
    Noticias::inserir(db, it, origem).await
}
