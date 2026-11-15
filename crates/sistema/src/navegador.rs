//! Navegador sem janela (Edge ou Chrome) controlado pelo protocolo DevTools (CDP).
//! Usado para ler sites que dependem de JavaScript. Sem navegador instalado,
//! a pesquisa cai para um download simples do HTML (ver [`baixar_html`]).

use eng_plataforma::erro::{Erro, Resultado};
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::process::{Child, Command};
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio_tungstenite::tungstenite::Message;
use ts_rs::TS;

/// Identificação de navegador comum, para os sites responderem como a uma pessoa.
pub const AGENTE: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36 Edg/140.0.0.0";

/// Uma página lida pelo navegador.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct Pagina {
    /// Endereço final (depois dos redirecionamentos)
    pub url: String,
    /// Título da página.
    pub titulo: String,
    /// Texto visível da página.
    pub texto: String,
    /// (texto do link, endereço absoluto)
    pub links: Vec<(String, String)>,
}

type Pendentes = Arc<Mutex<HashMap<u64, oneshot::Sender<Value>>>>;

/// Chromium sem janela (pesquisa dos leads), falando pelo protocolo DevTools.
pub struct Navegador {
    processo: Child,
    envio: mpsc::UnboundedSender<Message>,
    pendentes: Pendentes,
    eventos: broadcast::Sender<Value>,
    proximo: AtomicU64,
}

/// Procura Edge/Chrome. Ordem: configurado, `ENG_NAVEGADOR`, locais padrão.
pub fn localizar(configurado: Option<&str>) -> Option<PathBuf> {
    if let Some(c) = configurado.filter(|s| !s.trim().is_empty()) {
        let p = PathBuf::from(c.trim());
        if p.is_file() {
            return Some(p);
        }
    }
    if let Some(p) = std::env::var_os("ENG_NAVEGADOR") {
        return Some(PathBuf::from(p));
    }
    let mut candidatos: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for var in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] {
            if let Some(base) = std::env::var_os(var) {
                let b = PathBuf::from(base);
                candidatos.push(b.join(r"Microsoft\Edge\Application\msedge.exe"));
                candidatos.push(b.join(r"Google\Chrome\Application\chrome.exe"));
            }
        }
    } else {
        for c in [
            "/usr/bin/microsoft-edge",
            "/usr/bin/google-chrome",
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
        ] {
            candidatos.push(PathBuf::from(c));
        }
    }
    candidatos.into_iter().find(|p| p.is_file())
}

/// Abre o Edge/Chrome COM janela no perfil dado e nos endereços dados, sem esperar. É para você
/// entrar numa conta (as redes sociais do escritório): o navegador sem janela do Eng usa o mesmo
/// perfil depois. Feche a janela quando terminar.
pub fn abrir_janela(exe: &Path, perfil: &Path, urls: &[&str]) -> Resultado<()> {
    std::fs::create_dir_all(perfil)?;
    let mut c = std::process::Command::new(exe);
    c.args([
        "--no-first-run",
        "--no-default-browser-check",
        "--new-window",
    ])
    .arg(format!("--user-data-dir={}", perfil.display()))
    .args(urls)
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());
    let mut filho = c
        .spawn()
        .map_err(|e| Erro::Regra(format!("Não consegui abrir o navegador: {e}")))?;
    // ninguém espera a janela: esta linha só recolhe o processo quando você fechar
    std::thread::spawn(move || {
        let _ = filho.wait();
    });
    Ok(())
}

impl Navegador {
    /// Abre o Chromium com o perfil dado.
    pub async fn abrir(exe: &Path, perfil: &Path) -> Resultado<Navegador> {
        Self::abrir_com_janela(exe, perfil, false).await
    }

    /// Abre o navegador; `visivel` mostra a janela (a pesquisa acontece na frente do usuário, que
    /// pode resolver uma verificação do buscador). Se o perfil estiver preso por um navegador que
    /// ficou aberto (o Eng fechado à força deixa o Edge sem janela rodando), usa um perfil reserva
    /// em vez de ficar sem navegador.
    pub async fn abrir_com_janela(
        exe: &Path,
        perfil: &Path,
        visivel: bool,
    ) -> Resultado<Navegador> {
        match Self::abrir_no_perfil(exe, perfil, visivel).await {
            Err(Erro::Regra(m)) if m == PERFIL_OCUPADO => {
                tracing::warn!("perfil do navegador em uso por outro processo; usando o reserva");
                Self::abrir_no_perfil(exe, &perfil_reserva(perfil), visivel).await
            }
            r => r,
        }
    }

    async fn abrir_no_perfil(exe: &Path, perfil: &Path, visivel: bool) -> Resultado<Navegador> {
        std::fs::create_dir_all(perfil)?;
        let porta_arq = perfil.join("DevToolsActivePort");
        let _ = std::fs::remove_file(&porta_arq);
        let mut c = comando(exe, perfil, visivel);
        let mut processo = c
            .spawn()
            .map_err(|e| Erro::Regra(format!("Não consegui abrir o navegador: {e}")))?;
        #[cfg(windows)]
        amarrar_ao_eng(&processo);
        let ws = endereco_devtools(&mut processo, &porta_arq).await?;
        let (socket, _) = tokio_tungstenite::connect_async(&ws)
            .await
            .map_err(|e| Erro::Regra(format!("Conexão com o navegador: {e}")))?;
        let (mut escrita, mut leitura) = socket.split();
        let (envio, mut fila) = mpsc::unbounded_channel::<Message>();
        tokio::spawn(async move {
            while let Some(m) = fila.recv().await {
                if escrita.send(m).await.is_err() {
                    break;
                }
            }
        });
        let pendentes: Pendentes = Arc::new(Mutex::new(HashMap::new()));
        let (eventos, _) = broadcast::channel(256);
        {
            let pendentes = pendentes.clone();
            let eventos = eventos.clone();
            tokio::spawn(async move {
                while let Some(Ok(m)) = leitura.next().await {
                    let Message::Text(t) = m else { continue };
                    let Ok(v) = serde_json::from_str::<Value>(&t) else {
                        continue;
                    };
                    if let Some(id) = v.get("id").and_then(Value::as_u64) {
                        if let Some(tx) = pendentes.lock().ok().and_then(|mut p| p.remove(&id)) {
                            let _ = tx.send(v);
                        }
                    } else {
                        let _ = eventos.send(v);
                    }
                }
            });
        }
        Ok(Navegador {
            processo,
            envio,
            pendentes,
            eventos,
            proximo: AtomicU64::new(1),
        })
    }

    async fn enviar(&self, metodo: &str, params: Value, sessao: Option<&str>) -> Resultado<Value> {
        let id = self.proximo.fetch_add(1, Ordering::SeqCst);
        let mut msg = json!({ "id": id, "method": metodo, "params": params });
        if let Some(s) = sessao {
            msg["sessionId"] = json!(s);
        }
        let (tx, rx) = oneshot::channel();
        if let Ok(mut p) = self.pendentes.lock() {
            p.insert(id, tx);
        }
        self.envio
            .send(Message::Text(msg.to_string()))
            .map_err(|_| Erro::Regra("O navegador foi fechado".into()))?;
        let r = tokio::time::timeout(Duration::from_secs(30), rx)
            .await
            .map_err(|_| Erro::Regra(format!("O navegador não respondeu ({metodo})")))?
            .map_err(|_| Erro::Regra("O navegador foi fechado".into()))?;
        if let Some(e) = r.get("error") {
            return Err(Erro::Regra(format!(
                "Navegador: {}",
                e["message"].as_str().unwrap_or("erro")
            )));
        }
        Ok(r["result"].clone())
    }

    /// O processo ainda está vivo?
    pub fn vivo(&mut self) -> bool {
        matches!(self.processo.try_wait(), Ok(None))
    }

    /// Abre `url` numa aba nova, espera carregar e executa `script` (que deve devolver um valor JSON).
    pub async fn avaliar(&self, url: &str, script: &str) -> Resultado<Value> {
        let alvo = self
            .enviar("Target.createTarget", json!({ "url": "about:blank" }), None)
            .await?;
        let alvo = alvo["targetId"].as_str().unwrap_or_default().to_string();
        let r = self.avaliar_em(&alvo, url, script).await;
        let _ = self
            .enviar("Target.closeTarget", json!({ "targetId": alvo }), None)
            .await;
        r
    }

    /// Como `avaliar`, mas se o resultado não estiver `pronto` (o buscador pediu verificação),
    /// deixa a aba aberta e repete o script a cada 3 s por até `espera` — com a janela visível, o
    /// usuário resolve a verificação e a pesquisa segue.
    pub async fn avaliar_com_espera(
        &self,
        url: &str,
        script: &str,
        pronto: fn(&Value) -> bool,
        espera: Duration,
    ) -> Resultado<Value> {
        let alvo = self
            .enviar("Target.createTarget", json!({ "url": "about:blank" }), None)
            .await?;
        let alvo = alvo["targetId"].as_str().unwrap_or_default().to_string();
        let r = async {
            let sessao = self.navegar_em(&alvo, url).await?;
            let mut v = self.executar(&sessao, script).await?;
            let limite = Instant::now() + espera;
            while !pronto(&v) && Instant::now() < limite {
                tokio::time::sleep(Duration::from_secs(3)).await;
                v = self.executar(&sessao, script).await?;
            }
            Ok(v)
        }
        .await;
        let _ = self
            .enviar("Target.closeTarget", json!({ "targetId": alvo }), None)
            .await;
        r
    }

    async fn avaliar_em(&self, alvo: &str, url: &str, script: &str) -> Resultado<Value> {
        let sessao = self.navegar_em(alvo, url).await?;
        self.executar(&sessao, script).await
    }

    /// Liga-se à aba, abre `url` e espera carregar; devolve a sessão da aba.
    async fn navegar_em(&self, alvo: &str, url: &str) -> Resultado<String> {
        let s = self
            .enviar(
                "Target.attachToTarget",
                json!({ "targetId": alvo, "flatten": true }),
                None,
            )
            .await?;
        let id = s["sessionId"].as_str().unwrap_or_default().to_string();
        let sessao = Some(id.as_str());
        self.enviar("Page.enable", json!({}), sessao).await?;
        let mut eventos = self.eventos.subscribe();
        let nav = self
            .enviar("Page.navigate", json!({ "url": url }), sessao)
            .await?;
        if let Some(e) = nav.get("errorText").and_then(Value::as_str) {
            if !e.is_empty() {
                return Err(Erro::Regra(format!("Página não abriu: {e}")));
            }
        }
        // espera o evento de carregamento desta aba (ou desiste em 20 s e lê o que houver)
        let limite = Instant::now() + Duration::from_secs(20);
        loop {
            let resto = limite.saturating_duration_since(Instant::now());
            match tokio::time::timeout(resto, eventos.recv()).await {
                Ok(Ok(ev)) => {
                    if ev["method"] == "Page.loadEventFired" && ev["sessionId"].as_str() == sessao {
                        break;
                    }
                }
                Ok(Err(broadcast::error::RecvError::Lagged(_))) => continue,
                _ => break,
            }
        }
        tokio::time::sleep(Duration::from_millis(1200)).await;
        Ok(id)
    }

    /// Executa `script` na aba da sessão e devolve o valor JSON.
    async fn executar(&self, sessao: &str, script: &str) -> Resultado<Value> {
        let r = self
            .enviar(
                "Runtime.evaluate",
                json!({ "expression": script, "returnByValue": true, "awaitPromise": true }),
                Some(sessao),
            )
            .await?;
        if let Some(e) = r.get("exceptionDetails") {
            return Err(Erro::Regra(format!("Script na página falhou: {e}")));
        }
        Ok(r["result"]["value"].clone())
    }

    /// Abre a página e devolve o texto dela.
    pub async fn pagina(&self, url: &str) -> Resultado<Pagina> {
        let v = self.avaliar(url, SCRIPT_PAGINA).await?;
        Ok(Pagina {
            url: v["url"].as_str().unwrap_or(url).to_string(),
            titulo: v["titulo"].as_str().unwrap_or("").to_string(),
            texto: limpar_texto(v["texto"].as_str().unwrap_or("")),
            links: v["links"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|l| {
                            Some((l[0].as_str()?.to_string(), l[1].as_str()?.to_string()))
                        })
                        .collect()
                })
                .unwrap_or_default(),
        })
    }

    /// Fecha o navegador.
    pub async fn fechar(mut self) {
        let _ = self.enviar("Browser.close", json!({}), None).await;
        let _ = tokio::time::timeout(Duration::from_secs(5), self.processo.wait()).await;
        let _ = self.processo.kill().await;
    }
}

const SCRIPT_PAGINA: &str = r#"(() => {
  const links = [...document.querySelectorAll('a[href]')].slice(0, 500)
    .map(a => [(a.innerText || a.getAttribute('aria-label') || '').trim().slice(0, 100), a.href]);
  return { url: location.href, titulo: document.title || '',
           texto: (document.body ? document.body.innerText : '').slice(0, 60000), links };
})()"#;

/// Junta espaços e linhas em branco repetidas.
pub fn limpar_texto(t: &str) -> String {
    let mut saida = String::with_capacity(t.len());
    let mut vazias = 0;
    for linha in t.lines() {
        let l: String = linha.split_whitespace().collect::<Vec<_>>().join(" ");
        if l.is_empty() {
            vazias += 1;
            if vazias == 1 && !saida.is_empty() {
                saida.push('\n');
            }
            continue;
        }
        vazias = 0;
        saida.push_str(&l);
        saida.push('\n');
    }
    saida.trim().to_string()
}

// ===================================================================== sem navegador

/// Baixa a página e extrai título, texto e links do HTML (sem executar JavaScript).
pub async fn baixar_html(http: &reqwest::Client, url: &str) -> Resultado<(Pagina, String)> {
    let r = http
        .get(url)
        .header("Accept-Language", "pt-BR,pt;q=0.9")
        .send()
        .await
        .map_err(|e| Erro::Regra(format!("Página não abriu: {}", e.without_url())))?;
    if !r.status().is_success() {
        return Err(Erro::Regra(format!("Página respondeu {}", r.status())));
    }
    let tipo = r
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_lowercase();
    if !tipo.is_empty() && !tipo.contains("html") && !tipo.contains("text") {
        return Err(Erro::Regra("Não é uma página de texto".into()));
    }
    let final_url = r.url().to_string();
    let bytes = r
        .bytes()
        .await
        .map_err(|e| Erro::Regra(format!("Página não abriu: {}", e.without_url())))?;
    let html = String::from_utf8_lossy(&bytes[..bytes.len().min(3_000_000)]).into_owned();
    Ok((html_para_pagina(&final_url, &html), html))
}

/// Texto da página a partir do HTML (sem scripts nem estilos)
pub fn html_para_pagina(url: &str, html: &str) -> Pagina {
    let base = reqwest::Url::parse(url).ok();
    let sem_lixo = remover_blocos(html, &["script", "style", "noscript", "svg", "template"]);
    let titulo = entre_tags(&sem_lixo, "title")
        .map(|t| entidades(&t).trim().to_string())
        .unwrap_or_default();
    let mut links = Vec::new();
    let baixo = sem_lixo.to_lowercase();
    let mut pos = 0;
    while let Some(i) = baixo[pos..].find("<a") {
        let ini = pos + i;
        let Some(fim_tag) = baixo[ini..].find('>').map(|f| ini + f) else {
            break;
        };
        let tag = &sem_lixo[ini..fim_tag];
        let fecha = baixo[fim_tag..]
            .find("</a")
            .map(|f| fim_tag + f)
            .unwrap_or(fim_tag + 1);
        if let Some(href) = atributo(tag, "href") {
            let texto = tirar_tags(&sem_lixo[(fim_tag + 1).min(fecha)..fecha]);
            let abs = match &base {
                Some(b) => b.join(&href).map(|u| u.to_string()).unwrap_or(href),
                None => href,
            };
            links.push((texto.chars().take(100).collect(), abs));
        }
        pos = fim_tag;
        if links.len() >= 500 {
            break;
        }
    }
    // quebra de linha nos blocos para o texto ficar legível
    let mut com_quebras = sem_lixo.clone();
    for t in [
        "</p>",
        "<br",
        "</div>",
        "</li>",
        "</h1>",
        "</h2>",
        "</h3>",
        "</tr>",
        "</section>",
    ] {
        com_quebras = substituir_sem_caso(&com_quebras, t, &format!("\n{t}"));
    }
    let corpo = entre_tags(&com_quebras, "body").unwrap_or(com_quebras);
    Pagina {
        url: url.to_string(),
        titulo,
        texto: limpar_texto(&tirar_tags(&corpo)),
        links,
    }
}

fn substituir_sem_caso(s: &str, de: &str, para: &str) -> String {
    let baixo = s.to_lowercase();
    if baixo.len() != s.len() {
        return s.replace(de, para);
    }
    let mut out = String::with_capacity(s.len());
    let mut pos = 0;
    while let Some(i) = baixo[pos..].find(de) {
        out.push_str(&s[pos..pos + i]);
        out.push_str(para.trim_end_matches(de));
        out.push_str(&s[pos + i..pos + i + de.len()]);
        pos += i + de.len();
    }
    out.push_str(&s[pos..]);
    out
}

fn remover_blocos(html: &str, tags: &[&str]) -> String {
    let mut s = html.to_string();
    for t in tags {
        loop {
            let baixo = s.to_lowercase();
            if baixo.len() != s.len() {
                break;
            }
            let Some(i) = baixo.find(&format!("<{t}")) else {
                break;
            };
            let fim = baixo[i..]
                .find(&format!("</{t}>"))
                .map(|f| i + f + t.len() + 3)
                .unwrap_or(s.len());
            s.replace_range(i..fim, " ");
        }
    }
    s
}

fn entre_tags(html: &str, tag: &str) -> Option<String> {
    let baixo = html.to_lowercase();
    if baixo.len() != html.len() {
        return None;
    }
    let i = baixo.find(&format!("<{tag}"))?;
    let ini = i + baixo[i..].find('>')? + 1;
    let fim = baixo[ini..]
        .find(&format!("</{tag}"))
        .map(|f| ini + f)
        .unwrap_or(html.len());
    Some(html[ini..fim].to_string())
}

fn atributo(tag: &str, nome: &str) -> Option<String> {
    let baixo = tag.to_lowercase();
    let mut pos = 0;
    while let Some(i) = baixo[pos..].find(nome) {
        let ini = pos + i;
        let antes = baixo[..ini].chars().last().unwrap_or(' ');
        let depois = baixo[ini + nome.len()..].trim_start();
        if antes.is_whitespace() && depois.starts_with('=') {
            let resto = tag[ini + nome.len()..].trim_start()[1..].trim_start();
            let valor = if let Some(r) = resto.strip_prefix('"') {
                r.split('"').next()
            } else if let Some(r) = resto.strip_prefix('\'') {
                r.split('\'').next()
            } else {
                resto.split(|c: char| c.is_whitespace() || c == '>').next()
            };
            return valor.map(entidades);
        }
        pos = ini + nome.len();
    }
    None
}

fn tirar_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut dentro = false;
    for c in s.chars() {
        match c {
            '<' => dentro = true,
            '>' if dentro => {
                dentro = false;
                out.push(' ');
            }
            _ if !dentro => out.push(c),
            _ => {}
        }
    }
    entidades(&out)
}

/// Troca as entidades HTML pelos caracteres.
pub fn entidades(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut resto = s;
    while let Some(i) = resto.find('&') {
        out.push_str(&resto[..i]);
        let depois = &resto[i..];
        let Some(fim) = depois[..depois.len().min(10)].find(';') else {
            out.push('&');
            resto = &depois[1..];
            continue;
        };
        let nome = &depois[1..fim];
        let c = match nome {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" | "#39" => Some('\''),
            "nbsp" => Some(' '),
            "ccedil" => Some('ç'),
            "atilde" => Some('ã'),
            "otilde" => Some('õ'),
            "aacute" => Some('á'),
            "eacute" => Some('é'),
            "iacute" => Some('í'),
            "oacute" => Some('ó'),
            "uacute" => Some('ú'),
            "acirc" => Some('â'),
            "ecirc" => Some('ê'),
            "ocirc" => Some('ô'),
            "agrave" => Some('à'),
            n if n.starts_with("#x") => u32::from_str_radix(&n[2..], 16)
                .ok()
                .and_then(char::from_u32),
            n if n.starts_with('#') => n[1..].parse().ok().and_then(char::from_u32),
            _ => None,
        };
        match c {
            Some(c) => {
                out.push(c);
                resto = &depois[fim + 1..];
            }
            None => {
                out.push('&');
                resto = &depois[1..];
            }
        }
    }
    out.push_str(resto);
    out
}

/// No Windows, põe o navegador num Job Object que morre junto com o Eng: se o Eng for fechado à
/// força (ou cair), o Windows fecha o navegador sem janela também, e o perfil não fica preso.
#[cfg(windows)]
fn amarrar_ao_eng(processo: &Child) {
    use std::sync::OnceLock;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    // um Job para o Eng todo; o identificador fica aberto até o Eng terminar
    static JOB: OnceLock<usize> = OnceLock::new();
    let job = *JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return 0;
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const std::ffi::c_void,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        job as usize
    });
    if job == 0 {
        return;
    }
    if let Some(h) = processo.raw_handle() {
        unsafe {
            AssignProcessToJobObject(job as _, h as _);
        }
    }
}

/// Código de saída do Chrome/Edge quando outro processo está usando o perfil.
const PERFIL_EM_USO: i32 = 21;
const PERFIL_OCUPADO: &str = "O perfil do navegador está em uso por outro processo";

/// O perfil reserva, ao lado do principal ("navegador" → "navegador-reserva").
fn perfil_reserva(perfil: &Path) -> PathBuf {
    let nome = perfil
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "navegador".into());
    perfil.with_file_name(format!("{nome}-reserva"))
}

/// O Chrome (sem janela, ou com ela quando `visivel`), com perfil próprio e a porta de depuração
/// escolhida por ele.
fn comando(exe: &Path, perfil: &Path, visivel: bool) -> Command {
    let mut c = Command::new(exe);
    if !visivel {
        // sem janela e sem imagens (mais leve); com janela, as imagens ficam para a verificação
        c.args(["--headless=new", "--blink-settings=imagesEnabled=false"]);
    }
    c.args([
        "--remote-debugging-port=0",
        // o Chromium de teste liga experiências que travam redirecionamentos por JavaScript (o
        // Google); Edge e Chrome oficiais não, mas a opção não custa nada
        "--disable-field-trial-config",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-extensions",
        "--disable-gpu",
        "--mute-audio",
        "--disable-sync",
        "--disable-background-networking",
        "--disable-dev-shm-usage",
        "--no-sandbox",
        "--window-size=1280,900",
        &format!("--user-agent={AGENTE}"),
    ])
    .arg(format!("--user-data-dir={}", perfil.display()))
    .arg("about:blank")
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .kill_on_drop(true);
    #[cfg(windows)]
    {
        c.creation_flags(0x0800_0000);
    }
    c
}

/// Espera o Chrome anotar a porta de depuração no perfil e devolve o endereço do WebSocket.
async fn endereco_devtools(processo: &mut Child, porta_arq: &Path) -> Resultado<String> {
    let inicio = Instant::now();
    loop {
        if let Ok(txt) = std::fs::read_to_string(porta_arq) {
            let mut l = txt.lines();
            if let (Some(porta), Some(caminho)) = (l.next(), l.next()) {
                return Ok(format!("ws://127.0.0.1:{}{}", porta.trim(), caminho.trim()));
            }
        }
        if let Ok(Some(st)) = processo.try_wait() {
            if st.code() == Some(PERFIL_EM_USO) {
                return Err(Erro::Regra(PERFIL_OCUPADO.into()));
            }
            return Err(Erro::Regra(format!("O navegador fechou ao abrir ({st})")));
        }
        if inicio.elapsed() > Duration::from_secs(25) {
            let _ = processo.kill().await;
            return Err(Erro::Regra("O navegador não respondeu".into()));
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn perfil_reserva_ao_lado() {
        assert_eq!(
            perfil_reserva(Path::new("/dados/navegador")),
            Path::new("/dados/navegador-reserva")
        );
    }

    #[test]
    fn extrai_pagina_do_html() {
        let html = r#"<html><head><title>Alfa &amp; Cia</title><style>.x{}</style></head>
<body><script>var a = "<a href='x'>";</script><h1>Construtora Alfa</h1><p>Obras residenciais em BH.</p>
<a href="/sobre">Quem somos</a> <a class="z" href='https://wa.me/5531988887777'>WhatsApp</a></body></html>"#;
        let p = html_para_pagina("https://alfa.com.br/", html);
        assert_eq!(p.titulo, "Alfa & Cia");
        assert!(p.texto.contains("Construtora Alfa"));
        assert!(p.texto.contains("Obras residenciais em BH."));
        assert!(!p.texto.contains("var a"));
        assert_eq!(
            p.links[0],
            ("Quem somos".into(), "https://alfa.com.br/sobre".into())
        );
        assert_eq!(p.links[1].1, "https://wa.me/5531988887777");
    }

    #[test]
    fn entidades_numericas() {
        assert_eq!(entidades("S&#227;o &#x50;aulo &copy;"), "São Paulo &copy;");
    }
}

#[cfg(test)]
mod testes_navegador {
    use super::*;

    /// Com `ENG_NAVEGADOR` (Chrome/Edge) e `ENG_TESTE_URL` (página com JavaScript).
    #[tokio::test]
    async fn le_pagina_com_javascript() {
        let (Some(exe), Ok(url)) = (
            std::env::var_os("ENG_NAVEGADOR"),
            std::env::var("ENG_TESTE_URL"),
        ) else {
            return;
        };
        let perfil = std::env::temp_dir().join("eng-teste-navegador");
        let n = Navegador::abrir(Path::new(&exe), &perfil).await.unwrap();
        let p = n.pagina(&url).await.unwrap();
        println!("{p:?}");
        assert!(p.texto.contains("gerado por JavaScript"));
        assert!(p.links.iter().any(|(t, _)| t == "Quem somos"));
        let p2 = n.pagina(&url).await.unwrap();
        assert_eq!(p2.titulo, p.titulo);
        n.fechar().await;
    }
}
