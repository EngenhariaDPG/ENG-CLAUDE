//! Os documentos para as telas: listar, ver, gravar a ficha, anexar o arquivo (revisão nova),
//! arquivar, o painel do Hoje (vencidos e vencendo) e abrir o arquivo.
//!
//! O arquivo vai para o cofre (`eng_sistema::arquivos`: fora do banco, um por conteúdo, entra no
//! backup) antes da transação; a revisão guarda só o SHA-256. Se a transação falhar, o arquivo fica
//! no cofre sem ninguém apontar para ele: não faz mal (o mesmo conteúdo reaproveita a cópia).

use crate::modelo::{self, situacao, AlvoDocumento, DadosDocumento, TAMANHO_MAXIMO};
use crate::repositorio::{Documentos, Filtro, Linha, NovaRevisao, Revisao};
use base64::Engine;
use chrono::NaiveDate;
use eng_plataforma::banco::{auditar, auditar_acao, proximo_codigo};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::arquivos::{self, Guardado};
use eng_sistema::db::{hoje, Db};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Um documento na lista.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ResumoDocumento {
    /// Id.
    pub id: i64,
    /// Código (DOC-2026-0001).
    pub codigo: String,
    /// A ficha.
    pub dados: DadosDocumento,
    /// `valido`, `vencendo` (30 dias), `vencido` ou `sem_validade`.
    pub situacao: String,
    /// De quem é, para mostrar ("CTR-2026-0003 · Condomínio Exemplo"); vazio = a empresa.
    pub alvo_nome: Option<String>,
    /// Quantas revisões.
    #[ts(type = "number")]
    pub revisoes: i64,
    /// O nome do arquivo que vale.
    pub arquivo: Option<String>,
    /// Arquivado.
    pub arquivado: bool,
}

/// O documento com todas as revisões.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct DocumentoCompleto {
    /// O resumo.
    pub resumo: ResumoDocumento,
    /// As revisões, da mais nova (a que vale) para a mais velha.
    pub revisoes: Vec<Revisao>,
}

/// O painel dos documentos (Hoje).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct PainelDocumentos {
    /// Quantos vencidos.
    #[ts(type = "number")]
    pub vencidos: i64,
    /// Quantos vencem nos próximos 30 dias.
    #[ts(type = "number")]
    pub vencendo: i64,
    /// Os que pedem atenção (vencidos e vencendo), os que vencem primeiro no alto.
    pub lista: Vec<ResumoDocumento>,
}

/// O arquivo que chega da tela: o caminho escolhido no programa instalado, ou o conteúdo em
/// base64 (no navegador).
#[derive(Debug, Clone, Deserialize, TS)]
pub struct ArquivoNovo {
    /// O caminho no computador (programa instalado).
    #[ts(optional = nullable)]
    pub caminho: Option<String>,
    /// O nome do arquivo (com `conteudo`).
    #[ts(optional = nullable)]
    pub nome: Option<String>,
    /// O conteúdo em base64 (com ou sem o prefixo `data:`).
    #[ts(optional = nullable)]
    pub conteudo: Option<String>,
    /// O que mudou nesta revisão.
    #[ts(optional = nullable)]
    pub observacao: Option<String>,
}

/// O conteúdo de uma revisão para ver dentro do ERP ou baixar no navegador.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ConteudoArquivo {
    /// O nome original.
    pub nome: String,
    /// O tipo (application/pdf, image/png…).
    pub tipo: String,
    /// O conteúdo em base64.
    pub conteudo: String,
}

/// A linha do banco como a tela vê.
fn resumo(l: Linha, hoje: NaiveDate) -> Resultado<ResumoDocumento> {
    Ok(ResumoDocumento {
        id: l.id,
        situacao: situacao(l.validade, hoje).into(),
        dados: l.dados()?,
        codigo: l.codigo,
        alvo_nome: l.alvo_nome,
        revisoes: l.revisoes,
        arquivo: l.arquivo,
        arquivado: l.arquivado_em.is_some(),
    })
}

/// A lista, já como a tela vê; `situacao` filtra por `vencido`, `vencendo` ou `valido`.
pub async fn listar(
    db: &Db,
    f: &Filtro<'_>,
    situacao_: Option<&str>,
) -> Resultado<Vec<ResumoDocumento>> {
    let h = hoje();
    let mut l = Vec::new();
    for linha in Documentos::listar(db, f).await? {
        let r = resumo(linha, h)?;
        if situacao_.is_none_or(|s| s.is_empty() || s == r.situacao) {
            l.push(r);
        }
    }
    Ok(l)
}

/// O documento com as revisões.
pub async fn ver(db: &Db, id: i64) -> Resultado<DocumentoCompleto> {
    let l = Documentos::buscar(db, id).await?;
    Ok(DocumentoCompleto {
        resumo: resumo(l, hoje())?,
        revisoes: Documentos::revisoes(db, id).await?,
    })
}

/// Os vencidos e os que vencem em 30 dias (sem os arquivados).
pub async fn painel(db: &Db) -> Resultado<PainelDocumentos> {
    let ate = hoje() + chrono::Days::new(modelo::AVISO_DIAS as u64);
    let f = Filtro {
        vence_ate: Some(ate),
        ..Filtro::default()
    };
    let lista = listar(db, &f, None).await?;
    let vencidos = lista.iter().filter(|d| d.situacao == "vencido").count() as i64;
    Ok(PainelDocumentos {
        vencidos,
        vencendo: lista.len() as i64 - vencidos,
        lista,
    })
}

/// Grava a ficha (nova com `id` vazio); devolve o documento.
pub async fn salvar(
    db: &Db,
    id: Option<i64>,
    dados: DadosDocumento,
) -> Resultado<DocumentoCompleto> {
    let d = modelo::conferir(dados)?;
    let mut tx = db.begin().await?;
    conferir_alvo(&mut tx, &d).await?;
    let id = match id {
        None => {
            let codigo = proximo_codigo(&mut tx, "DOC").await?;
            let id = Documentos::inserir(&mut tx, &codigo, &d).await?;
            auditar::<(), _>(&mut tx, "documento", id, "criar", None, Some(&d)).await?;
            id
        }
        Some(id) => {
            let antes = Documentos::travar(&mut tx, id).await?;
            if antes.arquivado_em.is_some() {
                return Err(Erro::Regra(
                    "Documento arquivado: desarquive para mudar".into(),
                ));
            }
            let antigo = antes.dados()?;
            Documentos::atualizar(&mut tx, id, &d).await?;
            auditar(&mut tx, "documento", id, "editar", Some(&antigo), Some(&d)).await?;
            id
        }
    };
    tx.commit().await?;
    ver(db, id).await
}

/// O cliente, contrato, OS ou orçamento escolhido existe.
async fn conferir_alvo(tx: &mut eng_plataforma::Tx<'_>, d: &DadosDocumento) -> Resultado<()> {
    if let (alvo, Some(id)) = (d.alvo, d.alvo_id) {
        if alvo != AlvoDocumento::Empresa && !Documentos::alvo_existe(tx, alvo, id).await? {
            return Err(Erro::validacao(
                "alvo_id",
                "Não achei de quem é o documento",
            ));
        }
    }
    Ok(())
}

/// Guarda o arquivo no cofre: do caminho (programa instalado) ou do base64 (navegador).
pub async fn guardar(a: &ArquivoNovo) -> Resultado<(String, Guardado)> {
    if let Some(c) = a.caminho.as_deref().filter(|c| !c.trim().is_empty()) {
        return arquivos::guardar_caminho(c.trim()).await;
    }
    let nome = a.nome.clone().unwrap_or_default().trim().to_string();
    let conteudo = a.conteudo.as_deref().unwrap_or_default();
    if nome.is_empty() || conteudo.is_empty() {
        return Err(Erro::validacao("arquivo", "Escolha o arquivo"));
    }
    arquivos::validar_nome(&nome)?;
    let b64 = conteudo.split_once(',').map(|(_, b)| b).unwrap_or(conteudo);
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .map_err(|_| Erro::validacao("arquivo", "O arquivo não chegou inteiro"))?;
    if bytes.is_empty() || bytes.len() > TAMANHO_MAXIMO {
        return Err(Erro::validacao(
            "arquivo",
            "Arquivo vazio ou grande demais (até 100 MB)",
        ));
    }
    let n = nome.clone();
    let g = tokio::task::spawn_blocking(move || arquivos::guardar_bytes(&n, &bytes))
        .await
        .map_err(|e| Erro::Io(e.to_string()))??;
    Ok((nome, g))
}

/// Anexa o arquivo: ao documento `id` como revisão nova, ou cria o documento com a `ficha` e a
/// revisão 1 (tudo numa transação).
pub async fn anexar(
    db: &Db,
    id: Option<i64>,
    ficha: Option<DadosDocumento>,
    arquivo: &ArquivoNovo,
) -> Resultado<DocumentoCompleto> {
    let ficha = match (id, ficha) {
        (None, Some(f)) => Some(modelo::conferir(f)?),
        (None, None) => return Err(Erro::validacao("titulo", "Preencha a ficha do documento")),
        (Some(_), _) => None,
    };
    let (nome, g) = guardar(arquivo).await?;
    let rev = NovaRevisao {
        sha256: g.sha256,
        extensao: g.extensao,
        nome_arquivo: arquivos::nome_seguro(&nome),
        tamanho: g.tamanho as i64,
        observacao: arquivo
            .observacao
            .as_deref()
            .map(str::trim)
            .filter(|o| !o.is_empty())
            .map(String::from),
    };
    let mut tx = db.begin().await?;
    let id = match (id, ficha) {
        (Some(id), _) => {
            if Documentos::travar(&mut tx, id)
                .await?
                .arquivado_em
                .is_some()
            {
                return Err(Erro::Regra(
                    "Documento arquivado: desarquive para anexar".into(),
                ));
            }
            id
        }
        (None, Some(d)) => {
            conferir_alvo(&mut tx, &d).await?;
            let codigo = proximo_codigo(&mut tx, "DOC").await?;
            let id = Documentos::inserir(&mut tx, &codigo, &d).await?;
            auditar::<(), _>(&mut tx, "documento", id, "criar", None, Some(&d)).await?;
            id
        }
        (None, None) => unreachable!("conferido acima"),
    };
    let n = Documentos::nova_revisao(&mut tx, id, &rev).await?;
    auditar::<(), _>(
        &mut tx,
        "documento",
        id,
        &format!("revisao_{n}"),
        None,
        Some(&rev),
    )
    .await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Cria o documento com um arquivo que já está no cofre (a revisão 1), dentro da transação de quem
/// chama: a inspeção da fase 8 (F8-R08) grava o relatório em PDF junto com a inspeção, numa transação só.
/// Só o módulo dos documentos grava nas tabelas dele; por isso a inspeção passa por aqui. Devolve o id.
pub async fn criar_na_transacao(
    tx: &mut eng_plataforma::Tx<'_>,
    ficha: DadosDocumento,
    nome_arquivo: &str,
    g: &Guardado,
) -> Resultado<i64> {
    let d = modelo::conferir(ficha)?;
    conferir_alvo(tx, &d).await?;
    let codigo = proximo_codigo(tx, "DOC").await?;
    let id = Documentos::inserir(tx, &codigo, &d).await?;
    auditar::<(), _>(tx, "documento", id, "criar", None, Some(&d)).await?;
    let rev = NovaRevisao {
        sha256: g.sha256.clone(),
        extensao: g.extensao.clone(),
        nome_arquivo: arquivos::nome_seguro(nome_arquivo),
        tamanho: g.tamanho as i64,
        observacao: None,
    };
    let n = Documentos::nova_revisao(tx, id, &rev).await?;
    auditar::<(), _>(
        tx,
        "documento",
        id,
        &format!("revisao_{n}"),
        None,
        Some(&rev),
    )
    .await?;
    Ok(id)
}

/// Põe a revisão nova no documento `id` com um arquivo que já está no cofre, dentro da transação de quem chama: o
/// laudo emitido de novo (fase 12, F12-R01) vira a revisão seguinte do mesmo documento. O documento arquivado
/// recusa. Devolve o número da revisão.
pub async fn revisar_na_transacao(
    tx: &mut eng_plataforma::Tx<'_>,
    id: i64,
    nome_arquivo: &str,
    g: &Guardado,
    observacao: Option<String>,
) -> Resultado<i32> {
    if Documentos::travar(tx, id).await?.arquivado_em.is_some() {
        return Err(Erro::Regra(
            "Documento arquivado: desarquive para anexar".into(),
        ));
    }
    let rev = NovaRevisao {
        sha256: g.sha256.clone(),
        extensao: g.extensao.clone(),
        nome_arquivo: arquivos::nome_seguro(nome_arquivo),
        tamanho: g.tamanho as i64,
        observacao,
    };
    let n = Documentos::nova_revisao(tx, id, &rev).await?;
    auditar::<(), _>(
        tx,
        "documento",
        id,
        &format!("revisao_{n}"),
        None,
        Some(&rev),
    )
    .await?;
    Ok(n)
}

/// Arquiva (sai das listas e dos avisos; nada se perde) ou desarquiva.
pub async fn arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<DocumentoCompleto> {
    let mut tx = db.begin().await?;
    if !Documentos::marcar_arquivado(&mut tx, id, arquivar).await? {
        Documentos::travar(&mut tx, id).await?; // não existe → "não achei"
    } else {
        let acao = if arquivar { "arquivar" } else { "desarquivar" };
        auditar_acao(&mut tx, "documento", id, acao).await?;
    }
    tx.commit().await?;
    ver(db, id).await
}

/// Um tipo de documento para a lista da tela (1.3: a lista é editável).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct TipoUsado {
    /// O que se grava (`art`, ou o nome escrito, "Boleto").
    pub valor: String,
    /// O nome para mostrar.
    pub rotulo: String,
    /// Escrito pela pessoa (não vem no ERP).
    pub proprio: bool,
}

/// Os tipos para a lista: os que vêm no ERP e os que a pessoa já escreveu.
pub async fn tipos(db: &Db) -> Resultado<Vec<TipoUsado>> {
    let do_erp: Vec<&str> = modelo::TipoDeDocumento::TODOS
        .iter()
        .map(|t| t.as_str())
        .collect();
    let mut l: Vec<TipoUsado> = modelo::TipoDeDocumento::TODOS
        .iter()
        .map(|t| TipoUsado {
            valor: t.as_str().into(),
            rotulo: t.rotulo().into(),
            proprio: false,
        })
        .collect();
    for t in Documentos::tipos_usados(db, &do_erp).await? {
        l.push(TipoUsado {
            rotulo: t.clone(),
            valor: t,
            proprio: true,
        });
    }
    Ok(l)
}

/// O tipo do arquivo pela extensão (para ver dentro do ERP ou baixar).
pub fn tipo_mime(extensao: &str) -> &'static str {
    match extensao.to_ascii_lowercase().as_str() {
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "txt" => "text/plain",
        _ => "application/octet-stream",
    }
}

/// O conteúdo da revisão (para ver dentro do ERP ou baixar no navegador).
pub async fn conteudo(db: &Db, revisao_id: i64) -> Resultado<ConteudoArquivo> {
    let r = Documentos::revisao(db, revisao_id).await?;
    let bytes = tokio::fs::read(arquivos::caminho(&r.sha256, &r.extensao))
        .await
        .map_err(|_| {
            Erro::Regra(format!(
                "O arquivo {} não está no cofre. Restaure a pasta \"arquivos\" do backup.",
                r.nome_arquivo
            ))
        })?;
    Ok(ConteudoArquivo {
        tipo: tipo_mime(&r.extensao).into(),
        nome: r.nome_arquivo,
        conteudo: base64::engine::general_purpose::STANDARD.encode(bytes),
    })
}

/// Abre a revisão no programa padrão do computador (`pasta` = mostra o arquivo no Explorador).
/// Abre uma cópia com o nome original; o arquivo do cofre não é tocado.
pub async fn abrir(db: &Db, revisao_id: i64, pasta: bool) -> Resultado<()> {
    let r = Documentos::revisao(db, revisao_id).await?;
    tokio::task::spawn_blocking(move || {
        let c = arquivos::copia_para_abrir(&r.sha256, &r.extensao, &r.nome_arquivo, "documentos")?;
        let c = c.display().to_string();
        if pasta {
            eng_sistema::abrir::pasta(&c)
        } else {
            eng_sistema::abrir::arquivo(&c)
        }
    })
    .await
    .map_err(|e| Erro::Io(e.to_string()))?
}
