//! Download dos dados abertos do CNPJ na pasta pública da Receita (WebDAV): lista o mês,
//! baixa com retomada, confere os zips e mostra a velocidade.

use super::*;

/// Um arquivo na pasta da Receita.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ArquivoRemoto {
    /// Nome do arquivo.
    pub nome: String,
    /// Tamanho em bytes.
    pub tamanho: u64,
}

/// A pasta pública da Receita (WebDAV): lista os meses e baixa os arquivos.
#[derive(Clone)]
pub struct Remoto {
    http: reqwest::Client,
    cfg: ConfigReceita,
}

/// Arquivos necessários para a importação, por prefixo.
pub(super) const PREFIXOS: [&str; 5] = [
    "Estabelecimentos",
    "Empresas",
    "Socios",
    "Cnaes",
    "Municipios",
];

/// Falha de uma tentativa de download.
#[derive(Debug)]
pub(super) enum Falha {
    /// Não adianta tentar de novo (endereço errado, sem permissão, cancelado).
    Definitiva(Erro),
    /// Rede caiu, servidor ocupado: tenta de novo (com o tempo pedido pelo servidor, se houver).
    Passageira(String, Option<Duration>),
}

/// Progresso somado de vários downloads ao mesmo tempo: guarda quantos bytes de cada
/// arquivo já estão no disco, então retomar ou recomeçar nunca conta duas vezes.
pub struct Placar {
    por_arquivo: std::sync::Mutex<std::collections::HashMap<String, u64>>,
    tarefa: Trabalho,
    /// Bytes no disco quando o download começou (para a velocidade desta sessão).
    no_inicio: std::sync::Mutex<Option<u64>>,
    amostras: std::sync::Mutex<std::collections::VecDeque<(std::time::Instant, u64)>>,
}

impl Placar {
    /// Placar novo, que publica o andamento na tarefa.
    pub fn new(tarefa: &Trabalho) -> Placar {
        Placar {
            por_arquivo: Default::default(),
            tarefa: tarefa.clone(),
            no_inicio: Default::default(),
            amostras: Default::default(),
        }
    }

    /// Anota quantos bytes do arquivo já estão no disco.
    pub fn marcar(&self, arquivo: &str, bytes: u64) {
        let soma = {
            let mut g = self.por_arquivo.lock().unwrap_or_else(|p| p.into_inner());
            g.insert(arquivo.to_string(), bytes);
            g.values().sum::<u64>()
        };
        self.tarefa.avancar(soma);
    }

    /// Bytes já baixados, somando os arquivos.
    pub fn total(&self) -> u64 {
        self.por_arquivo
            .lock()
            .map(|g| g.values().sum())
            .unwrap_or(0)
    }

    /// Bytes por segundo nos últimos ~15 s.
    pub fn velocidade(&self) -> Option<f64> {
        let agora = std::time::Instant::now();
        let total = self.total();
        let mut a = self.amostras.lock().ok()?;
        a.push_back((agora, total));
        while a.len() > 2 && agora.duration_since(a[0].0) > Duration::from_secs(15) {
            a.pop_front();
        }
        let (t0, b0) = *a.front()?;
        let dt = agora.duration_since(t0).as_secs_f64();
        (dt >= 2.0).then(|| (total.saturating_sub(b0)) as f64 / dt)
    }

    pub(super) fn inicio(&self) {
        if let Ok(mut g) = self.no_inicio.lock() {
            *g = Some(self.total());
        }
    }
}

/// "8,4 MB/s · faltam ~12 min"
pub fn texto_velocidade(bps: f64, faltam: u64) -> String {
    let mb = bps / 1024.0 / 1024.0;
    let v = if mb >= 1.0 {
        format!("{mb:.1} MB/s").replace('.', ",")
    } else {
        format!("{:.0} KB/s", bps / 1024.0)
    };
    if bps < 1.0 {
        return v;
    }
    let s = faltam as f64 / bps;
    let resto = if s < 90.0 {
        "menos de 2 min".to_string()
    } else if s < 3600.0 {
        format!("~{:.0} min", s / 60.0)
    } else {
        format!("~{:.0}h{:02.0}", (s / 3600.0).floor(), (s % 3600.0) / 60.0)
    };
    format!("{v} · faltam {resto}")
}

impl Remoto {
    /// Cliente da pasta da Receita com a configuração.
    pub fn new(cfg: &ConfigReceita) -> Resultado<Remoto> {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(20))
            .read_timeout(Duration::from_secs(120))
            .user_agent(format!("Eng/{}", eng_sistema::VERSAO))
            .build()
            .map_err(|e| Erro::Regra(format!("HTTP: {e}")))?;
        Ok(Remoto {
            http,
            cfg: cfg.clone(),
        })
    }

    async fn propfind(&self, url: &str) -> Resultado<String> {
        let metodo = reqwest::Method::from_bytes(b"PROPFIND").expect("método");
        let mut ultimo = String::new();
        // o servidor da Receita cai com frequência: 3 tentativas para listar
        for tentativa in 0..3u64 {
            if tentativa > 0 {
                tokio::time::sleep(Duration::from_secs(4 * tentativa)).await;
            }
            let r = match self
                .http
                .request(metodo.clone(), url)
                .basic_auth(&self.cfg.token, Some(""))
                .header("Depth", "1")
                .timeout(Duration::from_secs(60))
                .send()
                .await
            {
                Ok(r) => r,
                Err(e) => {
                    ultimo = erro_rede("listar os arquivos da Receita", e).to_string();
                    continue;
                }
            };
            let st = r.status();
            if matches!(st.as_u16(), 401 | 403 | 404) {
                return Err(Erro::Regra(format!(
                    "A pasta de dados abertos da Receita respondeu {st}: confira o endereço e o código de compartilhamento \
                     em Configurações → Base da Receita (a Receita às vezes muda o endereço)"
                )));
            }
            if !st.is_success() {
                ultimo = format!("A pasta de dados abertos da Receita respondeu {st}");
                continue;
            }
            match r.text().await {
                Ok(t) => return Ok(t),
                Err(e) => ultimo = erro_rede("listar os arquivos da Receita", e).to_string(),
            }
        }
        Err(Erro::Regra(format!(
            "{ultimo}. O servidor da Receita costuma ficar instável; tente de novo em alguns minutos."
        )))
    }

    /// Meses disponíveis ("2026-09"), do mais antigo ao mais novo.
    pub async fn meses(&self) -> Resultado<Vec<String>> {
        let xml = self
            .propfind(&format!("{}/", self.cfg.url.trim_end_matches('/')))
            .await?;
        let mut meses: Vec<String> = respostas_webdav(&xml)
            .into_iter()
            .filter_map(|(href, _)| mes_do_href(&href))
            .collect();
        meses.sort();
        meses.dedup();
        Ok(meses)
    }

    /// Os arquivos do mês.
    pub async fn arquivos(&self, mes: &str) -> Resultado<Vec<ArquivoRemoto>> {
        let xml = self
            .propfind(&format!("{}/{mes}/", self.cfg.url.trim_end_matches('/')))
            .await?;
        let mut v: Vec<ArquivoRemoto> = respostas_webdav(&xml)
            .into_iter()
            .filter_map(|(href, tamanho)| {
                let nome = href.trim_end_matches('/').rsplit('/').next()?.to_string();
                let nome = decodificar_url(&nome);
                nome.to_lowercase()
                    .ends_with(".zip")
                    .then_some(ArquivoRemoto { nome, tamanho })
            })
            .collect();
        v.sort_by(|a, b| a.nome.cmp(&b.nome));
        Ok(v)
    }

    /// Mês a usar (configurado ou o mais recente completo) e seus arquivos necessários.
    pub async fn mes_atual(&self) -> Resultado<(String, Vec<ArquivoRemoto>)> {
        let fixo = self
            .cfg
            .mes
            .as_ref()
            .map(|m| m.trim().to_string())
            .filter(|m| !m.is_empty());
        let meses = match &fixo {
            Some(m) => vec![m.clone()],
            None => self.meses().await?,
        };
        if meses.is_empty() {
            return Err(Erro::Regra(
                "A pasta de dados abertos da Receita não tem nenhum mês publicado (confira o endereço em Configurações → Base da Receita)"
                    .into(),
            ));
        }
        // do mais novo para o mais antigo: o mês corrente pode ainda estar sendo publicado
        let mut motivos = Vec::new();
        for mes in meses.iter().rev().take(3) {
            let arquivos = match self.arquivos(mes).await {
                Ok(a) => a,
                Err(e) => {
                    motivos.push(format!("{mes}: {e}"));
                    continue;
                }
            };
            let necessarios = filtrar_necessarios(arquivos);
            match falta_para_completar(&necessarios) {
                None => return Ok((mes.clone(), necessarios)),
                Some(f) => motivos.push(format!("{mes}: falta {f}")),
            }
        }
        Err(Erro::Regra(format!(
            "Nenhum mês completo nos dados abertos da Receita ({}).{}",
            motivos.join("; "),
            if fixo.is_some() {
                " O mês está fixo em Configurações → Base da Receita; deixe em branco para usar o mais recente."
            } else {
                " A Receita pode estar publicando o mês agora; tente mais tarde."
            }
        )))
    }

    /// Endereço de download do arquivo no mês.
    pub fn url_download(&self, mes: &str, arquivo: &str) -> String {
        self.cfg
            .url_download
            .replace("{token}", &self.cfg.token)
            .replace("{mes}", mes)
            .replace("{arquivo}", arquivo)
    }

    /// Baixa (retomando de onde parou) para `destino` e confere o zip.
    /// Tenta de novo enquanto houver progresso; desiste depois de 8 falhas seguidas sem avançar.
    pub async fn baixar(
        &self,
        mes: &str,
        arq: &ArquivoRemoto,
        destino: &Path,
        tarefa: &Trabalho,
        placar: &Placar,
    ) -> Resultado<()> {
        if arquivo_pronto(destino, arq.tamanho).await {
            placar.marcar(&arq.nome, tamanho_arquivo(destino).unwrap_or(arq.tamanho));
            return Ok(());
        }
        let parcial = destino.with_extension("parcial");
        let mut sem_avanco: u32 = 0;
        let mut zips_ruins: u32 = 0;
        loop {
            if tarefa.cancelado() {
                return Err(Erro::Regra("Importação cancelada".into()));
            }
            let antes = tamanho_arquivo(&parcial).unwrap_or(0);
            match self
                .baixar_uma_vez(mes, arq, &parcial, tarefa, placar)
                .await
            {
                Ok(()) => {
                    if zip_valido(&parcial).await {
                        tokio::fs::rename(&parcial, destino).await?;
                        return Ok(());
                    }
                    zips_ruins += 1;
                    tracing::warn!("{} veio corrompido; baixando de novo", arq.nome);
                    let _ = tokio::fs::remove_file(&parcial).await;
                    placar.marcar(&arq.nome, 0);
                    if zips_ruins >= 3 {
                        return Err(Erro::Regra(format!(
                            "{} chegou corrompido 3 vezes. Tente de novo mais tarde.",
                            arq.nome
                        )));
                    }
                }
                Err(Falha::Definitiva(e)) => return Err(e),
                Err(Falha::Passageira(msg, espera)) => {
                    let depois = tamanho_arquivo(&parcial).unwrap_or(0);
                    if depois > antes {
                        sem_avanco = 0; // andou: a conta de tentativas recomeça
                    } else {
                        sem_avanco += 1;
                    }
                    if sem_avanco >= 8 {
                        return Err(Erro::Regra(format!(
                            "Não consegui baixar {} depois de várias tentativas ({msg}). O que já foi baixado fica guardado; \
                             tente de novo mais tarde que o download continua de onde parou.",
                            arq.nome
                        )));
                    }
                    let pausa = espera.unwrap_or_else(|| {
                        Duration::from_secs((5u64 << sem_avanco.min(4)).min(60))
                    });
                    tracing::warn!(
                        "download de {} falhou ({msg}); nova tentativa em {}s",
                        arq.nome,
                        pausa.as_secs()
                    );
                    // dorme em pedaços para atender o cancelamento
                    let fim = std::time::Instant::now() + pausa;
                    while std::time::Instant::now() < fim && !tarefa.cancelado() {
                        tokio::time::sleep(Duration::from_millis(500)).await;
                    }
                }
            }
        }
    }

    async fn baixar_uma_vez(
        &self,
        mes: &str,
        arq: &ArquivoRemoto,
        parcial: &Path,
        tarefa: &Trabalho,
        placar: &Placar,
    ) -> Result<(), Falha> {
        let io = |e: std::io::Error| Falha::Definitiva(Erro::from(e));
        let mut ja = tamanho_arquivo(parcial).unwrap_or(0);
        if arq.tamanho > 0 && ja > arq.tamanho {
            // maior que o arquivo do servidor: lixo de outra versão
            tokio::fs::remove_file(parcial).await.map_err(io)?;
            ja = 0;
        }
        placar.marcar(&arq.nome, ja);
        if arq.tamanho > 0 && ja == arq.tamanho {
            return Ok(()); // já estava inteiro (faltou só renomear)
        }
        let mut req = self
            .http
            .get(self.url_download(mes, &arq.nome))
            .basic_auth(&self.cfg.token, Some(""));
        if ja > 0 {
            req = req.header("Range", format!("bytes={ja}-"));
        }
        let mut r = req
            .send()
            .await
            .map_err(|e| Falha::Passageira(e.without_url().to_string(), None))?;
        let Some(ja) = conferir_resposta(&r, arq, parcial, ja).await? else {
            return Ok(()); // já estava completo
        };
        let baixado = gravar_corpo(&mut r, parcial, ja, arq, (tarefa, placar)).await?;
        if arq.tamanho > 0 && baixado != arq.tamanho {
            return Err(Falha::Passageira(
                format!("veio incompleto ({baixado} de {} bytes)", arq.tamanho),
                None,
            ));
        }
        Ok(())
    }
}

/// Confere a resposta do servidor ao pedido (com ou sem Range). Devolve de onde gravar
/// (0 = do começo) ou `None` se o arquivo já está completo.
async fn conferir_resposta(
    r: &reqwest::Response,
    arq: &ArquivoRemoto,
    parcial: &Path,
    ja: u64,
) -> Result<Option<u64>, Falha> {
    let st = r.status();
    match st.as_u16() {
        200 => Ok(Some(0)), // o servidor ignorou o Range: recomeça do zero
        206 => {
            // confere se o pedaço começa onde paramos
            let inicio = r
                .headers()
                .get("content-range")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("bytes "))
                .and_then(|v| v.split('-').next())
                .and_then(|v| v.trim().parse::<u64>().ok());
            if inicio.is_some_and(|i| i != ja) {
                let _ = tokio::fs::remove_file(parcial).await;
                return Err(Falha::Passageira(
                    "o servidor mandou um pedaço fora de ordem".into(),
                    None,
                ));
            }
            Ok(Some(ja))
        }
        416 => {
            // pedimos além do fim: o arquivo do servidor mudou ou já está completo
            if arq.tamanho > 0 && ja == arq.tamanho {
                return Ok(None);
            }
            let _ = tokio::fs::remove_file(parcial).await;
            Err(Falha::Passageira("arquivo mudou no servidor".into(), None))
        }
        401 | 403 => {
            Err(Falha::Definitiva(Erro::Regra(format!(
                "A Receita recusou o download de {} ({st}): confira o código de compartilhamento em Configurações → Base da Receita",
                arq.nome
            ))))
        }
        404 => {
            Err(Falha::Definitiva(Erro::Regra(format!(
                "{} não existe mais no servidor da Receita ({st}). O mês pode ter sido republicado; tente de novo.",
                arq.nome
            ))))
        }
        429 | 500..=599 => {
            let espera = r
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse::<u64>().ok())
                .map(|s| Duration::from_secs(s.clamp(5, 300)));
            Err(Falha::Passageira(format!("servidor respondeu {st}"), espera))
        }
        _ => {
            Err(Falha::Passageira(format!("servidor respondeu {st}"), None))
        }
    }
}

/// Grava o corpo da resposta no arquivo parcial (continuando de `ja`), marcando o progresso.
async fn gravar_corpo(
    r: &mut reqwest::Response,
    parcial: &Path,
    ja: u64,
    arq: &ArquivoRemoto,
    (tarefa, placar): (&Trabalho, &Placar),
) -> Result<u64, Falha> {
    let io = |e: std::io::Error| Falha::Definitiva(Erro::from(e));
    let mut f = tokio::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(ja > 0)
        .truncate(ja == 0)
        .open(parcial)
        .await
        .map_err(io)?;
    let mut baixado = ja;
    placar.marcar(&arq.nome, baixado);
    loop {
        let chunk = match r.chunk().await {
            Ok(Some(c)) => c,
            Ok(None) => break,
            Err(e) => {
                let _ = f.flush().await;
                return Err(Falha::Passageira(e.without_url().to_string(), None));
            }
        };
        if tarefa.cancelado() {
            let _ = f.flush().await;
            return Err(Falha::Definitiva(Erro::Regra(
                "Importação cancelada".into(),
            )));
        }
        f.write_all(&chunk).await.map_err(io)?;
        baixado += chunk.len() as u64;
        placar.marcar(&arq.nome, baixado);
    }
    f.flush().await.map_err(io)?;
    drop(f);
    Ok(baixado)
}

/// O arquivo já baixado está inteiro (tamanho certo e zip legível)?
pub(super) async fn arquivo_pronto(p: &Path, tamanho: u64) -> bool {
    match tamanho_arquivo(p) {
        Some(t) if tamanho == 0 || t == tamanho => zip_valido(p).await,
        _ => false,
    }
}

/// Abre o índice do zip (rápido: só lê o fim do arquivo).
pub(super) async fn zip_valido(p: &Path) -> bool {
    let p = p.to_path_buf();
    tokio::task::spawn_blocking(move || {
        std::fs::File::open(&p)
            .ok()
            .and_then(|f| zip::ZipArchive::new(std::io::BufReader::new(f)).ok())
            .is_some_and(|z| !z.is_empty())
    })
    .await
    .unwrap_or(false)
}

pub(super) fn erro_rede(acao: &str, e: reqwest::Error) -> Erro {
    Erro::Regra(format!(
        "Não consegui {acao}: verifique a internet ({})",
        e.without_url()
    ))
}

pub(super) fn tamanho_arquivo(p: &Path) -> Option<u64> {
    std::fs::metadata(p).ok().map(|m| m.len())
}

/// Bytes que ainda faltam baixar (descontando o que já está no disco, inteiro ou pela metade).
pub fn faltando_baixar(pasta: &Path, arquivos: &[ArquivoRemoto]) -> u64 {
    arquivos
        .iter()
        .map(|a| {
            let no_disco = tamanho_arquivo(&pasta.join(&a.nome))
                .filter(|t| *t == a.tamanho)
                .or_else(|| tamanho_arquivo(&pasta.join(&a.nome).with_extension("parcial")))
                .unwrap_or(0);
            a.tamanho.saturating_sub(no_disco)
        })
        .sum()
}

/// Só os arquivos que a importação usa.
pub fn filtrar_necessarios(arquivos: Vec<ArquivoRemoto>) -> Vec<ArquivoRemoto> {
    arquivos
        .into_iter()
        .filter(|a| PREFIXOS.iter().any(|p| a.nome.starts_with(p)))
        .collect()
}

/// O que falta para o mês estar completo (`None` = completo).
pub(super) fn falta_para_completar(arquivos: &[ArquivoRemoto]) -> Option<String> {
    let conta = |p: &str| arquivos.iter().filter(|a| a.nome.starts_with(p)).count();
    let mut falta = Vec::new();
    for (p, minimo) in [
        ("Estabelecimentos", 10),
        ("Empresas", 10),
        ("Socios", 10),
        ("Cnaes", 1),
        ("Municipios", 1),
    ] {
        let n = conta(p);
        if n < minimo {
            falta.push(if minimo > 1 {
                format!("{p} ({n} de {minimo})")
            } else {
                p.to_string()
            });
        }
    }
    (!falta.is_empty()).then(|| falta.join(", "))
}

/// Extrai (href, tamanho) de cada `<d:response>` de uma resposta PROPFIND.
pub fn respostas_webdav(xml: &str) -> Vec<(String, u64)> {
    let mut saida = Vec::new();
    for bloco in xml.split(":response>").skip(1).step_by(1) {
        let Some(href) = conteudo_tag(bloco, "href") else {
            continue;
        };
        let tamanho = conteudo_tag(bloco, "getcontentlength")
            .and_then(|t| t.trim().parse().ok())
            .unwrap_or(0);
        saida.push((href.trim().to_string(), tamanho));
    }
    saida.dedup_by(|a, b| a.0 == b.0);
    saida
}

/// Conteúdo de `<qualquer:nome>…</qualquer:nome>` (ou sem prefixo).
pub(super) fn conteudo_tag(xml: &str, nome: &str) -> Option<String> {
    let mut pos = 0;
    while let Some(i) = xml[pos..].find('<') {
        let ini = pos + i + 1;
        let fim_tag = ini + xml[ini..].find('>')?;
        let tag = &xml[ini..fim_tag];
        let local = tag.split_whitespace().next().unwrap_or("");
        let local_nome = local.rsplit(':').next().unwrap_or("");
        if !tag.starts_with('/') && local_nome == nome && !tag.ends_with('/') {
            let resto = &xml[fim_tag + 1..];
            let fecha = resto.find("</")?;
            return Some(resto[..fecha].to_string());
        }
        pos = fim_tag;
    }
    None
}

pub(super) fn mes_do_href(href: &str) -> Option<String> {
    let ultimo = href.trim_end_matches('/').rsplit('/').next()?;
    let b = ultimo.as_bytes();
    (b.len() == 7
        && b[4] == b'-'
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[5..].iter().all(u8::is_ascii_digit))
    .then(|| ultimo.to_string())
}

pub(super) fn decodificar_url(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
