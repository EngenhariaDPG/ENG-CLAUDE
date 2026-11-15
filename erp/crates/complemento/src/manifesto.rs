//! O pacote assinado do complemento (ADR 0041, item 2).
//!
//! A pasta do complemento tem o `manifesto.json` (nome, versão, versão do contrato, o executável, as
//! telas e o SHA-256 de cada arquivo) e o `manifesto.sig` (a assinatura Ed25519 dos bytes do
//! manifesto, em hexadecimal). [`conferir`] é o que o ERP faz antes de ligar o complemento;
//! [`assinar`] é o que quem publica faz (a ferramenta `eng-erp-assinar`).

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Component, Path};
use ts_rs::TS;

/// O nome do manifesto na pasta do complemento.
pub const MANIFESTO: &str = "manifesto.json";
/// O nome da assinatura.
pub const ASSINATURA: &str = "manifesto.sig";

/// As telas que o complemento traz (caminhos dentro da pasta).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
pub struct Telas {
    /// O módulo JavaScript que exporta `montar(elemento, contexto)`.
    pub js: String,
    /// O CSS das telas.
    pub css: Option<String>,
}

/// O manifesto de um complemento.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
pub struct Manifesto {
    /// O nome (`financeiro`): é também o nome da pasta.
    pub nome: String,
    /// A versão do complemento.
    pub versao: String,
    /// A versão do contrato com o ERP que ele fala.
    pub contrato: u32,
    /// O executável (caminho dentro da pasta).
    pub executavel: String,
    /// As telas.
    pub telas: Option<Telas>,
    /// Cada arquivo do pacote (caminho com `/`) → SHA-256 em hexadecimal.
    pub arquivos: BTreeMap<String, String>,
}

/// Bytes → hexadecimal minúsculo.
pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Hexadecimal → bytes (`None` se não for hexadecimal de tamanho par).
pub fn de_hex(s: &str) -> Option<Vec<u8>> {
    let s = s.trim();
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

/// O SHA-256 de um arquivo, em hexadecimal.
pub fn sha256_arquivo(caminho: &Path) -> Resultado<String> {
    let bytes = std::fs::read(caminho)?;
    Ok(hex(&Sha256::digest(&bytes)))
}

/// Caminho relativo seguro (sem `..`, sem raiz, sem letra de disco).
fn relativo_seguro(p: &str) -> bool {
    !p.is_empty()
        && Path::new(p)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

/// Confere o pacote na `pasta` com a `chave` pública: a assinatura do manifesto, a versão do
/// contrato (`contrato`) e o SHA-256 de cada arquivo listado (o executável e as telas precisam estar
/// listados). Devolve o manifesto, ou o motivo de não ligar.
pub fn conferir(pasta: &Path, chave: &[u8; 32], contrato: u32) -> Resultado<Manifesto> {
    let bytes = std::fs::read(pasta.join(MANIFESTO))
        .map_err(|_| Erro::Regra("O complemento está sem o manifesto".into()))?;
    let sig = std::fs::read_to_string(pasta.join(ASSINATURA))
        .ok()
        .and_then(|s| de_hex(&s))
        .and_then(|b| <[u8; 64]>::try_from(b).ok())
        .ok_or_else(|| Erro::Regra("O complemento está sem assinatura".into()))?;
    let chave = VerifyingKey::from_bytes(chave)
        .map_err(|_| Erro::Regra("Chave pública inválida".into()))?;
    chave
        .verify(&bytes, &Signature::from_bytes(&sig))
        .map_err(|_| {
            Erro::Regra(
                "A assinatura do complemento não confere: o pacote não é da Eng ou foi alterado"
                    .into(),
            )
        })?;
    let m: Manifesto = serde_json::from_slice(&bytes)
        .map_err(|e| Erro::Regra(format!("Manifesto inválido: {e}")))?;
    if m.contrato != contrato {
        return Err(Erro::Regra(format!(
            "O complemento fala a versão {} do contrato e este ERP a {contrato}: atualize {}",
            m.contrato,
            if m.contrato < contrato {
                "o complemento"
            } else {
                "o Eng ERP"
            }
        )));
    }
    let mut exigidos = vec![m.executavel.clone()];
    if let Some(t) = &m.telas {
        exigidos.push(t.js.clone());
        exigidos.extend(t.css.clone());
    }
    for e in &exigidos {
        if !m.arquivos.contains_key(e) {
            return Err(Erro::Regra(format!("O manifesto não lista {e}")));
        }
    }
    for (arquivo, sha) in &m.arquivos {
        if !relativo_seguro(arquivo) {
            return Err(Erro::Regra(format!(
                "Caminho inválido no manifesto: {arquivo}"
            )));
        }
        let atual = sha256_arquivo(&pasta.join(arquivo))
            .map_err(|_| Erro::Regra(format!("Falta o arquivo {arquivo} do complemento")))?;
        if &atual != sha {
            return Err(Erro::Regra(format!(
                "O arquivo {arquivo} do complemento foi alterado"
            )));
        }
    }
    Ok(m)
}

/// Todos os arquivos da pasta (menos o manifesto e a assinatura), com o caminho relativo em `/`.
fn arquivos(pasta: &Path, base: &Path, l: &mut Vec<String>) -> Resultado<()> {
    for e in std::fs::read_dir(pasta)? {
        let p = e?.path();
        if p.is_dir() {
            arquivos(&p, base, l)?;
            continue;
        }
        let rel = p
            .strip_prefix(base)
            .unwrap_or(&p)
            .to_string_lossy()
            .replace('\\', "/");
        if rel != MANIFESTO && rel != ASSINATURA {
            l.push(rel);
        }
    }
    Ok(())
}

/// Assina a `pasta`: escreve o manifesto com o SHA-256 de todos os arquivos dela e a assinatura com
/// a `chave` privada. `modelo` traz nome, versão, contrato, executável e telas (`arquivos` é refeito).
pub fn assinar(pasta: &Path, chave: &[u8; 32], modelo: &Manifesto) -> Resultado<Manifesto> {
    let mut l = Vec::new();
    arquivos(pasta, pasta, &mut l)?;
    let mut m = modelo.clone();
    m.arquivos = BTreeMap::new();
    for a in l {
        let sha = sha256_arquivo(&pasta.join(&a))?;
        m.arquivos.insert(a, sha);
    }
    let bytes = serde_json::to_vec_pretty(&m).map_err(|e| Erro::Regra(e.to_string()))?;
    let sig = SigningKey::from_bytes(chave).sign(&bytes);
    std::fs::write(pasta.join(MANIFESTO), &bytes)?;
    std::fs::write(pasta.join(ASSINATURA), hex(&sig.to_bytes()))?;
    Ok(m)
}

/// Um par de chaves novo: (privada, pública).
pub fn gerar_chave() -> Resultado<([u8; 32], [u8; 32])> {
    let mut privada = [0u8; 32];
    getrandom::getrandom(&mut privada)
        .map_err(|e| Erro::Regra(format!("Sem números aleatórios: {e}")))?;
    let publica = SigningKey::from_bytes(&privada).verifying_key().to_bytes();
    Ok((privada, publica))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pacote(nome: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("eng-complemento-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(p.join("telas")).unwrap();
        std::fs::write(p.join("prog.exe"), b"programa").unwrap();
        std::fs::write(p.join("telas/f.js"), b"export function montar() {}").unwrap();
        p
    }

    fn modelo() -> Manifesto {
        Manifesto {
            nome: "financeiro".into(),
            versao: "1.0.0".into(),
            contrato: 1,
            executavel: "prog.exe".into(),
            telas: Some(Telas {
                js: "telas/f.js".into(),
                css: None,
            }),
            arquivos: BTreeMap::new(),
        }
    }

    #[test]
    fn assinado_confere_e_mexido_nao() {
        let (privada, publica) = gerar_chave().unwrap();
        let p = pacote("ok");
        let m = assinar(&p, &privada, &modelo()).unwrap();
        assert_eq!(m.arquivos.len(), 2);
        assert_eq!(conferir(&p, &publica, 1).unwrap(), m);
        // outra chave, outro contrato
        let (_, outra) = gerar_chave().unwrap();
        assert!(conferir(&p, &outra, 1)
            .unwrap_err()
            .to_string()
            .contains("assinatura"));
        assert!(conferir(&p, &publica, 2)
            .unwrap_err()
            .to_string()
            .contains("atualize o complemento"));
        // arquivo mexido depois de assinar
        std::fs::write(p.join("telas/f.js"), b"alert(1)").unwrap();
        assert!(conferir(&p, &publica, 1)
            .unwrap_err()
            .to_string()
            .contains("alterado"));
        // manifesto mexido
        assinar(&p, &privada, &modelo()).unwrap();
        let txt = std::fs::read_to_string(p.join(MANIFESTO))
            .unwrap()
            .replace("1.0.0", "9.9.9");
        std::fs::write(p.join(MANIFESTO), txt).unwrap();
        assert!(conferir(&p, &publica, 1).is_err());
        let _ = std::fs::remove_dir_all(&p);
    }

    #[test]
    fn caminhos_e_hex() {
        assert!(relativo_seguro("telas/f.js"));
        assert!(!relativo_seguro("../fora.exe"));
        assert!(!relativo_seguro("/etc/passwd"));
        assert_eq!(de_hex(&hex(&[0, 255, 16])), Some(vec![0, 255, 16]));
        assert_eq!(de_hex("abc"), None);
        assert_eq!(de_hex("zz"), None);
    }
}
