//! As fotos da OS: chegam da tela em base64 (já reduzidas pelo navegador), vão para o cofre de
//! arquivos (fora do banco, uma cópia por conteúdo, entram no backup) e a OS guarda só o SHA-256, a
//! extensão e a legenda. Para mostrar, voltam como endereço `data:`. Só imagens (jpg, png, webp).

use crate::modelo::{Acao, Foto};
use crate::repositorio::Ordens;
use crate::servico::{self, OsCompleta};
use base64::Engine;
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::arquivos;
use eng_sistema::db::Db;

/// Maior foto aceita depois de decodificada (a tela reduz antes; uma foto do celular cabe).
pub const TAMANHO_MAXIMO: usize = 15 * 1024 * 1024;

/// O tipo da imagem pela extensão; `None` = não é uma imagem aceita.
pub fn tipo(extensao: &str) -> Option<&'static str> {
    match extensao.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

/// O SHA-256 tem 64 letras de 0-9 e a-f (protege o caminho no cofre).
pub fn sha_valido(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Guarda a foto (`conteudo` em base64, com ou sem o prefixo `data:`) no cofre e acrescenta na OS.
pub async fn anexar(
    db: &Db,
    id: i64,
    nome: &str,
    conteudo: &str,
    legenda: Option<String>,
) -> Resultado<OsCompleta> {
    let ext = arquivos::extensao(nome);
    if tipo(&ext).is_none() {
        return Err(Erro::validacao("fotos", "Só fotos JPG, PNG ou WEBP"));
    }
    let b64 = conteudo.split_once(',').map(|(_, b)| b).unwrap_or(conteudo);
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .map_err(|_| Erro::validacao("fotos", "A foto não chegou inteira"))?;
    if bytes.is_empty() || bytes.len() > TAMANHO_MAXIMO {
        return Err(Erro::validacao(
            "fotos",
            "Foto vazia ou grande demais (até 15 MB)",
        ));
    }
    let nome = format!("foto.{ext}");
    let g = tokio::task::spawn_blocking(move || arquivos::guardar_bytes(&nome, &bytes))
        .await
        .map_err(|e| Erro::Regra(e.to_string()))??;
    let foto = Foto {
        sha256: g.sha256,
        extensao: g.extensao,
        legenda: legenda
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty()),
    };
    let mut tx = db.begin().await?;
    let l = Ordens::travar(&mut tx, id).await?;
    crate::modelo::permite(l.status()?, Acao::Editar)?;
    let mut d = l.dados();
    d.fotos.push(foto.clone());
    Ordens::atualizar(&mut tx, id, &d).await?;
    auditar::<(), _>(&mut tx, "os", id, "foto", None, Some(&foto)).await?;
    tx.commit().await?;
    servico::ver(db, id).await
}

/// A foto do cofre como endereço `data:` (para a tela e o relatório).
pub async fn endereco(sha256: &str, extensao: &str) -> Resultado<String> {
    let mime = tipo(extensao).ok_or_else(|| Erro::validacao("extensao", "Não é uma foto"))?;
    if !sha_valido(sha256) {
        return Err(Erro::validacao("sha256", "Foto inválida"));
    }
    let caminho = arquivos::caminho(sha256, extensao);
    let bytes = tokio::fs::read(&caminho)
        .await
        .map_err(|_| Erro::NaoEncontrado("Foto".into()))?;
    Ok(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_imagens_e_sha_de_verdade() {
        assert_eq!(tipo("JPG"), Some("image/jpeg"));
        assert_eq!(tipo("pdf"), None);
        assert!(sha_valido(&"a1".repeat(32)));
        assert!(!sha_valido("../../segredo"));
        assert!(!sha_valido(&"A1".repeat(32)));
    }
}
