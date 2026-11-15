//! PostgreSQL embutido: o instalador traz um PostgreSQL portátil em `<pasta do Eng>\pgsql`.
//! Na primeira abertura o Eng cria o banco em `%LOCALAPPDATA%\Eng\pg-dados` (com `initdb`),
//! gera uma senha aleatória para o usuário `postgres` e passa a ligar/desligar o servidor.
//!
//! O servidor escuta só em 127.0.0.1 na porta 5433, para não brigar com outro PostgreSQL
//! da máquina (que normalmente usa a 5432).

use crate::config::ConfigConexao;
use eng_plataforma::erro::{Erro, Resultado};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use ts_rs::TS;

/// Porta padrão do PostgreSQL embutido do Eng Comercial (o ERP usa outra: veja [`porta_padrao`]).
pub const PORTA_PADRAO: u16 = eng_protocolo::identidade::COMERCIAL.porta_pg;

/// Porta do PostgreSQL embutido deste produto (5433 no Comercial, 5434 no ERP — ADR 0040).
pub fn porta_padrao() -> u16 {
    eng_protocolo::identidade::atual().porta_pg
}
const USUARIO: &str = "postgres";
/// STATUS_DLL_NOT_FOUND: falta o Visual C++ Redistributable.
const SEM_DLL: i32 = 0xC000_0135_u32 as i32;
/// STATUS_DLL_INIT_FAILED: o Windows encerrou o processo antes de começar (permissão).
const FALHA_INICIO_DLL: i32 = 0xC000_0142_u32 as i32;
/// Linha que o Eng grava no log a cada partida: o diagnóstico só olha o que vem depois dela.
const MARCA_PARTIDA: &str = "--- Eng: ligando o PostgreSQL";

fn exe(nome: &str) -> String {
    if cfg!(windows) {
        format!("{nome}.exe")
    } else {
        nome.to_string()
    }
}

fn bin(base_pg: &Path, nome: &str) -> PathBuf {
    base_pg.join("bin").join(exe(nome))
}

/// Pasta do PostgreSQL embutido (contém `bin\postgres.exe`), se existir.
/// Ordem: `ENG_PG_DIR`, `<exe>\pgsql`, `<exe>\..\pgsql` (para a CLI em `cli\`).
pub fn pasta_pg() -> Option<PathBuf> {
    let candidatos: Vec<PathBuf> = match std::env::var_os("ENG_PG_DIR") {
        Some(p) => vec![PathBuf::from(p)],
        None => {
            let exe = std::env::current_exe().ok()?;
            let dir = exe.parent()?.to_path_buf();
            vec![dir.join("pgsql"), dir.parent()?.join("pgsql")]
        }
    };
    candidatos
        .into_iter()
        .find(|p| bin(p, "postgres").is_file())
}

/// Caminho do `pg_dump` (backup)
pub fn pg_dump(base_pg: &Path) -> PathBuf {
    bin(base_pg, "pg_dump")
}

/// `%LOCALAPPDATA%\Eng` no Comercial, `%LOCALAPPDATA%\Eng ERP` no ERP (ou `ENG_DADOS_DIR`): dados do banco, log, credencial, IA, Receita.
pub fn pasta_base() -> PathBuf {
    match std::env::var_os("ENG_DADOS_DIR") {
        Some(p) => PathBuf::from(p),
        None => dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(eng_protocolo::identidade::atual().pasta_dados),
    }
}

/// Situação do disco onde ficam o banco e os dados do Eng.
pub fn situacao_disco() -> Option<crate::disco::SituacaoDisco> {
    crate::disco::situacao_em(&pasta_base())
}

fn pasta_dados(base: &Path) -> PathBuf {
    base.join("pg-dados")
}

fn arquivo_log(base: &Path) -> PathBuf {
    base.join("pg-erro.log")
}

fn sem_janela(c: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    let _ = c;
}

/// Opções do servidor. Vão na linha de comando (não no postgresql.conf), para valerem
/// mesmo num banco criado por uma versão anterior.
fn argumentos_servidor(base: &Path, porta: u16) -> Vec<std::ffi::OsString> {
    let mut a: Vec<std::ffi::OsString> = vec![
        "-D".into(),
        pasta_dados(base).into_os_string(),
        "-p".into(),
        porta.to_string().into(),
    ];
    for o in [
        "listen_addresses=127.0.0.1",
        "max_connections=40",
        "shared_buffers=128MB",
        "log_line_prefix=%m [%p] ",
        "log_min_messages=warning",
    ] {
        a.push("-c".into());
        a.push(o.into());
    }
    // Linux (testes): o socket fica na pasta do Eng, sem precisar de /var/run
    if cfg!(unix) {
        a.push("-c".into());
        a.push(format!("unix_socket_directories={}", base.display()).into());
    }
    a
}

/// Processo do PostgreSQL embutido que ligamos. No Windows ele roda com token restrito
/// (`processo_restrito`): o `postgres.exe` não aceita rodar como administrador.
pub struct Processo(Interno);

enum Interno {
    #[cfg_attr(windows, allow(dead_code))]
    Filho(Child),
    #[cfg(windows)]
    Restrito(crate::processo_restrito::Restrito),
    /// Ligado pelo `pg_ctl` (reserva): sem processo em mãos.
    #[cfg(windows)]
    PgCtl,
}

/// Como o processo saiu (o mesmo que `ExitStatus::code`).
pub struct Saida(Option<i32>);

impl Saida {
    /// Código de saída do processo.
    pub fn code(&self) -> Option<i32> {
        self.0
    }
}

impl Processo {
    /// O processo já terminou? (sem esperar)
    pub fn try_wait(&mut self) -> std::io::Result<Option<Saida>> {
        match &mut self.0 {
            Interno::Filho(c) => Ok(c.try_wait()?.map(|st| Saida(st.code()))),
            #[cfg(windows)]
            Interno::Restrito(r) => Ok(r.try_wait()?.map(|c| Saida(Some(c as i32)))),
            #[cfg(windows)]
            Interno::PgCtl => Ok(Some(Saida(None))),
        }
    }

    /// Encerra o processo.
    pub fn kill(&mut self) -> std::io::Result<()> {
        match &mut self.0 {
            Interno::Filho(c) => c.kill(),
            #[cfg(windows)]
            Interno::Restrito(r) => r.kill(),
            #[cfg(windows)]
            Interno::PgCtl => Ok(()),
        }
    }
}

/// Reserva no Windows: `pg_ctl start` (o pg_ctl tira os poderes de administrador sozinho).
/// O processo fica com o pg_ctl, então para o vigia ele conta como "não é nosso": se cair,
/// o vigia religa pela porta. Opções sem espaço (o pg_ctl monta a linha por `cmd /c`).
#[cfg(windows)]
fn ligar_pelo_pg_ctl(base_pg: &Path, base: &Path, porta: u16) -> Resultado<Processo> {
    let opcoes = format!(
        "-p {porta} -c listen_addresses=127.0.0.1 -c max_connections=40 -c shared_buffers=128MB -c log_min_messages=warning"
    );
    let mut c = Command::new(bin(base_pg, "pg_ctl"));
    c.arg("start")
        .arg("-D")
        .arg(pasta_dados(base))
        .arg("-l")
        .arg(arquivo_log(base))
        .args(["-w", "-t", "90", "-o", &opcoes])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    sem_janela(&mut c);
    let st = c.status()?;
    if !st.success() {
        return Err(Erro::Regra(format!(
            "O PostgreSQL embutido não ligou (pg_ctl {:?}). Veja {}",
            st.code(),
            arquivo_log(base).display()
        )));
    }
    Ok(Processo(Interno::PgCtl))
}

/// Liga o servidor (sem esperar ficar pronto).
fn ligar_servidor(base_pg: &Path, base: &Path, porta: u16) -> Resultado<Processo> {
    std::fs::create_dir_all(base)?;
    {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(arquivo_log(base))?;
        let _ = writeln!(
            f,
            "{MARCA_PARTIDA} {} (Eng {}) ---",
            crate::db::agora().format("%Y-%m-%d %H:%M:%S"),
            crate::VERSAO
        );
    }
    let args = argumentos_servidor(base, porta);
    #[cfg(windows)]
    {
        let mut r = crate::processo_restrito::Restrito::iniciar(
            &bin(base_pg, "postgres"),
            &args,
            &arquivo_log(base),
        )?;
        // morreu logo ao nascer (ex.: 0xC0000142 por permissão do Windows)? reserva: o pg_ctl,
        // que liga o servidor do jeito do próprio PostgreSQL
        for _ in 0..15 {
            match r.try_wait()? {
                None => std::thread::sleep(std::time::Duration::from_millis(100)),
                Some(codigo) => {
                    tracing::warn!(
                        "PostgreSQL com token restrito saiu na partida (código {:#x}); tentando pelo pg_ctl",
                        codigo
                    );
                    return ligar_pelo_pg_ctl(base_pg, base, porta);
                }
            }
        }
        Ok(Processo(Interno::Restrito(r)))
    }
    #[cfg(not(windows))]
    {
        let log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(arquivo_log(base))?;
        let mut c = Command::new(bin(base_pg, "postgres"));
        c.args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::from(log));
        sem_janela(&mut c);
        Ok(Processo(Interno::Filho(c.spawn()?)))
    }
}

fn erro_do_log(base: &Path) -> String {
    let log = std::fs::read_to_string(arquivo_log(base)).unwrap_or_default();
    // só a partida mais recente: linhas antigas (de outra versão, de outro dia) enganam
    let recente = log.rsplit(MARCA_PARTIDA).next().unwrap_or("");
    recente
        .lines()
        .rev()
        .find(|l| l.contains("FATAL") || l.contains("PANIC") || l.contains("ERROR"))
        .map(|l| l.chars().take(300).collect())
        .unwrap_or_default()
}

fn explicar_saida(codigo: Option<i32>, base: &Path) -> Erro {
    if codigo == Some(SEM_DLL) {
        return Erro::Regra(
            "O banco de dados não abriu porque falta o Microsoft Visual C++ Redistributable 2015-2022 (x64). \
             Instale em https://aka.ms/vs/17/release/vc_redist.x64.exe e abra o Eng de novo."
                .into(),
        );
    }
    if codigo == Some(FALHA_INICIO_DLL) {
        return Erro::Regra(
            "O Windows não deixou o banco de dados iniciar (código 0xC0000142, permissão). \
             Feche o Eng e abra pelo atalho, sem \"Executar como administrador\"; se continuar, \
             mande o arquivo de log do Eng para o suporte."
                .into(),
        );
    }
    let log = erro_do_log(base);
    Erro::Regra(format!(
        "O PostgreSQL embutido parou (código {}). {}",
        codigo.map_or("desconhecido".into(), |c| c.to_string()),
        if log.is_empty() {
            format!("Veja {}", arquivo_log(base).display())
        } else {
            log
        }
    ))
}

/// Há alguém escutando nesta porta local?
pub async fn porta_aberta(porta: u16) -> bool {
    tokio::time::timeout(
        Duration::from_millis(500),
        tokio::net::TcpStream::connect(("127.0.0.1", porta)),
    )
    .await
    .map(|r| r.is_ok())
    .unwrap_or(false)
}

/// O servidor aceita conexões? (Porta aberta não basta: logo depois de ligar ele ainda
/// responde "the database system is starting up".)
async fn aceita_conexao(conexao: &ConfigConexao) -> bool {
    use sqlx::{ConnectOptions, Connection};
    let opts = sqlx::postgres::PgConnectOptions::new()
        .host(&conexao.host)
        .port(conexao.porta)
        .username(&conexao.usuario)
        .password(&conexao.senha)
        .database("postgres")
        .disable_statement_logging();
    match tokio::time::timeout(Duration::from_secs(3), opts.connect()).await {
        Ok(Ok(c)) => {
            c.close().await.ok();
            true
        }
        _ => false,
    }
}

/// Espera o servidor aceitar conexões, ou o processo morrer.
async fn esperar(
    filho: &mut Processo,
    conexao: &ConfigConexao,
    base: &Path,
    limite: Duration,
) -> Resultado<()> {
    let inicio = Instant::now();
    loop {
        if porta_aberta(conexao.porta).await && aceita_conexao(conexao).await {
            return Ok(());
        }
        if let Some(st) = filho.try_wait()? {
            return Err(explicar_saida(st.code(), base));
        }
        if inicio.elapsed() > limite {
            return Err(Erro::Regra(format!(
                "O PostgreSQL embutido não respondeu em {}s. Veja {}",
                limite.as_secs(),
                arquivo_log(base).display()
            )));
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
}

pub(crate) fn senha_aleatoria() -> Resultado<String> {
    const ALFABETO: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz23456789";
    let mut bytes = [0u8; 24];
    getrandom::getrandom(&mut bytes).map_err(|e| Erro::Io(e.to_string()))?;
    Ok(bytes
        .iter()
        .map(|b| ALFABETO[*b as usize % ALFABETO.len()] as char)
        .collect())
}

/// Credencial guardada junto dos dados, para sobreviver a uma reinstalação do Eng.
/// Arquivo próprio do PostgreSQL (`pg-credencial.toml`).
#[derive(serde::Serialize, serde::Deserialize, TS)]
struct Credencial {
    porta: u16,
    senha: String,
}

fn caminho_credencial(base: &Path) -> PathBuf {
    base.join("pg-credencial.toml")
}

fn ler_credencial(base: &Path) -> Option<Credencial> {
    toml::from_str(&std::fs::read_to_string(caminho_credencial(base)).ok()?).ok()
}

fn gravar_credencial(base: &Path, c: &Credencial) -> Resultado<()> {
    let txt = toml::to_string(c).map_err(|e| Erro::Io(e.to_string()))?;
    std::fs::write(caminho_credencial(base), txt)?;
    Ok(())
}

/// Resultado de `garantir`: a conexão a usar e o processo, se fomos nós que o abrimos.
pub struct Embutido {
    /// A conexão a usar.
    pub conexao: ConfigConexao,
    /// O processo do PostgreSQL, se fomos nós que o ligamos.
    pub processo: Option<Processo>,
    /// Pasta do PostgreSQL embutido.
    pub pasta_pg: PathBuf,
}

fn conexao_local(porta: u16, senha: String) -> ConfigConexao {
    ConfigConexao {
        host: "127.0.0.1".into(),
        porta,
        usuario: USUARIO.into(),
        senha,
        banco: eng_protocolo::identidade::atual().banco.into(),
    }
}

/// Garante o PostgreSQL embutido de pé: cria o banco na primeira vez, liga se estiver parado.
/// `etapa` recebe mensagens para mostrar na tela enquanto espera.
pub async fn garantir(
    base_pg: &Path,
    porta: u16,
    etapa: &(dyn Fn(&str) + Sync),
) -> Resultado<Embutido> {
    let base = pasta_base();
    std::fs::create_dir_all(&base)?;
    // marca gravada só depois de uma inicialização completa
    let marca = base.join("pg-dados.ok");
    let cred = match (marca.exists(), ler_credencial(&base)) {
        (true, Some(c)) => c,
        // banco pronto mas sem a senha: nunca recria (apagaria os dados)
        (true, None) => {
            return Err(Erro::Regra(format!(
                "O banco de dados existe, mas o arquivo com a senha sumiu ({}). \
                 Restaure esse arquivo de um backup; os dados continuam em {}.",
                caminho_credencial(&base).display(),
                pasta_dados(&base).display()
            )))
        }
        (false, _) => {
            etapa("Preparando o banco de dados pela primeira vez (cerca de 1 minuto)…");
            let senha = senha_aleatoria()?;
            // até 2 tentativas: uma inicialização interrompida (queda de energia, antivírus) é refeita do zero
            let mut tentativa = 1;
            loop {
                match inicializar(base_pg, &base, &senha).await {
                    Ok(()) => break,
                    Err(e) if tentativa < 2 => {
                        tracing::warn!(
                            "inicialização do PostgreSQL falhou ({e}); tentando de novo"
                        );
                        tentativa += 1;
                    }
                    Err(e) => return Err(e),
                }
            }
            let c = Credencial { porta, senha };
            gravar_credencial(&base, &c)?;
            std::fs::write(&marca, "ok")?;
            c
        }
    };
    let conexao = conexao_local(porta, cred.senha);

    let mut processo = None;
    if !porta_aberta(porta).await {
        etapa("Ligando o banco de dados…");
        let mut filho = ligar_servidor(base_pg, &base, porta)?;
        esperar(&mut filho, &conexao, &base, Duration::from_secs(90)).await?;
        processo = Some(filho);
    }
    Ok(Embutido {
        conexao,
        processo,
        pasta_pg: base_pg.to_path_buf(),
    })
}

/// `initdb` numa pasta de dados vazia, com a senha já definida (autenticação scram-sha-256)
/// e ordenação em português (ICU pt-BR) quando disponível.
async fn inicializar(base_pg: &Path, base: &Path, senha: &str) -> Resultado<()> {
    let dados = pasta_dados(base);
    if dados.exists() {
        std::fs::remove_dir_all(&dados)?;
    }
    // a senha vai por arquivo, nunca na linha de comando
    let arq_senha = base.join("pg-senha.tmp");
    std::fs::write(&arq_senha, senha)?;
    let rodar = |icu: bool| -> Resultado<Child> {
        let mut c = Command::new(bin(base_pg, "initdb"));
        c.arg("-D")
            .arg(&dados)
            .args(["-U", USUARIO, "-E", "UTF8", "--auth=scram-sha-256"])
            .arg(format!("--pwfile={}", arq_senha.display()));
        if icu {
            c.args(["--locale-provider=icu", "--icu-locale=pt-BR", "--locale=C"]);
        } else {
            c.arg("--locale=C");
        }
        c.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        sem_janela(&mut c);
        Ok(c.spawn()?)
    };
    let mut resultado = esperar_initdb(rodar(true)?).await;
    if resultado.is_err() {
        // sem ICU no pacote: cai para a ordenação padrão
        if dados.exists() {
            std::fs::remove_dir_all(&dados)?;
        }
        resultado = esperar_initdb(rodar(false)?).await;
    }
    std::fs::remove_file(&arq_senha).ok();
    resultado.map_err(|(codigo, msg)| {
        if codigo == Some(SEM_DLL) {
            explicar_saida(codigo, base)
        } else {
            Erro::Regra(format!("Não consegui preparar o banco de dados: {msg}"))
        }
    })
}

async fn esperar_initdb(mut filho: Child) -> Result<(), (Option<i32>, String)> {
    let inicio = Instant::now();
    loop {
        match filho.try_wait() {
            Ok(Some(st)) if st.success() => return Ok(()),
            Ok(Some(st)) => {
                let mut msg = String::new();
                if let Some(mut e) = filho.stderr.take() {
                    use std::io::Read;
                    let _ = e.read_to_string(&mut msg);
                }
                let msg = msg.lines().last().unwrap_or("").trim().to_string();
                return Err((st.code(), msg));
            }
            Ok(None) => {}
            Err(e) => return Err((None, e.to_string())),
        }
        if inicio.elapsed() > Duration::from_secs(240) {
            let _ = filho.kill();
            return Err((None, "tempo esgotado".into()));
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
}

/// Religa o servidor depois de uma queda, sem esperar: o vigia acompanha a porta e o processo.
pub fn religar(base_pg: &Path, porta: u16) -> Resultado<Processo> {
    ligar_servidor(base_pg, &pasta_base(), porta)
}

/// Por que o servidor parou: disco cheio, falta de DLL ou a última linha de erro do log.
pub fn motivo_da_parada(codigo: Option<i32>) -> String {
    let base = pasta_base();
    let log = erro_do_log(&base);
    if crate::disco::erro_de_disco_cheio(&log)
        || situacao_disco().is_some_and(|d| d.nivel == "critico")
    {
        return "o disco do computador está cheio. Libere espaço para o banco de dados voltar"
            .into();
    }
    explicar_saida(codigo, &base).to_string()
}

/// `pg_ctl stop -m fast`: encerra as conexões e grava tudo antes de sair.
fn parar(base_pg: &Path) -> bool {
    let mut c = Command::new(bin(base_pg, "pg_ctl"));
    c.arg("stop")
        .arg("-D")
        .arg(pasta_dados(&pasta_base()))
        .args(["-m", "fast", "-w", "-t", "30"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    sem_janela(&mut c);
    c.status().map(|s| s.success()).unwrap_or(false)
}

/// Desliga o servidor que nós mesmos abrimos e espera o processo sair.
pub async fn desligar(_conexao: &ConfigConexao, mut processo: Processo) {
    if let Some(base_pg) = pasta_pg() {
        let _ = tokio::task::spawn_blocking(move || parar(&base_pg)).await;
    }
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(30) {
        if let Ok(Some(_)) = processo.try_wait() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    tracing::warn!("PostgreSQL embutido não desligou a tempo; encerrando processo");
    let _ = processo.kill();
}

/// Desliga um servidor embutido que esteja rodando (usado pelo desinstalador).
pub async fn desligar_externo(conexao: &ConfigConexao) -> bool {
    desligar_na_porta(conexao.porta).await
}

/// Desliga o PostgreSQL embutido (`pg_ctl stop` na pasta de dados), se houver um na porta.
/// Não precisa do processo: serve para um banco que ficou sem dono.
pub async fn desligar_na_porta(porta: u16) -> bool {
    if !porta_aberta(porta).await {
        return false;
    }
    match pasta_pg() {
        Some(base_pg) => tokio::task::spawn_blocking(move || parar(&base_pg))
            .await
            .unwrap_or(false),
        None => false,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn senha_tem_24_caracteres_seguros() {
        let s = senha_aleatoria().unwrap();
        assert_eq!(s.len(), 24);
        assert!(s.chars().all(|c| c.is_ascii_alphanumeric()));
        assert_ne!(s, senha_aleatoria().unwrap());
    }

    #[test]
    fn servidor_so_escuta_localmente() {
        let dir = std::env::temp_dir().join(format!("eng-pg-{}", std::process::id()));
        let args: Vec<String> = argumentos_servidor(&dir, 5433)
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert!(args.contains(&"listen_addresses=127.0.0.1".to_string()));
        assert!(args.windows(2).any(|w| w[0] == "-p" && w[1] == "5433"));
    }

    #[test]
    fn diagnostico_so_olha_a_partida_mais_recente() {
        let dir = std::env::temp_dir().join(format!("eng-pglog-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            arquivo_log(&dir),
            format!(
                "FATAL: antigo\n{MARCA_PARTIDA} 2026-10-15 ---\nLOG: ok\n{MARCA_PARTIDA} 2026-10-16 ---\n"
            ),
        )
        .unwrap();
        assert_eq!(erro_do_log(&dir), "");
        assert!(explicar_saida(Some(FALHA_INICIO_DLL), &dir)
            .to_string()
            .contains("0xC0000142"));
        std::fs::remove_dir_all(dir).ok();
    }
}
