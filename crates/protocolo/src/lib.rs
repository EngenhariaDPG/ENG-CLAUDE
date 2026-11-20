//! # eng-protocolo
//!
//! Contrato entre os programas da suíte e o **Eng Servidor** (ADR 0012). Os programas não
//! carregam o núcleo: pedem tudo ao servidor por HTTP local.
//!
//! - `POST http://127.0.0.1:<porta>/api/<comando>` com o JSON dos argumentos e o cabeçalho
//!   [`CABECALHO_TOKEN`]; resposta: o JSON do resultado ou um [`ErroApi`] (status ≠ 200).
//! - `GET /saude` (com token): `{ "eng": "<versão>" }` — o servidor está no ar e é o nosso.
//! - `POST /parar` (com token): o servidor desliga o banco com calma e sai.
//!
//! Porta e token ficam em `servidor.toml`, na pasta de configuração (`%APPDATA%\eng`).
//! O servidor só escuta em 127.0.0.1 e recusa pedidos sem o token.

pub mod identidade;
pub mod integracao_v1;
pub mod integracao_v2;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Versão do Eng (a mesma em todos os programas da suíte)
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");
/// Cabeçalho HTTP que leva o token do servidor.
pub const CABECALHO_TOKEN: &str = "x-eng-token";
/// Porta preferida do servidor do Eng Comercial (muda sozinha se estiver ocupada por outro programa).
/// O servidor usa a da [`identidade::atual`]; esta constante fica para quem já a usava.
pub const PORTA_PADRAO: u16 = identidade::COMERCIAL.porta_servidor;
/// Porta do Eng Campo na rede do escritório (2.7): só as rotas do celular, com o token do aparelho.
pub const PORTA_CAMPO: u16 = 47322;

/// Erro como chega ao frontend: `{ tipo, mensagem, campo? }`.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct ErroApi {
    /// Tipo do erro (`validacao`, `nao_encontrado`, `regra`, `sem_conexao`…)
    pub tipo: String,
    /// Mensagem para o usuário.
    pub mensagem: String,
    /// Campo que o servidor recusou, quando o erro é de validação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub campo: Option<String>,
}

impl ErroApi {
    /// Erro com tipo e mensagem, sem campo.
    pub fn novo(tipo: &str, mensagem: impl Into<String>) -> Self {
        ErroApi {
            tipo: tipo.into(),
            mensagem: mensagem.into(),
            campo: None,
        }
    }
}

impl std::fmt::Display for ErroApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.mensagem)
    }
}

// ===================================================================== pastas

/// `%APPDATA%\eng` no Eng Comercial, `%APPDATA%\eng-erp` no Eng ERP ([`identidade`]), ou a pasta de
/// `ENG_CONFIG`. A mesma de `eng-core`.
pub fn pasta_config() -> PathBuf {
    if let Ok(p) = std::env::var("ENG_CONFIG") {
        return PathBuf::from(p)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(identidade::atual().pasta_config)
}

/// Pasta dos programas (onde ficam `Eng.exe`, `EngServidor.exe`…). Para a CLI, em `cli\`,
/// é a de cima. `ENG_PASTA_PROGRAMA` muda isso para testes.
pub fn pasta_programa() -> PathBuf {
    if let Some(p) = std::env::var_os("ENG_PASTA_PROGRAMA") {
        return PathBuf::from(p);
    }
    let dir = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    if dir.file_name().and_then(|n| n.to_str()) == Some("cli") {
        dir.parent().map(Path::to_path_buf).unwrap_or(dir)
    } else {
        dir
    }
}

fn exe(nome: &str) -> String {
    if cfg!(windows) {
        format!("{nome}.exe")
    } else {
        nome.to_string()
    }
}

// ===================================================================== endereço

/// Onde o servidor está escutando. Gravado pelo servidor ao ligar.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Endereco {
    /// Porta local do servidor.
    pub porta: u16,
    /// Token que os programas mandam em cada pedido.
    pub token: String,
}

/// Onde o servidor grava o endereço (`%LOCALAPPDATA%\Eng\servidor.json`)
pub fn caminho_endereco() -> PathBuf {
    pasta_config().join("servidor.toml")
}

/// Lê o endereço gravado pelo servidor (`None` se ele nunca ligou)
pub fn ler_endereco() -> Option<Endereco> {
    toml::from_str(&std::fs::read_to_string(caminho_endereco()).ok()?).ok()
}

/// Grava o endereço (o servidor, ao ligar)
pub fn gravar_endereco(e: &Endereco) -> std::io::Result<()> {
    let c = caminho_endereco();
    if let Some(p) = c.parent() {
        std::fs::create_dir_all(p)?;
    }
    let txt = toml::to_string(e).map_err(|x| std::io::Error::other(x.to_string()))?;
    std::fs::write(c, txt)
}

/// Token aleatório de 32 caracteres (letras e números).
pub fn gerar_token() -> String {
    const A: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz23456789";
    let mut b = [0u8; 32];
    getrandom::getrandom(&mut b).expect("gerador de números aleatórios do sistema");
    b.iter().map(|x| A[*x as usize % A.len()] as char).collect()
}

// ===================================================================== programas

/// Um programa da suíte (o lançador mostra; os links entre programas abrem).
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Programa {
    /// Identificador no banco.
    pub id: &'static str,
    /// Nome do programa.
    pub nome: &'static str,
    /// Para que serve, numa linha.
    pub descricao: &'static str,
    /// Nome do executável sem extensão.
    pub exe: &'static str,
}

/// Os programas da suíte. Desde a 2.22 (ADR 0025) só o Eng Comercial: é o `Eng.exe` que o atalho
/// "Eng" abre, com o painel do dia na primeira tela.
pub const PROGRAMAS: &[Programa] = &[Programa {
    id: "comercial",
    // 2.38: o Comercial passa a se chamar Eng CRM (título da janela); o exe continua Eng.exe
    nome: "Eng CRM",
    descricao:
        "Clientes e vendas: empresas, contatos, agenda, funil, propostas, campanhas e e-mail.",
    exe: "Eng",
}];

/// Programas que não existem mais (o instalador apaga os `.exe` e os atalhos): o Eng Legacy (até a
/// 2.2), os seis da 2.0.x (substituídos pelos três da 2.1) e, na 2.22 (ADR 0025), tudo o que não é
/// o Comercial — o Comercial passou a ser o próprio `Eng.exe`.
pub const PROGRAMAS_ANTIGOS: &[&str] = &[
    "EngLegacy",
    "EngBase",
    "EngCRM",
    "EngProjetos",
    "EngFinanceiro",
    "EngPrazos",
    "EngPainel",
    "EngComercial",
    "EngTecnico",
    "EngGestao",
    "EngProject",
    "EngFluxos",
    "EngBI",
];

/// O programa pelo id.
pub fn programa(id: &str) -> Option<&'static Programa> {
    PROGRAMAS.iter().find(|p| p.id == id)
}

/// Caminho do executável do programa (na pasta de instalação)
pub fn caminho_programa(p: &Programa) -> PathBuf {
    pasta_programa().join(exe(p.exe))
}

/// Caminho do executável do servidor do produto (`EngServidor` no Comercial, `EngERPServidor` no
/// ERP).
pub fn caminho_servidor() -> PathBuf {
    pasta_programa().join(exe(identidade::atual().exe_servidor))
}

/// Abre outro programa da suíte, já na tela `rota` (`#/empresas/12`). Se ele já estiver
/// aberto, a instância aberta recebe a rota e vem para a frente.
pub fn abrir_programa(id: &str, rota: Option<&str>) -> Result<(), ErroApi> {
    let p = programa(id)
        .ok_or_else(|| ErroApi::novo("parametros", format!("Programa desconhecido: {id}")))?;
    let caminho = caminho_programa(p);
    if !caminho.is_file() {
        return Err(ErroApi::novo(
            "nao_encontrado",
            format!(
                "{} não está instalado. Rode o instalador do Eng de novo.",
                p.nome
            ),
        ));
    }
    let mut c = std::process::Command::new(&caminho);
    c.current_dir(pasta_programa());
    if let Some(r) = rota {
        c.arg(format!("--rota={r}"));
    }
    c.spawn()
        .map(|_| ())
        .map_err(|e| ErroApi::novo("arquivo", format!("Não consegui abrir o {}: {e}", p.nome)))
}

/// O outro programa da suíte (CRM 2.44 / ERP 1.6, fase 5, F5-R07): a pasta de instalação e o exe.
/// O Eng CRM fica em `Programs\Eng\Eng.exe` e o Eng ERP em `Programs\Eng ERP\EngERP.exe`, pastas
/// irmãs. `ENG_PASTA_OUTRO` muda a pasta para testes.
pub fn caminho_do_outro() -> (PathBuf, &'static str) {
    let (pasta, nome_exe, nome) = if identidade::atual().id == "erp" {
        (identidade::COMERCIAL.pasta_dados, "Eng", "Eng CRM")
    } else {
        (identidade::ERP.pasta_dados, "EngERP", "Eng ERP")
    };
    let base = match std::env::var_os("ENG_PASTA_OUTRO") {
        Some(p) => PathBuf::from(p),
        None => pasta_programa()
            .parent()
            .map(|p| p.join(pasta))
            .unwrap_or_default(),
    };
    (base.join(exe(nome_exe)), nome)
}

/// Abre o outro programa da suíte na `rota` (a ficha do mesmo cliente, F5-R07). Se ele já está
/// aberto, o pedido vai para a janela aberta (a instância única leva a rota).
pub fn abrir_o_outro(rota: &str) -> Result<(), ErroApi> {
    let (caminho, nome) = caminho_do_outro();
    if !caminho.is_file() {
        return Err(ErroApi::novo(
            "nao_encontrado",
            format!("O {nome} não está instalado neste computador."),
        ));
    }
    let mut c = std::process::Command::new(&caminho);
    if let Some(p) = caminho.parent() {
        c.current_dir(p);
    }
    c.arg(format!("--rota={rota}"));
    c.spawn()
        .map(|_| ())
        .map_err(|e| ErroApi::novo("arquivo", format!("Não consegui abrir o {nome}: {e}")))
}

/// Rota pedida na linha de comando (`--rota=/empresas/12`).
pub fn rota_dos_argumentos<I: IntoIterator<Item = S>, S: AsRef<str>>(args: I) -> Option<String> {
    args.into_iter()
        .find_map(|a| a.as_ref().strip_prefix("--rota=").map(String::from))
        .filter(|r| r.starts_with('/'))
}

// ===================================================================== cliente

/// Cliente do servidor, usado pelos programas e pelo lançador.
#[derive(Clone)]
pub struct Cliente {
    http: reqwest::Client,
}

impl Default for Cliente {
    fn default() -> Self {
        Self::new()
    }
}

fn sem_servidor(detalhe: impl std::fmt::Display) -> ErroApi {
    ErroApi::novo(
        "sem_conexao",
        format!(
            "O Eng Servidor não está respondendo ({detalhe}). Feche e abra o programa de novo."
        ),
    )
}

impl Cliente {
    /// Cliente HTTP do servidor (conexão rápida; pedido sem limite de tempo)
    pub fn new() -> Self {
        Cliente {
            http: reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(3))
                // comandos longos (backup, importação) podem levar minutos
                .timeout(Duration::from_secs(60 * 30))
                .no_proxy()
                .build()
                .expect("cliente HTTP"),
        }
    }

    /// O servidor do endereço gravado está no ar e responde com o nosso token?
    pub async fn no_ar(&self) -> bool {
        let Some(e) = ler_endereco() else {
            return false;
        };
        self.saude(&e).await.is_ok()
    }

    async fn saude(&self, e: &Endereco) -> Result<String, ErroApi> {
        let r = self
            .http
            .get(format!("http://127.0.0.1:{}/saude", e.porta))
            .header(CABECALHO_TOKEN, &e.token)
            .timeout(Duration::from_secs(3))
            .send()
            .await
            .map_err(sem_servidor)?;
        if !r.status().is_success() {
            return Err(sem_servidor(r.status()));
        }
        let v: Value = r.json().await.map_err(sem_servidor)?;
        Ok(v["eng"].as_str().unwrap_or_default().to_string())
    }

    /// Garante o servidor no ar: se não estiver, liga o `EngServidor` da pasta do programa
    /// e espera ele responder (até `limite`).
    pub async fn garantir_servidor(&self, limite: Duration) -> Result<(), ErroApi> {
        if self.no_ar().await {
            return Ok(());
        }
        let exe = caminho_servidor();
        if !exe.is_file() {
            return Err(ErroApi::novo(
                "sem_conexao",
                format!(
                    "Não achei o Eng Servidor em {}. Rode o instalador do Eng de novo.",
                    exe.display()
                ),
            ));
        }
        let mut c = std::process::Command::new(&exe);
        c.current_dir(pasta_programa())
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // sem janela e fora do grupo do programa que o abriu (continua depois que ele fechar)
            c.creation_flags(0x0800_0000 | 0x0000_0200);
        }
        c.spawn().map_err(|e| {
            ErroApi::novo(
                "sem_conexao",
                format!("Não consegui ligar o Eng Servidor: {e}"),
            )
        })?;
        let inicio = std::time::Instant::now();
        while inicio.elapsed() < limite {
            tokio::time::sleep(Duration::from_millis(300)).await;
            if self.no_ar().await {
                return Ok(());
            }
        }
        Err(ErroApi::novo(
            "sem_conexao",
            "O Eng Servidor não respondeu a tempo. Veja os registros em %APPDATA%\\eng\\logs.",
        ))
    }

    /// Chama um comando do núcleo no servidor (ligando o servidor se preciso).
    pub async fn chamar(&self, cmd: &str, args: &Value) -> Result<Value, ErroApi> {
        if ler_endereco().is_none() || !self.no_ar().await {
            self.garantir_servidor(Duration::from_secs(40)).await?;
        }
        let e = ler_endereco().ok_or_else(|| sem_servidor("sem endereço"))?;
        let r = self
            .http
            .post(format!("http://127.0.0.1:{}/api/{cmd}", e.porta))
            .header(CABECALHO_TOKEN, &e.token)
            .json(args)
            .send()
            .await
            .map_err(sem_servidor)?;
        let ok = r.status().is_success();
        let corpo: Value = r.json().await.map_err(sem_servidor)?;
        if ok {
            Ok(corpo)
        } else {
            Err(serde_json::from_value(corpo)
                .unwrap_or_else(|_| ErroApi::novo("rede", "Resposta inválida do Eng Servidor")))
        }
    }

    /// Pede ao servidor para desligar (banco desligado com calma). `true` se ele saiu.
    pub async fn parar(&self, limite: Duration) -> bool {
        let Some(e) = ler_endereco() else { return true };
        if self.saude(&e).await.is_err() {
            return true;
        }
        let _ = self
            .http
            .post(format!("http://127.0.0.1:{}/parar", e.porta))
            .header(CABECALHO_TOKEN, &e.token)
            .send()
            .await;
        let inicio = std::time::Instant::now();
        while inicio.elapsed() < limite {
            tokio::time::sleep(Duration::from_millis(300)).await;
            if self.saude(&e).await.is_err() {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn rota_vem_do_argumento() {
        assert_eq!(
            rota_dos_argumentos(["eng", "--rota=/empresas/3"]).as_deref(),
            Some("/empresas/3")
        );
        assert_eq!(rota_dos_argumentos(["eng", "--rota=javascript:x"]), None);
        assert_eq!(rota_dos_argumentos(["eng"]), None);
    }

    #[test]
    fn programas_tem_ids_e_exes_unicos() {
        let mut ids = std::collections::HashSet::new();
        let mut exes = std::collections::HashSet::new();
        for p in PROGRAMAS {
            assert!(ids.insert(p.id) && exes.insert(p.exe), "{} repetido", p.id);
        }
        assert!(programa("comercial").is_some() && programa("crm").is_none());
        // o atalho "Eng" abre o Comercial (ADR 0025)
        assert_eq!(programa("comercial").map(|p| p.exe), Some("Eng"));
        assert!(programa("lancador").is_none() && programa("tecnico").is_none());
        // os antigos não voltam com o mesmo nome de exe
        assert!(PROGRAMAS_ANTIGOS.iter().all(|a| !exes.contains(a)));
    }

    #[test]
    fn erro_ida_e_volta_em_json() {
        let e = ErroApi {
            tipo: "validacao".into(),
            mensagem: "CNPJ inválido".into(),
            campo: Some("cnpj".into()),
        };
        let j = serde_json::to_value(&e).unwrap();
        assert_eq!(serde_json::from_value::<ErroApi>(j).unwrap(), e);
        let sem: ErroApi = serde_json::from_str(r#"{"tipo":"regra","mensagem":"x"}"#).unwrap();
        assert_eq!(sem.campo, None);
    }

    #[test]
    fn token_tem_32_caracteres_e_muda() {
        let t = gerar_token();
        assert_eq!(t.len(), 32);
        assert_ne!(t, gerar_token());
    }
}
