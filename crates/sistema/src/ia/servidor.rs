//! O `llama-server`: liga quando há trabalho (com menos contexto se faltar memória), gera, e desliga parado.

use super::*;

pub(super) struct Ligado {
    processo: Option<Child>,
    url: String,
    chave: String,
    /// Por que ligou diferente do configurado (pouca memória para o contexto pedido).
    aviso: Option<String>,
}

/// `llama-server` gerenciado pelo Eng (ou um servidor externo compatível com OpenAI).
#[derive(Default)]
pub struct Ia {
    estado: tokio::sync::Mutex<Option<Ligado>>,
    ultimo_uso: Mutex<Option<Instant>>,
}

/// Uma resposta da IA.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Geracao {
    /// A resposta, já no formato pedido.
    pub json: Value,
    /// Tokens gerados.
    pub tokens: u64,
    /// Velocidade da geração.
    pub tokens_por_segundo: f64,
    /// Duração da geração.
    pub segundos: f64,
}

impl Ia {
    /// IA desligada (liga no primeiro pedido)
    pub fn new() -> Ia {
        Ia::default()
    }

    /// O servidor da IA está ligado?
    pub async fn ligado(&self) -> bool {
        self.estado.lock().await.is_some()
    }

    /// O que a IA ligada tem de diferente do configurado (ex.: contexto reduzido por falta de memória).
    pub async fn aviso(&self) -> Option<String> {
        self.estado
            .lock()
            .await
            .as_ref()
            .and_then(|l| l.aviso.clone())
    }

    fn marcar_uso(&self) {
        if let Ok(mut g) = self.ultimo_uso.lock() {
            *g = Some(Instant::now());
        }
    }

    /// Desliga o servidor se ficou parado mais que `ocioso`.
    pub async fn desligar_se_ocioso(&self, ocioso: Duration) {
        let parado = self
            .ultimo_uso
            .lock()
            .ok()
            .and_then(|g| *g)
            .is_some_and(|t| t.elapsed() > ocioso);
        if parado {
            self.desligar().await;
        }
    }

    /// Desliga o servidor da IA.
    pub async fn desligar(&self) {
        if let Some(mut l) = self.estado.lock().await.take() {
            if let Some(p) = l.processo.as_mut() {
                let _ = p.kill().await;
            }
        }
    }

    /// Liga o servidor (se preciso) e devolve a URL base.
    async fn garantir(&self, cfg: &ConfigIa) -> Resultado<String> {
        let mut g = self.estado.lock().await;
        let chave = chave_config(cfg);
        if let Some(l) = g.as_mut() {
            let vivo = match l.processo.as_mut() {
                Some(p) => matches!(p.try_wait(), Ok(None)),
                None => true,
            };
            if vivo && l.chave == chave {
                return Ok(l.url.clone());
            }
            if let Some(p) = l.processo.as_mut() {
                let _ = p.kill().await;
            }
            *g = None;
        }
        if let Some(u) = cfg.url_externa.as_ref().filter(|u| !u.trim().is_empty()) {
            *g = Some(Ligado {
                processo: None,
                url: u.trim_end_matches('/').to_string(),
                chave,
                aviso: None,
            });
            return Ok(u.trim_end_matches('/').to_string());
        }
        let inst = instalacao(cfg);
        if let Some(p) = inst.problema {
            return Err(Erro::Regra(format!("{p}. Instale em Configurações → IA.")));
        }
        let modelo = std::env::var_os("ENG_LLAMA_MODELO")
            .map(PathBuf::from)
            .or(inst.caminho_modelo.map(PathBuf::from))
            .unwrap_or_default();
        let backend = inst.backend.unwrap_or_else(|| "cpu".into());
        // tenta o backend escolhido; se a placa falhar, cai para CPU
        let mut tentativas = vec![backend.clone()];
        if backend != "cpu" {
            tentativas.push("cpu".into());
        }
        let pedido = cfg.contexto.max(CONTEXTO_MINIMO);
        let mut ultimo_erro = None;
        for b in tentativas {
            let Some(exe) = achar_executavel(cfg, &b) else {
                continue;
            };
            let gpu = b != "cpu";
            let (r, contexto) = ligar_reduzindo(&exe, &modelo, cfg, gpu, pedido, &b).await;
            match r {
                Ok((processo, url)) => {
                    let aviso = (contexto < pedido).then(|| aviso_contexto(contexto, pedido, gpu));
                    if let Some(a) = &aviso {
                        tracing::warn!("{a}");
                    }
                    *g = Some(Ligado {
                        processo: Some(processo),
                        url: url.clone(),
                        chave,
                        aviso,
                    });
                    self.marcar_uso();
                    return Ok(url);
                }
                Err(e) => {
                    tracing::warn!("llama-server ({b}) não ligou: {e}");
                    ultimo_erro = Some(e);
                }
            }
        }
        Err(ultimo_erro.unwrap_or_else(|| Erro::Regra("Motor de IA não encontrado".into())))
    }

    /// Gera uma resposta JSON no formato `esquema`.
    pub async fn gerar(
        &self,
        cfg: &ConfigIa,
        sistema: &str,
        usuario: &str,
        esquema: &Esquema,
        max_tokens: u32,
    ) -> Resultado<Geracao> {
        let url = self.garantir(cfg).await?;
        self.marcar_uso();
        let externo = cfg
            .url_externa
            .as_ref()
            .is_some_and(|u| !u.trim().is_empty());
        let mut ultimo = None;
        for tentativa in 0..2 {
            let r = if externo {
                gerar_externo(&url, cfg, sistema, usuario, esquema, max_tokens).await
            } else {
                gerar_llama(&url, sistema, usuario, esquema, max_tokens, tentativa).await
            };
            match r {
                Ok(g) => {
                    self.marcar_uso();
                    return Ok(g);
                }
                Err(e) => {
                    tracing::warn!("IA: {e}");
                    ultimo = Some(e);
                }
            }
        }
        self.marcar_uso();
        Err(ultimo.unwrap())
    }
}

pub(super) fn chave_config(cfg: &ConfigIa) -> String {
    format!(
        "{:?}|{:?}|{:?}|{}|{}",
        cfg.url_externa, cfg.modelo, cfg.backend, cfg.threads, cfg.contexto
    )
}

pub(super) fn porta_livre() -> Resultado<u16> {
    let l = std::net::TcpListener::bind("127.0.0.1:0")?;
    Ok(l.local_addr()?.port())
}

pub(super) const ILEGAL: &str = "instrução não suportada";
/// Começo do erro de quando a memória para o contexto não coube (o `garantir` tenta com menos).
pub(super) const SEM_MEMORIA: &str = "Pouca memória para a IA";
/// Menor contexto com que o Eng liga o motor (abaixo disso a pesquisa não cabe).
pub(super) const CONTEXTO_MINIMO: u32 = 2048;

/// Aviso de quando a IA ligou com menos contexto que o configurado.
/// Liga o llama-server num backend, recuando o que der: as variantes de CPU que travam
/// e o contexto que não coube na memória (pela metade, até o mínimo).
async fn ligar_reduzindo(
    exe: &Path,
    modelo: &Path,
    cfg: &ConfigIa,
    gpu: bool,
    pedido: u32,
    b: &str,
) -> (Resultado<(Child, String)>, u32) {
    let mut contexto = pedido;
    let r = loop {
        let mut r = ligar(exe, modelo, cfg, gpu, contexto).await;
        // o llama.cpp escolhe a variante de CPU pelo processador; se ela travar, fica só com as básicas
        if matches!(&r, Err(Erro::Regra(m)) if m.starts_with(ILEGAL)) && reduzir_variantes_cpu(exe)
        {
            tracing::warn!("variante de CPU do llama.cpp incompatível; usando as básicas");
            r = ligar(exe, modelo, cfg, gpu, contexto).await;
        }
        // a memória reservada para o contexto não coube: tenta com a metade
        match &r {
            Err(Erro::Regra(m)) if m.starts_with(SEM_MEMORIA) && contexto > CONTEXTO_MINIMO => {
                let menor = (contexto / 2).max(CONTEXTO_MINIMO);
                tracing::warn!("llama-server ({b}): {m}; tentando com {menor} tokens");
                contexto = menor;
            }
            _ => break r,
        }
    };
    (r, contexto)
}

pub(super) fn aviso_contexto(contexto: u32, pedido: u32, gpu: bool) -> String {
    format!(
        "Pouca memória {}: a IA ligou com {contexto} tokens de contexto em vez de {pedido}. \
         Ajuste o contexto em Configurações → IA para não ver este aviso",
        if gpu {
            "na placa de vídeo"
        } else {
            "no computador"
        }
    )
}

/// O llama-server fechou porque não conseguiu reservar a memória do contexto.
pub(super) fn faltou_memoria(log: &str) -> bool {
    log.contains("failed to allocate buffer for kv cache")
        || log.contains("failed to allocate") && log.contains("KV")
}

pub(super) fn instrucao_ilegal(st: &std::process::ExitStatus) -> bool {
    #[cfg(windows)]
    {
        st.code() == Some(0xC000_001D_u32 as i32)
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        st.signal() == Some(4)
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = st;
        false
    }
}

/// Move as variantes avançadas de CPU (AVX-512 etc.) para `desativadas/`. Devolve `true` se moveu alguma.
pub(super) fn reduzir_variantes_cpu(exe: &Path) -> bool {
    const BASICAS: [&str; 4] = ["x64", "sse42", "sandybridge", "haswell"];
    let Some(pasta) = exe.parent() else {
        return false;
    };
    let destino = pasta.join("desativadas");
    let mut moveu = false;
    for e in std::fs::read_dir(pasta).into_iter().flatten().flatten() {
        let nome = e.file_name().to_string_lossy().into_owned();
        let Some(variante) = nome
            .strip_prefix("ggml-cpu-")
            .or_else(|| nome.strip_prefix("libggml-cpu-"))
            .and_then(|r| r.split('.').next())
        else {
            continue;
        };
        if BASICAS.contains(&variante) {
            continue;
        }
        let _ = std::fs::create_dir_all(&destino);
        if std::fs::rename(e.path(), destino.join(&nome)).is_ok() {
            moveu = true;
        }
    }
    moveu
}

pub(super) async fn ligar(
    exe: &Path,
    modelo: &Path,
    cfg: &ConfigIa,
    gpu: bool,
    contexto: u32,
) -> Resultado<(Child, String)> {
    let porta = porta_livre()?;
    let threads = if cfg.threads > 0 {
        cfg.threads as usize
    } else {
        sysinfo::System::new()
            .physical_core_count()
            .unwrap_or(4)
            .clamp(1, 16)
    };
    let log = pasta_ia().join("llama-server.log");
    let _ = std::fs::create_dir_all(pasta_ia());
    let arq_log = std::fs::File::create(&log)?;
    let mut c = Command::new(exe);
    c.arg("-m")
        .arg(modelo)
        .args(["--host", "127.0.0.1", "--port", &porta.to_string()])
        .args(["-c", &contexto.to_string()])
        .args(["-t", &threads.to_string()])
        .args(["--parallel", "1"])
        .args(["-ngl", if gpu { "99" } else { "0" }])
        .current_dir(exe.parent().unwrap_or(Path::new(".")))
        .stdin(Stdio::null())
        .stdout(arq_log.try_clone()?)
        .stderr(arq_log)
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        c.creation_flags(0x0800_0000);
    }
    let mut filho = c
        .spawn()
        .map_err(|e| Erro::Regra(format!("Não consegui iniciar o motor de IA: {e}")))?;
    let url = format!("http://127.0.0.1:{porta}");
    let cliente = reqwest::Client::new();
    let inicio = Instant::now();
    // carregar um modelo grande do disco pode demorar
    while inicio.elapsed() < Duration::from_secs(300) {
        if let Ok(Some(st)) = filho.try_wait() {
            if instrucao_ilegal(&st) {
                return Err(Erro::Regra(format!(
                    "{ILEGAL}: o processador recusou uma instrução do motor de IA"
                )));
            }
            let txt = std::fs::read_to_string(&log).unwrap_or_default();
            if faltou_memoria(&txt) {
                return Err(Erro::Regra(format!(
                    "{SEM_MEMORIA}: não coube o contexto de {contexto} tokens{}. Feche outros programas \
                     ou escolha um modelo menor em Configurações → IA",
                    if gpu { " na placa de vídeo" } else { "" }
                )));
            }
            let fim: String = txt.lines().rev().take(6).collect::<Vec<_>>().join(" | ");
            return Err(Erro::Regra(format!(
                "O motor de IA fechou ao iniciar ({st}): {fim}"
            )));
        }
        if let Ok(r) = cliente
            .get(format!("{url}/health"))
            .timeout(Duration::from_secs(2))
            .send()
            .await
        {
            if r.status().is_success() {
                return Ok((filho, url));
            }
        }
        tokio::time::sleep(Duration::from_millis(400)).await;
    }
    let _ = filho.kill().await;
    Err(Erro::Regra(
        "O motor de IA demorou demais para carregar".into(),
    ))
}

pub(super) async fn gerar_llama(
    url: &str,
    sistema: &str,
    usuario: &str,
    esquema: &Esquema,
    max_tokens: u32,
    tentativa: u32,
) -> Resultado<Geracao> {
    let c = reqwest::Client::new();
    let erro = |e: reqwest::Error| Erro::Regra(format!("IA: {}", e.without_url()));
    let msgs = json!([
        { "role": "system", "content": sistema },
        { "role": "user", "content": usuario },
    ]);
    let t: Value = c
        .post(format!("{url}/apply-template"))
        .json(&json!({ "messages": msgs }))
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(erro)?
        .json()
        .await
        .map_err(erro)?;
    let prompt = t["prompt"]
        .as_str()
        .ok_or_else(|| Erro::Regra("IA: resposta sem prompt".into()))?;
    let inicio = Instant::now();
    let r: Value = c
        .post(format!("{url}/completion"))
        .json(&json!({
            "prompt": prompt,
            "grammar": esquema.gramatica(),
            "n_predict": max_tokens,
            "temperature": if tentativa == 0 { 0.4 } else { 0.2 },
            "top_p": 0.9,
            "repeat_penalty": 1.1,
            "cache_prompt": true,
        }))
        .timeout(Duration::from_secs(900))
        .send()
        .await
        .map_err(erro)?
        .json()
        .await
        .map_err(erro)?;
    if let Some(e) = r.get("error") {
        return Err(Erro::Regra(format!(
            "IA: {}",
            e["message"].as_str().unwrap_or("erro")
        )));
    }
    let texto = r["content"].as_str().unwrap_or("");
    let json = interpretar_json(texto)?;
    Ok(Geracao {
        json,
        tokens: r["tokens_predicted"].as_u64().unwrap_or(0),
        tokens_por_segundo: r["timings"]["predicted_per_second"].as_f64().unwrap_or(0.0),
        segundos: inicio.elapsed().as_secs_f64(),
    })
}

pub(super) async fn gerar_externo(
    url: &str,
    cfg: &ConfigIa,
    sistema: &str,
    usuario: &str,
    esquema: &Esquema,
    max_tokens: u32,
) -> Resultado<Geracao> {
    let c = reqwest::Client::new();
    let erro = |e: reqwest::Error| Erro::Regra(format!("IA externa: {}", e.without_url()));
    let base = if url.ends_with("/v1") {
        url.to_string()
    } else {
        format!("{url}/v1")
    };
    let instr = format!(
        "{usuario}\n\nResponda SOMENTE com um objeto JSON neste formato: {}",
        esquema.exemplo()
    );
    let inicio = Instant::now();
    let r: Value = c
        .post(format!("{base}/chat/completions"))
        .json(&json!({
            "model": cfg.modelo_externo.clone().unwrap_or_default(),
            "messages": [
                { "role": "system", "content": sistema },
                { "role": "user", "content": instr },
            ],
            "max_tokens": max_tokens,
            "temperature": 0.4,
            "response_format": { "type": "json_object" },
        }))
        .timeout(Duration::from_secs(900))
        .send()
        .await
        .map_err(erro)?
        .json()
        .await
        .map_err(erro)?;
    let texto = r["choices"][0]["message"]["content"].as_str().unwrap_or("");
    let json = interpretar_json(texto)?;
    let tokens = r["usage"]["completion_tokens"].as_u64().unwrap_or(0);
    let s = inicio.elapsed().as_secs_f64();
    Ok(Geracao {
        json,
        tokens,
        tokens_por_segundo: if s > 0.0 { tokens as f64 / s } else { 0.0 },
        segundos: s,
    })
}

/// Extrai o objeto JSON da resposta (tolera texto antes/depois e cercas ```).
pub fn interpretar_json(texto: &str) -> Resultado<Value> {
    let ini = texto.find('{');
    let fim = texto.rfind('}');
    if let (Some(i), Some(f)) = (ini, fim) {
        if f > i {
            if let Ok(v) = serde_json::from_str::<Value>(&texto[i..=f]) {
                return Ok(v);
            }
        }
    }
    Err(Erro::Regra(format!(
        "A IA não devolveu um JSON válido: {}",
        texto.chars().take(200).collect::<String>()
    )))
}
