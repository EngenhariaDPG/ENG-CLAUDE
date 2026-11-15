//! Cofre de arquivos (ADR 0013): fora do banco, em `%LOCALAPPDATA%\Eng\arquivos`,
//! um arquivo por conteúdo (`<2 primeiros do sha256>/<sha256>.<ext>`). O mesmo PDF anexado duas vezes
//! ocupa espaço uma vez só, e um arquivo guardado nunca muda (só se acrescenta) — por isso o backup
//! é só copiar o que ainda não está na cópia.
//!
//! Tudo aqui é bloqueante (disco): chame com `tokio::task::spawn_blocking`. O registro de cada
//! arquivo no banco (tabela `plataforma.arquivo`) fica em [`repositorio`] e é assíncrono.

pub mod repositorio;

pub use repositorio::Arquivos;

use eng_plataforma::erro::{Erro, Resultado};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// Maior arquivo aceito (um PDF de projeto grande cabe com folga).
pub const TAMANHO_MAXIMO: u64 = 300 * 1024 * 1024;

/// Extensões que executam algo ao abrir: não são guardadas (o Eng abre os anexos com um clique).
const PERIGOSAS: &[&str] = &[
    "exe",
    "bat",
    "cmd",
    "com",
    "msi",
    "msp",
    "ps1",
    "psm1",
    "vbs",
    "vbe",
    "js",
    "jse",
    "wsf",
    "wsh",
    "scr",
    "lnk",
    "hta",
    "cpl",
    "reg",
    "pif",
    "jar",
    "url",
    "inf",
    "scf",
    "appref-ms",
];

/// Pasta do cofre.
pub fn pasta() -> PathBuf {
    if cfg!(test) {
        // os testes não mexem no cofre de verdade
        return std::env::temp_dir().join("eng-testes-cofre");
    }
    crate::servidor_postgres::pasta_base().join("arquivos")
}

/// Onde fica um arquivo guardado.
pub fn caminho(sha256: &str, extensao: &str) -> PathBuf {
    let nome = if extensao.is_empty() {
        sha256.to_string()
    } else {
        format!("{sha256}.{extensao}")
    };
    pasta().join(&sha256[..2.min(sha256.len())]).join(nome)
}

/// Extensão (minúscula) do nome do arquivo; vazia se não tiver ou for estranha.
pub fn extensao(nome: &str) -> String {
    let base = nome.rsplit(['/', '\\']).next().unwrap_or(nome);
    match base.rsplit_once('.') {
        Some((antes, ext))
            if !antes.is_empty()
                && !ext.is_empty()
                && ext.len() <= 16
                && ext.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') =>
        {
            ext.to_ascii_lowercase()
        }
        _ => String::new(),
    }
}

/// Nome de arquivo seguro para gravar no disco (sem pastas e sem caracteres que o Windows recusa).
pub fn nome_seguro(nome: &str) -> String {
    let base = nome.rsplit(['/', '\\']).next().unwrap_or(nome);
    let limpo: String = base
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let limpo = limpo.trim().trim_end_matches(['.', ' ']).to_string();
    if limpo.is_empty() {
        "arquivo".into()
    } else {
        limpo.chars().take(200).collect()
    }
}

/// Recusa extensões que executam programas.
pub fn validar_nome(nome: &str) -> Resultado<()> {
    let ext = extensao(nome);
    if PERIGOSAS.contains(&ext.as_str()) {
        return Err(Erro::validacao(
            "arquivos",
            format!(
                "Arquivos .{ext} não podem ser anexados (são programas). Anexe PDF, imagem, planilha, desenho…"
            ),
        ));
    }
    Ok(())
}

/// Arquivo guardado no cofre.
#[derive(Debug, Clone, PartialEq)]
pub struct Guardado {
    /// Hash SHA-256 do conteúdo.
    pub sha256: String,
    /// Tamanho em bytes.
    pub tamanho: u64,
    /// Extensão do arquivo.
    pub extensao: String,
}

/// Guarda o arquivo `origem` no cofre (cópia; o original fica onde está).
pub fn guardar(origem: &Path) -> Resultado<Guardado> {
    let nome = origem
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    validar_nome(&nome)?;
    let meta = std::fs::metadata(origem).map_err(|e| {
        Erro::validacao(
            "arquivos",
            format!("Não consegui ler {}: {e}", origem.display()),
        )
    })?;
    if !meta.is_file() {
        return Err(Erro::validacao(
            "arquivos",
            format!("{} não é um arquivo", origem.display()),
        ));
    }
    if meta.len() > TAMANHO_MAXIMO {
        return Err(Erro::validacao(
            "arquivos",
            format!(
                "{nome} tem {} MB; o limite é {} MB",
                meta.len() / 1_048_576,
                TAMANHO_MAXIMO / 1_048_576
            ),
        ));
    }
    let f = std::fs::File::open(origem)?;
    gravar(f, &extensao(&nome))
}

/// Guarda um conteúdo já em memória (testes e envios pelo navegador).
pub fn guardar_bytes(nome: &str, conteudo: &[u8]) -> Resultado<Guardado> {
    validar_nome(nome)?;
    if conteudo.len() as u64 > TAMANHO_MAXIMO {
        return Err(Erro::validacao("arquivos", "Arquivo grande demais"));
    }
    gravar(conteudo, &extensao(nome))
}

fn gravar(mut leitor: impl Read, ext: &str) -> Resultado<Guardado> {
    let dir = pasta();
    std::fs::create_dir_all(&dir)?;
    crate::disco::exigir(&dir, 50 * 1024 * 1024, "guardar o arquivo")?;
    // copia para um temporário calculando o sha256; só no fim vai para o lugar certo
    let tmp = dir.join(format!(
        ".novo-{}-{}",
        std::process::id(),
        crate::db::agora().format("%H%M%S%f")
    ));
    let mut hash = Sha256::new();
    let mut tamanho = 0u64;
    {
        let mut saida = std::fs::File::create(&tmp)?;
        let mut buf = vec![0u8; 256 * 1024];
        loop {
            let n = match leitor.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) => {
                    let _ = std::fs::remove_file(&tmp);
                    return Err(e.into());
                }
            };
            hash.update(&buf[..n]);
            tamanho += n as u64;
            if let Err(e) = saida.write_all(&buf[..n]) {
                let _ = std::fs::remove_file(&tmp);
                return Err(e.into());
            }
        }
        saida.sync_all()?;
    }
    let sha256 = format!("{:x}", hash.finalize());
    let destino = caminho(&sha256, ext);
    if destino.is_file() {
        // já guardado (mesmo conteúdo): fica o que já estava
        let _ = std::fs::remove_file(&tmp);
    } else {
        if let Some(p) = destino.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::rename(&tmp, &destino)?;
    }
    Ok(Guardado {
        sha256,
        tamanho,
        extensao: ext.to_string(),
    })
}

/// Cópia com o nome original numa pasta temporária, para abrir no programa do Windows
/// (o arquivo do cofre se chama pelo sha256). Se uma cópia anterior estiver aberta
/// (travada), usa outro nome.
pub fn copia_para_abrir(sha256: &str, ext: &str, nome: &str, subpasta: &str) -> Resultado<PathBuf> {
    let origem = caminho(sha256, ext);
    if !origem.is_file() {
        return Err(Erro::Regra(format!(
            "O arquivo {nome} não está no cofre ({}). Restaure a pasta \"arquivos\" do backup.",
            origem.display()
        )));
    }
    let dir = std::env::temp_dir()
        .join(eng_protocolo::identidade::atual().pasta_dados)
        .join(nome_seguro(subpasta));
    std::fs::create_dir_all(&dir)?;
    let nome = nome_seguro(nome);
    let (base, ponto_ext) = match nome.rsplit_once('.') {
        Some((b, e)) if !b.is_empty() => (b.to_string(), format!(".{e}")),
        _ => (nome.clone(), String::new()),
    };
    for i in 1..50 {
        let alvo = if i == 1 {
            dir.join(&nome)
        } else {
            dir.join(format!("{base} ({i}){ponto_ext}"))
        };
        if std::fs::copy(&origem, &alvo).is_ok() {
            return Ok(alvo);
        }
    }
    Err(Erro::Regra(format!(
        "Não consegui preparar {nome} para abrir (feche as cópias abertas e tente de novo)"
    )))
}

/// Backup: copia para `destino` os arquivos do cofre que ainda não estão lá. Devolve quantos copiou.
pub fn espelhar(destino: &Path) -> Resultado<u64> {
    let origem = pasta();
    if !origem.is_dir() {
        return Ok(0);
    }
    let mut copiados = 0;
    for sub in std::fs::read_dir(&origem)? {
        let sub = sub?;
        if !sub.file_type()?.is_dir() {
            continue;
        }
        for arq in std::fs::read_dir(sub.path())? {
            let arq = arq?;
            if !arq.file_type()?.is_file() {
                continue;
            }
            let alvo = destino.join(sub.file_name()).join(arq.file_name());
            let ja = std::fs::metadata(&alvo).map(|m| m.len()).ok();
            if ja == Some(arq.metadata()?.len()) {
                continue;
            }
            std::fs::create_dir_all(alvo.parent().unwrap_or(destino))?;
            let tmp = alvo.with_extension("copiando");
            std::fs::copy(arq.path(), &tmp)?;
            std::fs::rename(&tmp, &alvo)?;
            copiados += 1;
        }
    }
    Ok(copiados)
}

/// Guarda no cofre o arquivo de um caminho escolhido na tela (cópia; o original fica onde está),
/// fora do executor assíncrono. Devolve o nome mostrado e o que foi guardado.
pub async fn guardar_caminho(caminho: &str) -> Resultado<(String, Guardado)> {
    let p = PathBuf::from(caminho);
    if !p.is_absolute() {
        return Err(Erro::validacao(
            "arquivos",
            format!("Caminho inválido: {caminho}"),
        ));
    }
    let nome = p
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "arquivo".into());
    let guardado = tokio::task::spawn_blocking(move || guardar(&p))
        .await
        .map_err(|e| Erro::Io(e.to_string()))??;
    Ok((nome, guardado))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn extensao_e_nome_seguro() {
        assert_eq!(extensao("ART 123.PDF"), "pdf");
        assert_eq!(extensao(r"C:\x\memorial.final.xlsx"), "xlsx");
        assert_eq!(extensao("sem_extensao"), "");
        assert_eq!(extensao(".bashrc"), "");
        assert_eq!(nome_seguro(r"C:\pasta\a:b?.pdf"), "a_b_.pdf");
        assert_eq!(nome_seguro("   "), "arquivo");
        assert!(validar_nome("virus.exe").is_err());
        assert!(validar_nome("Laudo NR-13.pdf").is_ok());
    }
}
