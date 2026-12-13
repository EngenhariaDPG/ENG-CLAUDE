//! O pesquisador: busca na web, lê as páginas do site (com ou sem navegador) e junta os contatos.

use super::*;

/// Pesquisa na internet: busca, sites e redes sociais, com o navegador quando precisa.
pub struct Pesquisador {
    pub(super) cfg: ConfigCampanhas,
    http: reqwest::Client,
    navegador: Option<Navegador>,
    /// Não tentar abrir o navegador de novo depois de uma falha.
    sem_navegador: bool,
    ultimo_acesso: HashMap<String, Instant>,
    robots: HashMap<String, Robots>,
    busca_bloqueada_ate: Option<Instant>,
    google_bloqueado_ate: Option<Instant>,
    ultima_verificacao: Option<chrono::NaiveDateTime>,
}

const SCRIPT_BUSCA: &str = r#"(() => {
  const out = [];
  document.querySelectorAll('.result, li.b_algo').forEach(r => {
    const a = r.querySelector('a.result__a, h2 a');
    if (!a) return;
    const s = r.querySelector('.result__snippet, .b_caption p, p');
    out.push({ t: a.innerText.trim(), u: a.href, s: s ? s.innerText.trim() : '' });
  });
  if (!out.length) document.querySelectorAll('#search a:has(h3)').forEach(a => {
    const h = a.querySelector('h3');
    const bloco = a.closest('div.g, div[data-hveid], div.MjjYud');
    const s = bloco ? bloco.querySelector('.VwiC3b, [data-sncf], .IsZvec') : null;
    if (a.href.startsWith('http') && !a.href.includes('google.')) out.push({ t: h.innerText.trim(), u: a.href, s: s ? s.innerText.trim() : '' });
  });
  const txt = (document.body ? document.body.innerText : '').slice(0, 3000);
  return { r: out.slice(0, 12), txt };
})()"#;

impl Pesquisador {
    /// Pesquisador com a configuração das campanhas.
    pub fn new(cfg: &ConfigCampanhas) -> Resultado<Pesquisador> {
        let mut b = reqwest::Client::builder();
        // testes: "dominio=127.0.0.1,outro=127.0.0.1" faz domínios apontarem para um servidor local
        if let Ok(mapa) = std::env::var("ENG_TESTE_DNS") {
            for par in mapa.split(',') {
                if let Some((d, ip)) = par.split_once('=') {
                    if let Ok(ip) = ip.parse::<std::net::IpAddr>() {
                        b = b.resolve(d, std::net::SocketAddr::new(ip, 0));
                    }
                }
            }
        }
        let http = b
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(25))
            .user_agent(navegador::AGENTE)
            .redirect(reqwest::redirect::Policy::limited(6))
            .build()
            .map_err(|e| Erro::Regra(format!("HTTP: {e}")))?;
        Ok(Pesquisador {
            cfg: cfg.clone(),
            http,
            navegador: None,
            sem_navegador: !cfg.usar_navegador,
            ultimo_acesso: HashMap::new(),
            robots: HashMap::new(),
            busca_bloqueada_ate: None,
            google_bloqueado_ate: None,
            ultima_verificacao: None,
        })
    }

    /// A configuração da pesquisa (as fontes do dossiê usam o navegador e a opção das redes).
    pub fn config(&self) -> &ConfigCampanhas {
        &self.cfg
    }

    /// O cliente HTTP do pesquisador (as fontes públicas do dossiê usam o mesmo).
    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    /// O conteúdo de um endereço baixado de dentro do navegador (Edge/Chrome), para fontes que
    /// recusam o download simples (o Google Maps reconhece o cliente HTTP do Eng e devolve "Sorry").
    /// O navegador abre o `robots.txt` do mesmo site e busca o endereço com `fetch` (mesma origem,
    /// como a página faria). `None` sem navegador ou se falhar.
    pub async fn baixar_no_navegador(&mut self, url: &str) -> Option<String> {
        let u = reqwest::Url::parse(url).ok()?;
        let origem = u.origin().ascii_serialization();
        let n = self.navegador().await?;
        let script = format!(
            "fetch({}, {{credentials: 'include'}}).then(r => r.text())",
            serde_json::to_string(url).ok()?
        );
        let v = n
            .avaliar(&format!("{origem}/robots.txt"), &script)
            .await
            .ok()?;
        v.as_str().map(String::from)
    }

    /// Atualiza a configuração (sem fechar o navegador)
    pub fn atualizar_config(&mut self, cfg: &ConfigCampanhas) {
        if !cfg.usar_navegador {
            self.sem_navegador = true;
        } else if !self.cfg.usar_navegador {
            self.sem_navegador = false;
        }
        // mostrar ou esconder a janela: o navegador abre de novo do jeito pedido
        if cfg.mostrar_navegador != self.cfg.mostrar_navegador {
            self.navegador = None;
        }
        self.cfg = cfg.clone();
    }

    /// Fecha o navegador, se aberto.
    pub async fn fechar(&mut self) {
        if let Some(n) = self.navegador.take() {
            n.fechar().await;
        }
    }

    /// Está usando o navegador?
    pub fn usando_navegador(&self) -> bool {
        self.navegador.is_some()
    }

    pub(super) async fn navegador(&mut self) -> Option<&Navegador> {
        if self.sem_navegador {
            return None;
        }
        if let Some(n) = self.navegador.as_mut() {
            if !n.vivo() {
                self.navegador = None;
            }
        }
        if self.navegador.is_none() {
            let Some(exe) = navegador::localizar(self.cfg.navegador.as_deref()) else {
                tracing::info!("nenhum Edge/Chrome encontrado: pesquisa sem navegador");
                self.sem_navegador = true;
                return None;
            };
            let perfil = eng_sistema::servidor_postgres::pasta_base().join("navegador");
            match Navegador::abrir_com_janela(&exe, &perfil, self.cfg.mostrar_navegador).await {
                Ok(n) => self.navegador = Some(n),
                Err(e) => {
                    tracing::warn!("navegador: {e}");
                    self.sem_navegador = true;
                    return None;
                }
            }
        }
        self.navegador.as_ref()
    }

    /// Espera o intervalo mínimo entre acessos ao mesmo site.
    async fn esperar_vez(&mut self, h: &str) {
        let intervalo = Duration::from_secs(self.cfg.intervalo_site_s.max(1));
        if let Some(t) = self.ultimo_acesso.get(h) {
            let passou = t.elapsed();
            if passou < intervalo {
                tokio::time::sleep(intervalo - passou).await;
            }
        }
        self.ultimo_acesso.insert(h.to_string(), Instant::now());
    }

    async fn permitido(&mut self, url: &str) -> bool {
        let Ok(u) = reqwest::Url::parse(url) else {
            return false;
        };
        if u.host_str().is_none() {
            return false;
        }
        let h = u.origin().ascii_serialization();
        if !self.robots.contains_key(&h) {
            let robots_url = format!("{h}/robots.txt");
            let r = match self
                .http
                .get(&robots_url)
                .timeout(Duration::from_secs(8))
                .send()
                .await
            {
                Ok(r) if r.status().is_success() => {
                    Robots::interpretar(&r.text().await.unwrap_or_default())
                }
                _ => Robots::default(),
            };
            self.robots.insert(h.clone(), r);
        }
        self.robots[&h].permite(u.path())
    }

    /// Lê uma página (navegador ou download simples), respeitando robots.txt e o intervalo.
    pub async fn ler(&mut self, url: &str) -> Resultado<Pagina> {
        if !self.permitido(url).await {
            return Err(Erro::Regra(format!(
                "{url}: o site não permite leitura automática (robots.txt)"
            )));
        }
        let h = host(url).unwrap_or_default();
        self.esperar_vez(&h).await;
        if let Some(n) = self.navegador().await {
            match tokio::time::timeout(Duration::from_secs(45), n.pagina(url)).await {
                Ok(Ok(p)) => return Ok(p),
                Ok(Err(e)) => tracing::debug!("navegador em {url}: {e}"),
                Err(_) => {
                    tracing::warn!("navegador travou em {url}; reiniciando");
                    if let Some(n) = self.navegador.take() {
                        n.fechar().await;
                    }
                }
            }
        }
        navegador::baixar_html(&self.http, url)
            .await
            .map(|(p, _)| p)
    }

    /// O Google é o buscador desta sessão (escolhido, sem endereço próprio e com navegador).
    fn usa_google(&self) -> bool {
        self.cfg
            .url_busca
            .as_deref()
            .is_none_or(|u| !u.contains("{q}"))
            && self.cfg.buscador == "google"
            && self.navegador.is_some()
    }

    fn url_busca(&self, consulta: &str) -> String {
        let modelo = match self.cfg.url_busca.clone().filter(|u| u.contains("{q}")) {
            Some(u) => u,
            // Google pediu verificação (sem janela para resolver): DuckDuckGo até liberar
            None if self.usa_google() && self.google_bloqueado() => {
                modelo_do_buscador("duckduckgo", false)
            }
            None => modelo_do_buscador(&self.cfg.buscador, self.navegador.is_some()),
        };
        let q: String = reqwest::Url::parse_with_params("http://x/", &[("q", consulta)])
            .ok()
            .and_then(|u| u.query().map(|q| q.trim_start_matches("q=").to_string()))
            .unwrap_or_default();
        modelo.replace("{q}", &q)
    }

    fn google_bloqueado(&self) -> bool {
        self.google_bloqueado_ate
            .is_some_and(|t| Instant::now() < t)
    }

    /// O buscador pediu verificação nesta sessão?
    pub fn busca_bloqueada(&self) -> bool {
        self.busca_bloqueada_ate.is_some_and(|t| Instant::now() < t)
    }

    /// Busca na web. Devolve vazio (sem erro) se o buscador estiver bloqueado. No Google, uma
    /// verificação sem janela para resolver passa a busca para o DuckDuckGo por 20 minutos.
    pub async fn buscar(&mut self, consulta: &str) -> Resultado<Vec<ResultadoBusca>> {
        // abre o navegador antes: o endereço depende dele (o Google só funciona com navegador)
        let _ = self.navegador().await;
        let google = self.usa_google() && !self.google_bloqueado();
        if self.busca_bloqueada() && !google {
            return Ok(Vec::new());
        }
        let (resultados, texto) = self.buscar_em(&self.url_busca(consulta), google).await?;
        if resultados.is_empty() && parece_verificacao(&texto) {
            if google {
                tracing::warn!("o Google pediu verificação; buscando no DuckDuckGo por 20 minutos");
                self.google_bloqueado_ate = Some(Instant::now() + Duration::from_secs(20 * 60));
                self.ultima_verificacao = Some(chrono::Local::now().naive_local());
                let (r, t) = self.buscar_em(&self.url_busca(consulta), false).await?;
                if !(r.is_empty() && parece_verificacao(&t)) {
                    return Ok(r);
                }
            }
            tracing::warn!("buscador pediu verificação; pausando buscas por 20 minutos");
            self.busca_bloqueada_ate = Some(Instant::now() + Duration::from_secs(20 * 60));
            self.ultima_verificacao = Some(chrono::Local::now().naive_local());
        }
        Ok(resultados)
    }

    /// O buscador em uso agora, para a tela ("Google", "DuckDuckGo (o Google pediu verificação)"…).
    pub fn buscador_em_uso(&self) -> String {
        if self
            .cfg
            .url_busca
            .as_deref()
            .is_some_and(|u| u.contains("{q}"))
        {
            return "endereço próprio".into();
        }
        match self.cfg.buscador.as_str() {
            "google" if self.navegador.is_none() && self.sem_navegador => {
                "DuckDuckGo (o Google só funciona com o navegador)".into()
            }
            "google" if self.google_bloqueado() => {
                "DuckDuckGo por 20 min (o Google pediu verificação)".into()
            }
            "google" => "Google".into(),
            "bing" => "Bing".into(),
            _ => "DuckDuckGo".into(),
        }
    }

    /// Quando um buscador pediu verificação pela última vez nesta sessão.
    pub fn ultima_verificacao(&self) -> Option<chrono::NaiveDateTime> {
        self.ultima_verificacao
    }

    /// Abre a página de resultados e lê os links. No Google, espera mais entre buscas (ritmo de
    /// pessoa) e, com a janela visível, até 2 min o usuário resolver uma verificação.
    async fn buscar_em(
        &mut self,
        url: &str,
        google: bool,
    ) -> Resultado<(Vec<ResultadoBusca>, String)> {
        let h = host(url).unwrap_or_default();
        if google {
            self.esperar_google().await;
        } else {
            self.esperar_vez(&h).await;
        }
        let espera = Duration::from_secs(if self.cfg.mostrar_navegador { 120 } else { 0 });
        if let Some(n) = self.navegador().await {
            let v = n
                .avaliar_com_espera(url, SCRIPT_BUSCA, busca_pronta, espera)
                .await?;
            let r: Vec<ResultadoBusca> = v["r"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .filter_map(|x| {
                    Some(ResultadoBusca {
                        titulo: x["t"].as_str()?.to_string(),
                        url: limpar_redirecionamento(x["u"].as_str()?),
                        trecho: x["s"].as_str().unwrap_or("").to_string(),
                    })
                })
                .collect();
            Ok((r, v["txt"].as_str().unwrap_or("").to_string()))
        } else {
            let (p, html) = navegador::baixar_html(&self.http, url).await?;
            Ok((resultados_do_html(&html, &p), p.texto))
        }
    }

    /// Entre duas buscas no Google (ou no Maps): ao menos 20 s, mais um acaso de até 15 s.
    pub(super) async fn esperar_google(&mut self) {
        let acaso = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| u64::from(d.subsec_nanos()) % 15_000)
            .unwrap_or(0);
        let intervalo = Duration::from_secs(20) + Duration::from_millis(acaso);
        if let Some(t) = self.ultimo_acesso.get("google") {
            let passou = t.elapsed();
            if passou < intervalo {
                tokio::time::sleep(intervalo - passou).await;
            }
        }
        self.ultimo_acesso.insert("google".into(), Instant::now());
    }

    /// Pesquisa completa de um lead. `cache` devolve uma fonte já lida (url → fonte).
    pub async fn pesquisar(&mut self, db: &Db, alvo: &Alvo) -> Coleta {
        let mut coleta = Coleta::default();
        let nome = alvo
            .nome_fantasia
            .clone()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| alvo.razao_social.clone());

        // 1) site pelo domínio do e-mail (o e-mail da Receita pode ser do contador: se o domínio não
        // lembra o nome, o site só fica se o texto dele falar da empresa)
        let mut site = site_do_email(alvo.email.as_deref(), alvo);
        let conferir = site.as_deref().is_some_and(|s| !dominio_confere(s, alvo));

        // 2) busca na web
        let (resultados, consulta) = self.buscar_empresa(alvo, &nome, &mut coleta).await;
        if site.is_none() {
            site = escolher_site(&resultados, alvo);
        }
        let mut links_redes: Vec<String> = resultados
            .iter()
            .filter(|r| host(&r.url).is_some_and(|h| REDES.iter().any(|d| h.ends_with(d))))
            .map(|r| r.url.clone())
            .collect();
        if !resultados.is_empty() {
            let trechos: Vec<String> = resultados
                .iter()
                .take(6)
                .map(|r| format!("{} — {}\n{}", r.titulo, r.url, r.trecho))
                .collect();
            coleta.fontes.push(Fonte {
                tipo: "busca".into(),
                url: self.url_busca(consulta.trim()),
                titulo: format!("Busca: {}", consulta.trim()),
                texto: trechos.join("\n\n"),
            });
        }

        // 3) páginas do site
        let mut textos: Vec<String> = coleta.fontes.iter().map(|f| f.texto.clone()).collect();
        let mut links_todos: Vec<String> = Vec::new();
        if let Some(raiz) = site {
            let lidos = (&mut textos, &mut links_todos);
            self.ler_site_achado(db, alvo, (raiz, conferir), &resultados, &mut coleta, lidos)
                .await;
        }
        // 4) os primeiros resultados da busca e o Google Maps (pela página, sem API)
        self.ler_primeiros(alvo, &resultados, &mut coleta).await;
        self.maps_na_coleta(alvo, &nome, &mut coleta).await;
        links_todos.append(&mut links_redes);
        let t: Vec<&str> = textos.iter().map(String::as_str).collect();
        let l: Vec<&str> = links_todos.iter().map(String::as_str).collect();
        coleta.contatos = extrair_contatos(&t, &l);
        for r in &coleta.contatos.redes {
            coleta.fontes.push(Fonte {
                tipo: "rede_social".into(),
                url: r.clone(),
                titulo: host(r).unwrap_or_default(),
                texto: String::new(),
            });
        }
        coleta
    }

    /// Lê o site achado. Se veio do e-mail e o domínio não lembra o nome (`conferir`), só fica se
    /// o texto falar da empresa; senão (site do contador), tenta o site que a busca achou.
    async fn ler_site_achado(
        &mut self,
        db: &Db,
        alvo: &Alvo,
        (raiz, conferir): (String, bool),
        resultados: &[ResultadoBusca],
        coleta: &mut Coleta,
        (textos, links_todos): (&mut Vec<String>, &mut Vec<String>),
    ) {
        if !conferir {
            self.ler_site(db, raiz, coleta, (textos, links_todos)).await;
            return;
        }
        let mut prova = Coleta::default();
        let (mut t, mut l) = (Vec::new(), Vec::new());
        self.ler_site(db, raiz.clone(), &mut prova, (&mut t, &mut l))
            .await;
        if t.is_empty() || texto_confere(&t, alvo) {
            coleta.site = prova.site;
            coleta.fontes.append(&mut prova.fontes);
            coleta.avisos.append(&mut prova.avisos);
            textos.append(&mut t);
            links_todos.append(&mut l);
            return;
        }
        coleta.avisos.push(format!(
            "O site do domínio do e-mail ({}) não fala da empresa (deve ser do contador ou de quem fez o cadastro): ficou de fora",
            host(&raiz).unwrap_or(raiz.clone())
        ));
        if let Some(outro) = escolher_site(resultados, alvo).filter(|o| host(o) != host(&raiz)) {
            self.ler_site(db, outro, coleta, (textos, links_todos))
                .await;
        }
    }

    /// Busca a empresa pelo nome (e cidade); sem resultado, pela razão social com o CNPJ.
    async fn buscar_empresa(
        &mut self,
        alvo: &Alvo,
        nome: &str,
        coleta: &mut Coleta,
    ) -> (Vec<ResultadoBusca>, String) {
        let mut resultados = Vec::new();
        let consulta = format!(
            "\"{}\" {} {}",
            nome.trim(),
            alvo.cidade.clone().unwrap_or_default(),
            alvo.uf.clone().unwrap_or_default()
        );
        match self.buscar(consulta.trim()).await {
            Ok(r) => resultados = r,
            Err(e) => coleta.avisos.push(format!("Busca: {e}")),
        }
        if resultados.is_empty() && nome != alvo.razao_social {
            if let Ok(r) = self
                .buscar(&format!(
                    "\"{}\" {}",
                    alvo.razao_social,
                    cnpj_formatado(&alvo.cnpj)
                ))
                .await
            {
                resultados = r;
            }
        }
        coleta.busca_bloqueada = self.busca_bloqueada();
        (resultados, consulta)
    }

    /// Lê a página inicial do site e as internas que interessam (contato, sobre…), até o limite.
    async fn ler_site(
        &mut self,
        db: &Db,
        raiz: String,
        coleta: &mut Coleta,
        (textos, links_todos): (&mut Vec<String>, &mut Vec<String>),
    ) {
        let mut fila = vec![raiz.clone()];
        let mut lidas = 0;
        let limite = self.cfg.paginas_por_site.clamp(1, 6) as usize;
        let mut visitadas: Vec<String> = Vec::new();
        while let Some(url) = fila.first().cloned() {
            fila.remove(0);
            if lidas >= limite || visitadas.contains(&url) {
                continue;
            }
            visitadas.push(url.clone());
            let pagina = match cache(db, &url).await {
                Some(f) => Ok(Pagina {
                    url: f.url.clone(),
                    titulo: f.titulo.clone(),
                    texto: f.texto.clone(),
                    links: Vec::new(),
                }),
                None => self.ler(&url).await,
            };
            match pagina {
                Ok(p) => {
                    lidas += 1;
                    if lidas == 1 {
                        // o site respondeu: fica registrado (com o endereço final)
                        coleta.site = Some(p.url.clone());
                        for (texto, href) in &p.links {
                            let t = normalizar(texto);
                            let h = normalizar(href);
                            if host(href) == host(&p.url)
                                && PALAVRAS_INTERNAS.iter().any(|k| {
                                    t.contains(k) || h.contains(&normalizar(k).replace(' ', "-"))
                                })
                                && !fila.contains(href)
                                && !href.contains('#')
                            {
                                fila.push(href.clone());
                            }
                        }
                    }
                    links_todos.extend(p.links.iter().map(|(_, h)| h.clone()));
                    textos.push(p.texto.clone());
                    coleta.fontes.push(Fonte {
                        tipo: "site".into(),
                        url: p.url,
                        titulo: p.titulo,
                        texto: p.texto.chars().take(8000).collect(),
                    });
                }
                Err(e) => {
                    coleta.avisos.push(e.to_string());
                    if lidas == 0 {
                        // o site não abre: não insiste nas páginas internas; tenta a cópia do Common Crawl
                        self.site_arquivado(&raiz, coleta, textos).await;
                        break;
                    }
                }
            }
        }
    }
}

impl Pesquisador {
    /// [F24-R05] O site não respondeu: lê até duas páginas da cópia pública mais nova do Common Crawl. O texto entra
    /// como página do site, com "(cópia de AAAA-MM-DD do Common Crawl)" no título, para o Raio-X dizer de onde veio.
    async fn site_arquivado(&self, raiz: &str, coleta: &mut Coleta, textos: &mut Vec<String>) {
        let Some(dominio) = host(raiz) else { return };
        match eng_fontes::commoncrawl::paginas(&self.http, &dominio, 2).await {
            Ok(l) => {
                for p in l {
                    let pg = navegador::html_para_pagina(&p.url, &p.html);
                    textos.push(pg.texto.clone());
                    coleta.fontes.push(Fonte {
                        tipo: "site".into(),
                        url: p.url,
                        titulo: format!("{} (cópia de {} do Common Crawl)", pg.titulo, p.data)
                            .trim()
                            .to_string(),
                        texto: pg.texto.chars().take(8000).collect(),
                    });
                }
            }
            Err(e) => coleta.avisos.push(format!("Common Crawl: {e}")),
        }
    }
}

fn cnpj_formatado(c: &str) -> String {
    if c.len() != 14 {
        return c.to_string();
    }
    format!(
        "{}.{}.{}/{}-{}",
        &c[..2],
        &c[2..5],
        &c[5..8],
        &c[8..12],
        &c[12..]
    )
}

/// Fonte já lida nos últimos 30 dias (qualquer lead).
async fn cache(db: &Db, url: &str) -> Option<Fonte> {
    let r = repositorio::site_recente(db, url).await.ok().flatten();
    r.map(|(url, titulo, texto)| Fonte {
        tipo: "site".into(),
        url,
        titulo: titulo.unwrap_or_default(),
        texto: texto.unwrap_or_default(),
    })
}

/// A página de busca já tem resultados (ou não está pedindo verificação).
fn busca_pronta(v: &Value) -> bool {
    v["r"].as_array().is_some_and(|r| !r.is_empty())
        || !parece_verificacao(v["txt"].as_str().unwrap_or(""))
}

/// O endereço de busca do buscador escolhido. O Google só funciona no navegador (a página dele
/// precisa de JavaScript); sem navegador, cai no DuckDuckGo.
pub fn modelo_do_buscador(buscador: &str, com_navegador: bool) -> String {
    match buscador {
        "google" if com_navegador => "https://www.google.com/search?q={q}&hl=pt-BR&gl=br",
        "bing" => "https://www.bing.com/search?q={q}&cc=br&setlang=pt-br",
        _ => "https://html.duckduckgo.com/html/?q={q}&kl=br-pt",
    }
    .into()
}

fn parece_verificacao(texto: &str) -> bool {
    let t = texto.to_lowercase();
    [
        "captcha",
        "anomaly",
        "unusual traffic",
        "tráfego incomum",
        "are you a robot",
        "verify you are human",
        "bots use duckduckgo",
        "não é um robô",
        "nossos sistemas detectaram",
    ]
    .iter()
    .any(|k| t.contains(k))
}

/// Links do DuckDuckGo vêm como `//duckduckgo.com/l/?uddg=<url>`.
pub fn limpar_redirecionamento(u: &str) -> String {
    let abs = if u.starts_with("//") {
        format!("https:{u}")
    } else {
        u.to_string()
    };
    if let Ok(url) = reqwest::Url::parse(&abs) {
        if url.path().starts_with("/l/") {
            if let Some((_, v)) = url.query_pairs().find(|(k, _)| k == "uddg") {
                return v.into_owned();
            }
        }
    }
    abs
}

/// Resultados do HTML do DuckDuckGo/Bing (sem navegador).
pub fn resultados_do_html(html: &str, pagina: &Pagina) -> Vec<ResultadoBusca> {
    // usa os links já extraídos e o HTML para achar os de resultado
    let mut out: Vec<ResultadoBusca> = Vec::new();
    for bloco in html.split("result__a").skip(1) {
        let href = bloco
            .split("href=\"")
            .nth(1)
            .and_then(|r| r.split('"').next())
            .map(navegador::entidades);
        let titulo = bloco
            .split_once('>')
            .map(|(_, r)| r.split("</a>").next().unwrap_or(""))
            .unwrap_or("");
        let trecho = bloco
            .split("result__snippet")
            .nth(1)
            .and_then(|r| r.split_once('>'))
            .map(|(_, r)| r.split("</").next().unwrap_or(""))
            .unwrap_or("");
        if let Some(h) = href {
            let url = limpar_redirecionamento(&h);
            if url.starts_with("http") && !out.iter().any(|r| r.url == url) {
                out.push(ResultadoBusca {
                    titulo: navegador::html_para_pagina("http://x/", titulo).texto,
                    url,
                    trecho: navegador::html_para_pagina("http://x/", trecho).texto,
                });
            }
        }
        if out.len() >= 12 {
            break;
        }
    }
    if out.is_empty() {
        // Bing: <li class="b_algo"><h2><a href=...>
        for bloco in html.split("b_algo").skip(1) {
            if let Some(h) = bloco
                .split("href=\"")
                .nth(1)
                .and_then(|r| r.split('"').next())
            {
                let titulo = pagina
                    .links
                    .iter()
                    .find(|(_, u)| u == h)
                    .map(|(t, _)| t.clone())
                    .unwrap_or_default();
                out.push(ResultadoBusca {
                    titulo,
                    url: navegador::entidades(h),
                    trecho: String::new(),
                });
            }
            if out.len() >= 12 {
                break;
            }
        }
    }
    out
}

/// Contatos em JSON (para gravar no lead).
pub fn contatos_json(c: &Contatos) -> Value {
    serde_json::to_value(c).unwrap_or(Value::Null)
}
