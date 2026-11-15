//! As notas fiscais anexadas aos títulos (Financeiro 1.1): a nota emitida fora (PDF ou XML) ou o
//! boleto do fornecedor fica junto do título, vai no pacote do contador e abre dentro do ERP. Cada
//! gravação auditada; arquivar tira de cena sem apagar.

use crate::repositorio::anexos::{Anexo, Anexos};
use crate::repositorio::cadastros::Cadastros;
use base64::Engine;
use eng_plataforma::banco::{auditar, auditar_acao, Db};
use eng_plataforma::erro::{Erro, Resultado};
use serde::Serialize;
use sha2::{Digest, Sha256};
use ts_rs::TS;

/// O tamanho máximo de um anexo (10 MB).
pub const MAX_ANEXO: usize = 10 * 1024 * 1024;

/// Os tipos aceitos.
pub const TIPOS: &[&str] = &[
    "application/pdf",
    "application/xml",
    "text/xml",
    "image/png",
    "image/jpeg",
];

/// O conteúdo de um anexo, para abrir na tela.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ConteudoAnexo {
    /// O nome.
    pub nome: String,
    /// O tipo.
    pub tipo: String,
    /// O arquivo em base64.
    pub conteudo: String,
}

/// O tipo do arquivo pelo que a tela informou ou, se vazio, pela extensão do nome.
pub fn tipo_do(nome: &str, tipo: &str) -> Option<&'static str> {
    let t = tipo.trim().to_lowercase();
    if let Some(x) = TIPOS.iter().find(|x| **x == t) {
        return Some(x);
    }
    let ext = nome.rsplit('.').next().unwrap_or("").to_lowercase();
    match ext.as_str() {
        "pdf" => Some("application/pdf"),
        "xml" => Some("application/xml"),
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        _ => None,
    }
}

/// Anexa um arquivo (em base64) ao título. Devolve os anexos dele.
pub async fn anexar(
    db: &Db,
    titulo: i64,
    nome: &str,
    tipo: &str,
    conteudo: &str,
) -> Resultado<Vec<Anexo>> {
    let nome: String = nome.trim().chars().take(200).collect();
    if nome.is_empty() {
        return Err(Erro::validacao("nome", "O arquivo precisa de um nome"));
    }
    let tipo = tipo_do(&nome, tipo)
        .ok_or_else(|| Erro::validacao("tipo", "Anexe PDF, XML, PNG ou JPG"))?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(conteudo.trim())
        .map_err(|_| Erro::validacao("conteudo", "Não consegui ler o arquivo"))?;
    if bytes.is_empty() || bytes.len() > MAX_ANEXO {
        return Err(Erro::validacao(
            "conteudo",
            "O arquivo tem de ter até 10 MB",
        ));
    }
    let sha = eng_erp_complemento::manifesto::hex(&Sha256::digest(&bytes));
    let mut tx = db.begin().await?;
    if !Anexos::titulo_existe(&mut tx, titulo).await? {
        return Err(Erro::NaoEncontrado("Título".into()));
    }
    let id = Anexos::inserir(&mut tx, titulo, &nome, tipo, &bytes, &sha).await?;
    let resumo = serde_json::json!({ "titulo": titulo, "nome": nome, "tamanho": bytes.len(), "sha256": sha });
    auditar::<(), _>(&mut tx, "anexo", id, "anexar", None, Some(&resumo)).await?;
    tx.commit().await?;
    Anexos::listar(db, titulo).await
}

/// O conteúdo do anexo, para abrir.
pub async fn abrir(db: &Db, id: i64) -> Resultado<ConteudoAnexo> {
    let (nome, tipo, bytes) = Anexos::conteudo(db, id).await?;
    Ok(ConteudoAnexo {
        nome,
        tipo,
        conteudo: base64::engine::general_purpose::STANDARD.encode(bytes),
    })
}

/// Arquiva o anexo (sai da lista; não é apagado).
pub async fn arquivar(db: &Db, id: i64) -> Resultado<()> {
    let mut tx = db.begin().await?;
    Cadastros::arquivar(&mut tx, "anexo", id).await?;
    auditar_acao(&mut tx, "anexo", id, "arquivar").await?;
    tx.commit().await?;
    Ok(())
}
