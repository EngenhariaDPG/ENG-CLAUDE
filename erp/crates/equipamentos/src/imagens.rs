//! As imagens do relatório (fase 11, F11-R04): a biblioteca (o logo, o selo do CREA, o carimbo) e o logo de cada
//! cliente. Os arquivos ficam no cofre ("sha256.extensao"), como as fotos da inspeção. Só PNG e JPEG: o PDF não
//! abre outro formato. Toda gravação é auditada na mesma transação; nada é apagado.

use crate::inspecao::Foto;
use crate::inspecoes;
use crate::modelos_repositorio::{Imagens, LinhaImagem, LogosClientes};
use eng_erp_inspecao_base::modelo_checklist::DadosModelo;
use eng_erp_inspecao_base::pdf::imagem::Imagem;
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::arquivos;
use eng_sistema::db::Db;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Uma imagem da biblioteca para a tela.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ImagemRelatorio {
    /// Id (o bloco de imagens usa "biblioteca:ID").
    pub id: i64,
    /// O nome.
    pub nome: String,
    /// A imagem como endereço `data:` (vazio = o arquivo sumiu do cofre).
    #[ts(optional = nullable)]
    pub endereco: Option<String>,
    /// Arquivada.
    pub arquivada: bool,
}

/// O arquivo do cofre ("sha256.extensao") como a referência das fotos.
pub(crate) fn foto_do_arquivo(arquivo: &str) -> Option<Foto> {
    let (sha256, extensao) = arquivo.split_once('.')?;
    Some(Foto {
        sha256: sha256.into(),
        extensao: extensao.into(),
    })
}

/// Os bytes de um arquivo do cofre (o que sumiu fica de fora).
async fn bytes_do_arquivo(arquivo: &str) -> Option<Vec<u8>> {
    inspecoes::ler_foto(&foto_do_arquivo(arquivo)?).await.ok()
}

/// O arquivo do cofre como endereço `data:`.
async fn endereco(arquivo: &str) -> Option<String> {
    inspecoes::endereco_da_foto(&foto_do_arquivo(arquivo)?)
        .await
        .ok()
}

/// A imagem para a tela.
async fn para_tela(l: &LinhaImagem) -> ImagemRelatorio {
    ImagemRelatorio {
        id: l.id,
        nome: l.nome.clone(),
        endereco: endereco(&l.arquivo).await,
        arquivada: l.arquivado_em.is_some(),
    }
}

/// Guarda a imagem no cofre: só PNG ou JPEG, e que o PDF consiga abrir. Devolve "sha256.extensao".
async fn guardar_no_cofre(nome: &str, conteudo: &str) -> Resultado<String> {
    let ext = arquivos::extensao(nome).to_ascii_lowercase();
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg") {
        return Err(Erro::validacao("imagem", "Só imagens PNG ou JPEG"));
    }
    let f = inspecoes::guardar_foto(nome, conteudo).await?;
    let bytes = inspecoes::ler_foto(&f).await?;
    if Imagem::ler(&bytes).is_none() {
        return Err(Erro::validacao(
            "imagem",
            "A imagem não abre (PNG ou JPEG estragado?)",
        ));
    }
    Ok(format!("{}.{}", f.sha256, f.extensao))
}

/// As imagens da biblioteca em uso (ou as arquivadas).
pub async fn listar(db: &Db, arquivadas: bool) -> Resultado<Vec<ImagemRelatorio>> {
    let mut saida = Vec::new();
    for l in Imagens::listar(db, arquivadas).await? {
        saida.push(para_tela(&l).await);
    }
    Ok(saida)
}

/// Põe uma imagem na biblioteca (`conteudo` em base64, com ou sem o prefixo `data:`).
pub async fn guardar(db: &Db, nome: &str, conteudo: &str) -> Resultado<ImagemRelatorio> {
    let rotulo: String = nome
        .rsplit_once('.')
        .map(|(n, _)| n)
        .unwrap_or(nome)
        .trim()
        .chars()
        .take(120)
        .collect();
    if rotulo.is_empty() {
        return Err(Erro::validacao("nome", "Dê um nome à imagem"));
    }
    let arquivo = guardar_no_cofre(nome, conteudo).await?;
    let mut tx = db.begin().await?;
    let id = Imagens::inserir(&mut tx, &rotulo, &arquivo).await?;
    let registro = serde_json::json!({ "nome": rotulo, "arquivo": arquivo });
    auditar::<(), _>(
        &mut tx,
        "equipamento_imagem",
        id,
        "criar",
        None,
        Some(&registro),
    )
    .await?;
    tx.commit().await?;
    Ok(para_tela(&Imagens::varias(db, &[id]).await?.remove(0)).await)
}

/// Arquiva (ou desarquiva) a imagem. O modelo que ainda cita a imagem arquivada continua com ela no PDF.
pub async fn arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<ImagemRelatorio> {
    let mut tx = db.begin().await?;
    Imagens::travar(&mut tx, id).await?;
    Imagens::arquivar(&mut tx, id, arquivar).await?;
    let acao = if arquivar { "arquivar" } else { "desarquivar" };
    auditar::<(), ()>(&mut tx, "equipamento_imagem", id, acao, None, None).await?;
    tx.commit().await?;
    Ok(para_tela(&Imagens::varias(db, &[id]).await?.remove(0)).await)
}

/// O logo do cliente como endereço `data:` (vazio = sem logo).
pub async fn logo_do_cliente(db: &Db, parceiro_id: i64) -> Resultado<Option<String>> {
    Ok(match LogosClientes::ver(db, parceiro_id).await? {
        Some(a) => endereco(&a).await,
        None => None,
    })
}

/// Troca o logo do cliente (`conteudo` vazio tira o logo). Devolve o logo novo como endereço `data:`.
pub async fn salvar_logo_do_cliente(
    db: &Db,
    parceiro_id: i64,
    nome: &str,
    conteudo: Option<&str>,
) -> Resultado<Option<String>> {
    // o cliente existe (a mensagem fica clara antes da chave estrangeira)
    eng_erp_cadastro::parceiro::ver(db, parceiro_id).await?;
    let arquivo = match conteudo.filter(|c| !c.trim().is_empty()) {
        Some(c) => Some(guardar_no_cofre(nome, c).await?),
        None => None,
    };
    let mut tx = db.begin().await?;
    let antes = LogosClientes::gravar(&mut tx, parceiro_id, arquivo.as_deref()).await?;
    auditar(
        &mut tx,
        "logo_cliente",
        parceiro_id,
        "editar",
        Some(&antes),
        Some(&arquivo),
    )
    .await?;
    tx.commit().await?;
    logo_do_cliente(db, parceiro_id).await
}

/// As imagens que o relatório do modelo usa, pela origem: o logo do cliente do equipamento e as da biblioteca.
pub(crate) async fn do_relatorio(
    tx: &mut Tx<'_>,
    modelo: &DadosModelo,
    parceiro_id: i64,
) -> Resultado<Vec<(String, Vec<u8>)>> {
    let mut saida = Vec::new();
    if let Some(b) = match LogosClientes::ver_na_transacao(tx, parceiro_id).await? {
        Some(a) => bytes_do_arquivo(&a).await,
        None => None,
    } {
        saida.push(("logo_cliente".to_string(), b));
    }
    saida.extend(
        da_biblioteca(Imagens::varias_na_transacao(tx, &modelo.imagens_da_biblioteca()).await?)
            .await,
    );
    Ok(saida)
}

/// As imagens da biblioteca pela origem ("biblioteca:ID").
pub(crate) async fn da_biblioteca(linhas: Vec<LinhaImagem>) -> Vec<(String, Vec<u8>)> {
    let mut saida = Vec::new();
    for l in linhas {
        if let Some(b) = bytes_do_arquivo(&l.arquivo).await {
            saida.push((format!("biblioteca:{}", l.id), b));
        }
    }
    saida
}

/// Para o celular: as imagens da biblioteca `ids` como endereço `data:`, pela origem.
pub(crate) async fn enderecos_da_biblioteca(
    db: &Db,
    ids: &[i64],
) -> Resultado<Vec<(String, String)>> {
    let mut saida = Vec::new();
    for l in Imagens::varias(db, ids).await? {
        if let Some(e) = endereco(&l.arquivo).await {
            saida.push((format!("biblioteca:{}", l.id), e));
        }
    }
    Ok(saida)
}

/// Para o celular: o logo de cada cliente como endereço `data:`.
pub(crate) async fn logos_dos_clientes(db: &Db) -> Resultado<Vec<(i64, String)>> {
    let mut saida = Vec::new();
    for (parceiro_id, arquivo) in LogosClientes::todos(db).await? {
        if let Some(e) = endereco(&arquivo).await {
            saida.push((parceiro_id, e));
        }
    }
    Ok(saida)
}
