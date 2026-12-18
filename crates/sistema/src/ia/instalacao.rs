//! A instalação: o llama.cpp e o modelo GGUF baixados para a pasta da IA, e o que está instalado.
//!
//! **Aproveitar o que o outro produto já baixou (ADR 0040).** O Eng Comercial e o Eng ERP guardam
//! a IA cada um na sua pasta (`%LOCALAPPDATA%\Eng\ia`, `%LOCALAPPDATA%\Eng ERP\ia`). Com
//! [`ConfigIa::aproveitar_outros`] ligado (o padrão), antes de baixar qualquer coisa o produto
//! procura o mesmo modelo e o mesmo motor na pasta do outro e, se achar, usa o arquivo de lá: os
//! vários GB do modelo ficam uma vez só no disco. Nada é copiado nem movido; se o arquivo do outro
//! sumir, a tela volta a mostrar "não instalado" e oferece baixar.

use super::*;
use crate::config::ModeloHf;

/// Pasta da IA deste produto (`%LOCALAPPDATA%\Eng\ia` no Comercial, `…\Eng ERP\ia` no ERP)
pub fn pasta_ia() -> PathBuf {
    pasta_base().join("ia")
}

/// As pastas da IA dos outros produtos instalados neste computador (só as que existem), com o nome
/// de cada produto. Ficam ao lado da pasta de dados deste (`%LOCALAPPDATA%\<produto>\ia`).
pub fn pastas_ia_dos_outros() -> Vec<(String, PathBuf)> {
    pastas_ia_ao_lado(&pasta_base(), eng_protocolo::identidade::atual().irmaos)
}

/// As pastas `<ao lado de base>\<irmão>\ia` que existem.
fn pastas_ia_ao_lado(base: &Path, irmaos: &[&str]) -> Vec<(String, PathBuf)> {
    let Some(acima) = base.parent().map(Path::to_path_buf) else {
        return Vec::new();
    };
    irmaos
        .iter()
        .map(|nome| (nome.to_string(), acima.join(nome).join("ia")))
        .filter(|(_, p)| p.is_dir())
        .collect()
}

/// Onde o arquivo do modelo fica dentro de uma pasta de IA (a deste produto ou a de outro).
fn caminho_modelo_em(ia: &Path, m: &Modelo) -> PathBuf {
    let nome = m.arquivo.rsplit('/').next().unwrap_or(&m.arquivo);
    if m.origem == "lista" {
        return ia.join("modelos").join(nome);
    }
    // do Hugging Face: uma pasta por repositório (arquivos de mesmo nome em repositórios diferentes)
    ia.join("modelos")
        .join("hf")
        .join(m.repo.replace('/', "__"))
        .join(nome)
}

/// O arquivo do modelo que existe agora: o deste produto ou, se ele não tem e a configuração deixa,
/// o de outro produto. Devolve o caminho e, quando é de outro, o nome do produto.
pub fn achar_modelo(cfg: &ConfigIa, m: &Modelo) -> Option<(PathBuf, Option<String>)> {
    let proprio = caminho_modelo(m);
    if proprio.is_file() {
        return Some((proprio, None));
    }
    if !cfg.aproveitar_outros {
        return None;
    }
    pastas_ia_dos_outros().into_iter().find_map(|(nome, ia)| {
        let c = caminho_modelo_em(&ia, m);
        c.is_file().then_some((c, Some(nome)))
    })
}

/// O `llama-server` do motor `backend`: o deste produto ou, se ele não tem e a configuração
/// deixa, o de outro produto.
pub fn achar_executavel(cfg: &ConfigIa, backend: &str) -> Option<PathBuf> {
    executavel(backend).or_else(|| {
        if !cfg.aproveitar_outros || std::env::var_os("ENG_LLAMA_SERVER").is_some() {
            return None;
        }
        pastas_ia_dos_outros()
            .into_iter()
            .find_map(|(_, ia)| procurar(&ia.join("llama").join(backend), nome_server()))
    })
}

/// Um modelo que outro produto já baixou e que este pode usar sem baixar de novo.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ModeloDeOutro {
    /// O modelo (os do Hugging Face vêm com o id que este produto passa a usar).
    pub modelo: Modelo,
    /// Nome do produto que baixou ("Eng", "Eng ERP").
    pub produto: String,
    /// Caminho do arquivo.
    pub caminho: String,
}

/// Os modelos baixados pelos outros produtos: os da lista do Eng (pelo nome do arquivo) e os do
/// Hugging Face (pela pasta do repositório). Arquivo que não começa com "GGUF" fica de fora.
pub fn modelos_dos_outros(cfg: &ConfigIa) -> Vec<ModeloDeOutro> {
    modelos_nas_pastas(cfg, pastas_ia_dos_outros())
}

/// Os modelos válidos nas pastas de IA dadas (produto, pasta).
fn modelos_nas_pastas(cfg: &ConfigIa, pastas: Vec<(String, PathBuf)>) -> Vec<ModeloDeOutro> {
    let mut achados = Vec::new();
    for (produto, ia) in pastas {
        let pasta = ia.join("modelos");
        for m in modelos(cfg).into_iter().filter(|m| m.origem == "lista") {
            let c = caminho_modelo_em(&ia, &m);
            if gguf_valido(&c) {
                achados.push(ModeloDeOutro {
                    modelo: m,
                    produto: produto.clone(),
                    caminho: c.display().to_string(),
                });
            }
        }
        for repo in std::fs::read_dir(pasta.join("hf"))
            .into_iter()
            .flatten()
            .flatten()
        {
            let nome_repo = repo.file_name().to_string_lossy().replace("__", "/");
            for arq in std::fs::read_dir(repo.path())
                .into_iter()
                .flatten()
                .flatten()
            {
                let c = arq.path();
                let arquivo = arq.file_name().to_string_lossy().into_owned();
                if !arquivo.ends_with(".gguf") || !gguf_valido(&c) {
                    continue;
                }
                let tamanho_bytes = arq.metadata().map(|m| m.len()).unwrap_or(0);
                let h = ModeloHf {
                    repo: nome_repo.clone(),
                    arquivo,
                    tamanho_bytes,
                };
                achados.push(ModeloDeOutro {
                    modelo: modelo_hf(&h),
                    produto: produto.clone(),
                    caminho: c.display().to_string(),
                });
            }
        }
    }
    achados
}

/// Passa a usar um modelo que outro produto já baixou: os do Hugging Face entram na lista deste
/// produto; o modelo escolhido fica `modelo_id`. Não baixa nem copia nada.
pub fn usar_modelo_de_outro(cfg: &mut ConfigIa, modelo_id: &str) -> Resultado<Modelo> {
    let achado = modelos_dos_outros(cfg)
        .into_iter()
        .find(|a| a.modelo.id == modelo_id)
        .ok_or_else(|| {
            Erro::validacao("modelo", "Esse modelo não está na pasta do outro programa")
        })?;
    if achado.modelo.origem != "lista" && modelo(cfg, modelo_id).is_none() {
        cfg.modelos_hf.push(ModeloHf {
            repo: achado.modelo.repo.clone(),
            arquivo: achado.modelo.arquivo.clone(),
            tamanho_bytes: achado.modelo.tamanho_bytes,
        });
    }
    cfg.aproveitar_outros = true;
    cfg.modelo = Some(modelo_id.to_string());
    Ok(achado.modelo)
}

/// O arquivo existe e começa com a marca "GGUF" (sem apagar nada, ao contrário de [`validar_gguf`]).
fn gguf_valido(p: &Path) -> bool {
    let mut cab = [0u8; 4];
    std::fs::File::open(p)
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut cab))
        .is_ok()
        && &cab == b"GGUF"
}

pub(crate) fn pasta_llama(backend: &str) -> PathBuf {
    pasta_ia().join("llama").join(backend)
}

/// Onde o arquivo do modelo fica na pasta deste produto (é para lá que ele é baixado).
pub fn caminho_modelo(m: &Modelo) -> PathBuf {
    caminho_modelo_em(&pasta_ia(), m)
}

pub(super) fn nome_server() -> &'static str {
    if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    }
}

pub(super) fn procurar(pasta: &Path, nome: &str) -> Option<PathBuf> {
    let rd = std::fs::read_dir(pasta).ok()?;
    let mut subpastas = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            subpastas.push(p);
        } else if p.file_name().and_then(|n| n.to_str()) == Some(nome) {
            return Some(p);
        }
    }
    subpastas.into_iter().find_map(|s| procurar(&s, nome))
}

/// Executável do `llama-server` para o backend (ou o de CPU, se aquele não existir).
pub fn executavel(backend: &str) -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("ENG_LLAMA_SERVER") {
        return Some(PathBuf::from(p));
    }
    procurar(&pasta_llama(backend), nome_server())
}

/// Pacotes do llama.cpp para o backend.
pub(super) fn pacotes_llama(cfg: &ConfigIa, backend: &str) -> Vec<String> {
    let v = &cfg.versao_llama;
    let base = cfg.url_llama.trim_end_matches('/');
    if !cfg!(windows) {
        return vec![format!("{base}/{v}/llama-{v}-bin-ubuntu-x64.tar.gz")];
    }
    match backend {
        "cuda" => vec![
            format!("{base}/{v}/llama-{v}-bin-win-cuda-12.4-x64.zip"),
            format!("{base}/{v}/cudart-llama-bin-win-cuda-12.4-x64.zip"),
        ],
        "vulkan" => vec![format!("{base}/{v}/llama-{v}-bin-win-vulkan-x64.zip")],
        _ => vec![format!("{base}/{v}/llama-{v}-bin-win-cpu-x64.zip")],
    }
}

/// URL de download do modelo.
pub fn url_modelo(cfg: &ConfigIa, m: &Modelo) -> String {
    format!(
        "{}/{}/resolve/main/{}?download=true",
        cfg.url_modelos.trim_end_matches('/'),
        m.repo,
        m.arquivo
    )
}

/// Cliente HTTP com o nome do Eng no `User-Agent` e tempos de espera curtos (downloads e consultas).
pub fn http() -> Resultado<reqwest::Client> {
    // F28-R01: no Windows, o TLS do Windows (os sites do governo e o antivírus que inspeciona o HTTPS); o mesmo de
    // `rede::construtor`, escrito aqui para a IA não depender do módulo da rede
    let b = reqwest::Client::builder();
    #[cfg(windows)]
    let b = b.use_native_tls();
    b
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(90))
        .user_agent(format!("Eng/{}", crate::VERSAO))
        .build()
        .map_err(|e| Erro::Regra(format!("HTTP: {e}")))
}

/// Download com retomada. O progresso é somado em `tarefa` (que já deve ter o total).
pub async fn baixar(url: &str, destino: &Path, tarefa: &Trabalho) -> Resultado<()> {
    if let Some(p) = destino.parent() {
        tokio::fs::create_dir_all(p).await?;
    }
    let parcial = destino.with_extension("parcial");
    let cliente = http()?;
    let mut tentativas = 0u64;
    let base = tarefa.ver().feito;
    loop {
        let ja = std::fs::metadata(&parcial).map(|m| m.len()).unwrap_or(0);
        tarefa.avancar(base);
        let mut req = cliente.get(url);
        if ja > 0 {
            req = req.header("Range", format!("bytes={ja}-"));
        }
        let r =
            async {
                let mut r = req
                    .send()
                    .await
                    .map_err(|e| Erro::Regra(format!("Download falhou: {}", e.without_url())))?;
                if r.status() == reqwest::StatusCode::RANGE_NOT_SATISFIABLE {
                    return Ok(()); // já completo
                }
                if !r.status().is_success() {
                    return Err(Erro::Regra(format!(
                        "Download de {} respondeu {}",
                        url.split('?').next().unwrap_or(url),
                        r.status()
                    )));
                }
                let retomando = r.status() == reqwest::StatusCode::PARTIAL_CONTENT;
                let mut f = tokio::fs::OpenOptions::new()
                    .create(true)
                    .write(true)
                    .append(retomando)
                    .truncate(!retomando)
                    .open(&parcial)
                    .await?;
                if retomando {
                    tarefa.somar(ja);
                }
                while let Some(c) = r.chunk().await.map_err(|e| {
                    Erro::Regra(format!("Download interrompido: {}", e.without_url()))
                })? {
                    if tarefa.cancelado() {
                        return Err(Erro::Regra("Instalação cancelada".into()));
                    }
                    f.write_all(&c).await?;
                    tarefa.somar(c.len() as u64);
                }
                f.flush().await?;
                Ok(())
            }
            .await;
        match r {
            Ok(()) => break,
            Err(e) if tentativas < 5 && !tarefa.cancelado() => {
                tentativas += 1;
                tracing::warn!("{e}; nova tentativa em {}s", tentativas * 3);
                tokio::time::sleep(Duration::from_secs(tentativas * 3)).await;
            }
            Err(e) => return Err(e),
        }
    }
    tokio::fs::rename(&parcial, destino).await?;
    Ok(())
}

/// Tamanho remoto (HEAD), para mostrar progresso real.
pub async fn tamanho_remoto(url: &str) -> Option<u64> {
    let r = http().ok()?.head(url).send().await.ok()?;
    r.headers()
        .get(reqwest::header::CONTENT_LENGTH)?
        .to_str()
        .ok()?
        .parse()
        .ok()
        .filter(|n| *n > 0)
}

pub(crate) fn extrair(arquivo: &Path, destino: &Path) -> Resultado<()> {
    std::fs::create_dir_all(destino)?;
    let nome = arquivo.to_string_lossy().to_lowercase();
    if nome.ends_with(".zip") {
        let f = std::fs::File::open(arquivo)?;
        let mut z = zip::ZipArchive::new(f).map_err(|e| Erro::Io(format!("zip inválido: {e}")))?;
        z.extract(destino)
            .map_err(|e| Erro::Io(format!("não consegui extrair: {e}")))?;
    } else {
        let f = std::fs::File::open(arquivo)?;
        let gz = flate2::read::GzDecoder::new(f);
        tar::Archive::new(gz).unpack(destino)?;
    }
    Ok(())
}

/// Completa o llama.cpp (pacotes que faltam) e baixa o modelo. O motor em si, quando ainda não
/// existe, é instalado antes por `componentes::instalar_motor_ia` (quem chama cuida disso).
pub async fn instalar(
    cfg: &ConfigIa,
    modelo_id: &str,
    backend: &str,
    tarefa: &Trabalho,
) -> Resultado<()> {
    let m = modelo(cfg, modelo_id)
        .ok_or_else(|| Erro::validacao("modelo", format!("Modelo desconhecido: {modelo_id}")))?;
    let m = &m;
    let backend = match backend {
        "cuda" | "vulkan" | "cpu" => backend,
        _ => return Err(Erro::validacao("backend", "Use cpu, vulkan ou cuda")),
    };
    let pacotes = pacotes_a_instalar(cfg, backend);
    let downloads = pasta_ia().join("downloads");
    tokio::fs::create_dir_all(&downloads).await?;

    let destino_modelo = caminho_modelo(m);
    // o modelo já baixado por outro produto vale (ADR 0040): não baixa de novo
    let ja_existe = achar_modelo(cfg, m);
    let precisa_modelo = ja_existe.is_none();
    let mut faltando: Vec<(String, String)> = Vec::new();
    for (b, u) in &pacotes {
        let proprio_ok =
            executavel_instalado(b).is_some() && (!u.contains("cudart") || cudart_instalado());
        let do_outro = executavel_instalado(b).is_none() && achar_executavel(cfg, b).is_some();
        if !proprio_ok && !do_outro {
            faltando.push((b.clone(), u.clone()));
        }
    }

    // tamanho total para a barra de progresso
    tarefa.etapa("Calculando o tamanho do download", 0, "bytes");
    let mut total = 0;
    for (_, u) in &faltando {
        total += tamanho_remoto(u).await.unwrap_or(30_000_000);
    }
    if precisa_modelo {
        total += tamanho_remoto(&url_modelo(cfg, m))
            .await
            .unwrap_or(m.tamanho_bytes);
    }
    crate::disco::exigir(&pasta_base(), total, "baixar a IA local")?;

    tarefa.etapa("Baixando o motor de IA (llama.cpp)", total, "bytes");
    baixar_pacotes(&faltando, &downloads, tarefa).await?;
    if achar_executavel(cfg, backend).is_none() {
        return Err(Erro::Regra(
            "O pacote do llama.cpp não trouxe o llama-server".into(),
        ));
    }
    #[cfg(unix)]
    if let Some(p) = executavel_instalado(backend) {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755));
    }

    if precisa_modelo {
        tarefa_texto(
            tarefa,
            format!(
                "Baixando o modelo {} ({})",
                m.nome,
                crate::disco::gb(m.tamanho_bytes)
            ),
        );
        baixar(&url_modelo(cfg, m), &destino_modelo, tarefa).await?;
        validar_gguf(&destino_modelo)?;
    }
    Ok(())
}

/// Os pacotes do llama.cpp: o do backend + o de CPU (reserva caso o driver da placa falhe).
fn pacotes_a_instalar(cfg: &ConfigIa, backend: &str) -> Vec<(String, String)> {
    let mut pacotes: Vec<(String, String)> = pacotes_llama(cfg, backend)
        .into_iter()
        .map(|u| (backend.to_string(), u))
        .collect();
    if backend != "cpu" && cfg!(windows) {
        pacotes.extend(
            pacotes_llama(cfg, "cpu")
                .into_iter()
                .map(|u| ("cpu".into(), u)),
        );
    }
    pacotes
}

/// Baixa e extrai os pacotes que faltam, cada um na pasta do seu backend.
async fn baixar_pacotes(
    faltando: &[(String, String)],
    downloads: &Path,
    tarefa: &Trabalho,
) -> Resultado<()> {
    for (b, u) in faltando {
        let nome = u.rsplit('/').next().unwrap_or("pacote");
        let arq = downloads.join(nome);
        tarefa_texto(tarefa, format!("Baixando {nome}"));
        baixar(u, &arq, tarefa).await?;
        tarefa_texto(tarefa, format!("Extraindo {nome}"));
        let destino = pasta_llama(b);
        let a = arq.clone();
        tokio::task::spawn_blocking(move || extrair(&a, &destino))
            .await
            .map_err(|e| Erro::Io(e.to_string()))??;
        let _ = tokio::fs::remove_file(&arq).await;
    }
    Ok(())
}

pub(super) fn tarefa_texto(t: &Trabalho, s: String) {
    let p = t.ver();
    t.etapa(s, p.total, &p.unidade);
    t.avancar(p.feito);
}

/// O `llama-server` do motor `backend` (cpu, cuda, vulkan), se já está instalado.
pub fn executavel_instalado(backend: &str) -> Option<PathBuf> {
    procurar(&pasta_llama(backend), nome_server())
}

pub(super) fn cudart_instalado() -> bool {
    ["cudart64_12.dll", "cudart64_13.dll", "cudart64_14.dll"]
        .iter()
        .any(|n| procurar(&pasta_llama("cuda"), n).is_some())
}

pub(super) fn validar_gguf(p: &Path) -> Resultado<()> {
    let mut cab = [0u8; 4];
    let ok = std::fs::File::open(p)
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut cab))
        .is_ok()
        && &cab == b"GGUF";
    if !ok {
        let _ = std::fs::remove_file(p);
        return Err(Erro::Regra(
            "O arquivo do modelo baixado é inválido. Tente instalar de novo.".into(),
        ));
    }
    Ok(())
}

/// Situação da instalação conforme a configuração.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Instalacao {
    /// Motor e modelo prontos para ligar.
    pub instalado: bool,
    /// Modelo instalado.
    pub modelo: Option<Modelo>,
    /// Motor instalado.
    pub backend: Option<String>,
    /// Usa um servidor externo (Ollama, LM Studio…)
    pub externo: bool,
    /// Caminho do arquivo do modelo.
    pub caminho_modelo: Option<String>,
    /// O produto de onde vem o modelo, quando ele foi baixado por outro ("Eng", "Eng ERP").
    pub modelo_de: Option<String>,
    /// Caminho do `llama-server`
    pub executavel: Option<String>,
    /// O que falta, quando não está pronto.
    pub problema: Option<String>,
}

/// A IA pode ser usada agora (instalada, ou um servidor externo configurado)?
pub fn disponivel(cfg: &ConfigIa) -> bool {
    instalacao(cfg).problema.is_none()
}

/// Situação da instalação conforme a configuração.
pub fn instalacao(cfg: &ConfigIa) -> Instalacao {
    if let Some(u) = cfg.url_externa.as_ref().filter(|u| !u.trim().is_empty()) {
        return Instalacao {
            instalado: true,
            modelo: None,
            backend: Some(format!("externo ({u})")),
            externo: true,
            caminho_modelo: None,
            modelo_de: None,
            executavel: None,
            problema: None,
        };
    }
    let m = cfg.modelo.as_deref().and_then(|id| modelo(cfg, id));
    let backend = cfg.backend.clone().unwrap_or_else(|| "cpu".into());
    let exe = achar_executavel(cfg, &backend).or_else(|| achar_executavel(cfg, "cpu"));
    // o arquivo que existe (deste produto ou de outro); se nenhum, o caminho onde seria baixado
    let achado = m.as_ref().and_then(|m| achar_modelo(cfg, m));
    let modelo_de = achado.as_ref().and_then(|(_, de)| de.clone());
    let caminho = achado
        .map(|(c, _)| c)
        .or_else(|| m.as_ref().map(caminho_modelo));
    let modelo_ok = std::env::var_os("ENG_LLAMA_MODELO").is_some()
        || caminho.as_ref().is_some_and(|c| c.is_file());
    let problema = if m.is_none() {
        Some("A IA ainda não foi instalada".to_string())
    } else if exe.is_none() {
        Some("O motor de IA (llama.cpp) não foi encontrado".into())
    } else if !modelo_ok {
        Some("O arquivo do modelo não foi encontrado".into())
    } else {
        None
    };
    Instalacao {
        instalado: problema.is_none(),
        modelo: m,
        backend: Some(backend),
        externo: false,
        caminho_modelo: caminho.map(|c| c.display().to_string()),
        modelo_de,
        executavel: exe.map(|e| e.display().to_string()),
        problema,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Grava um arquivo com a marca GGUF (o resto não importa para achar o modelo).
    fn gguf(p: &Path) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, b"GGUF0000").unwrap();
    }

    #[test]
    fn acha_os_modelos_que_o_outro_produto_baixou() {
        let raiz = std::env::temp_dir().join(format!("eng-ia-irmaos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        let erp = raiz.join("Eng ERP");
        let comercial_ia = raiz.join("Eng").join("ia");
        let cfg = ConfigIa::default();
        let da_lista = modelos(&cfg)
            .into_iter()
            .find(|m| m.origem == "lista")
            .unwrap();
        gguf(&caminho_modelo_em(&comercial_ia, &da_lista));
        gguf(&comercial_ia.join("modelos/hf/dono__repo-GGUF/repo-Q4_K_M.gguf"));
        // arquivo pela metade (sem a marca) não conta
        std::fs::write(
            comercial_ia.join("modelos/hf/dono__repo-GGUF/quebrado.gguf"),
            b"xx",
        )
        .unwrap();

        // o ERP olha ao lado da pasta dele
        let pastas = pastas_ia_ao_lado(&erp, &["Eng", "Outro"]);
        assert_eq!(pastas.len(), 1, "só a pasta que existe");
        let achados = modelos_nas_pastas(&cfg, pastas);
        assert_eq!(achados.len(), 2);
        assert!(achados.iter().all(|a| a.produto == "Eng"));
        assert!(achados.iter().any(|a| a.modelo.id == da_lista.id));
        let hf = achados.iter().find(|a| a.modelo.origem != "lista").unwrap();
        assert_eq!(hf.modelo.repo, "dono/repo-GGUF");
        assert_eq!(hf.modelo.arquivo, "repo-Q4_K_M.gguf");
        let _ = std::fs::remove_dir_all(&raiz);
    }
}
