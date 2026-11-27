//! O Eng Campo (fase 8 do acabamento, etapa E3): o aplicativo Android do RT.
//!
//! As telas e a lógica (o pareamento, a cópia dos dados, a fila, a sincronia) são TypeScript, em
//! `app/src/campo` (construídas em `app/dist-campo`). Aqui fica só o que o navegador não faz:
//! - `gerar_pdf`: o relatório em PDF, com o mesmo código do Eng ERP (`eng-erp-inspecao-base::pdf`);
//! - compartilhar o PDF (plugin `sharekit`: o menu do Android com e-mail, WhatsApp…);
//! O código QR do pareamento é lido pela página (`app/src/campo/leitorQr.ts`, câmera do WebView).

use base64::Engine;
use eng_erp_inspecao_base::inspecao::Resposta;
use eng_erp_inspecao_base::pdf::relatorio::{self, DadosRelatorio, ItemDoRelatorio, PendenciaDoRelatorio};
use serde::Deserialize;
use std::path::PathBuf;
use tauri::Manager;

/// Um item do relatório como a tela manda (as fotos em endereço `data:`).
#[derive(Debug, Deserialize)]
pub struct ItemDaTela {
    texto: String,
    resposta: Resposta,
    observacao: Option<String>,
    fotos: Vec<String>,
}

/// Uma pendência como a tela manda (a data já escrita como no Brasil).
#[derive(Debug, Deserialize)]
pub struct PendenciaDaTela {
    texto: String,
    aberta_em: Option<String>,
    observacao: Option<String>,
    fotos: Vec<String>,
}

/// O relatório como a tela manda (o espelho de `RelatorioCampo` em `app/src/campo/relatorio.ts`).
#[derive(Debug, Deserialize)]
pub struct RelatorioDaTela {
    titulo: String,
    rodape: Option<String>,
    logo: Option<String>,
    empresa: String,
    ficha: Vec<(String, String)>,
    itens: Vec<ItemDaTela>,
    novas: Vec<PendenciaDaTela>,
    corrigidas: Vec<PendenciaDaTela>,
    continuam: Vec<PendenciaDaTela>,
    observacoes: Option<String>,
}

/// Os bytes de um endereço `data:…;base64,…` (o que não decodifica fica de fora).
pub fn bytes_de(endereco: &str) -> Option<Vec<u8>> {
    let b64 = endereco.split_once(',').map(|(_, b)| b).unwrap_or(endereco);
    base64::engine::general_purpose::STANDARD.decode(b64.trim()).ok()
}

fn fotos(lista: &[String]) -> Vec<Vec<u8>> {
    lista.iter().filter_map(|f| bytes_de(f)).collect()
}

/// A pendência da tela no formato do PDF. A data já vem escrita (dd/mm/aaaa): ela entra no texto.
fn pendencia(p: &PendenciaDaTela) -> PendenciaDoRelatorio {
    let texto = match &p.aberta_em {
        Some(d) => format!("{} (aberta em {d})", p.texto),
        None => p.texto.clone(),
    };
    PendenciaDoRelatorio { texto, aberta_em: None, observacao: p.observacao.clone(), fotos: fotos(&p.fotos) }
}

/// O relatório da tela no formato do gerador de PDF.
pub fn dados(r: &RelatorioDaTela) -> DadosRelatorio {
    DadosRelatorio {
        titulo: r.titulo.clone(),
        rodape: r.rodape.clone(),
        logo: r.logo.as_deref().and_then(bytes_de),
        empresa: r.empresa.clone(),
        ficha: r.ficha.clone(),
        itens: r
            .itens
            .iter()
            .map(|i| ItemDoRelatorio { texto: i.texto.clone(), resposta: Some(i.resposta), observacao: i.observacao.clone(), fotos: fotos(&i.fotos) })
            .collect(),
        novas: r.novas.iter().map(pendencia).collect(),
        corrigidas: r.corrigidas.iter().map(pendencia).collect(),
        continuam: r.continuam.iter().map(pendencia).collect(),
        observacoes: r.observacoes.clone(),
    }
}

/// Gera o PDF na pasta de relatórios do app e devolve o caminho (o compartilhar lê dali).
#[tauri::command]
async fn gerar_pdf(app: tauri::AppHandle, nome: String, relatorio: RelatorioDaTela) -> Result<String, String> {
    let pasta: PathBuf = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("relatorios");
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    // só o nome do arquivo (sem pastas) entra no caminho
    let nome: String = nome.chars().filter(|c| c.is_ascii_alphanumeric() || "-_.".contains(*c)).collect();
    let caminho = pasta.join(if nome.ends_with(".pdf") { nome } else { format!("{nome}.pdf") });
    let pdf = relatorio::gerar(&dados(&relatorio)).map_err(|e| e.to_string())?;
    std::fs::write(&caminho, pdf).map_err(|e| e.to_string())?;
    Ok(caminho.to_string_lossy().into_owned())
}

/// Grava uma cópia de um arquivo do equipamento (a ART, o manual; F8-R14) na pasta de arquivos do app e
/// devolve o caminho: o compartilhar do Android abre de lá no aplicativo que o RT escolher.
#[tauri::command]
async fn guardar_arquivo(app: tauri::AppHandle, nome: String, conteudo: String) -> Result<String, String> {
    let pasta: PathBuf = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("arquivos");
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    let bytes = bytes_de(&conteudo).ok_or("O arquivo guardado no celular está estragado")?;
    let caminho = pasta.join(nome_seguro(&nome));
    std::fs::write(&caminho, bytes).map_err(|e| e.to_string())?;
    Ok(caminho.to_string_lossy().into_owned())
}

/// Só o nome do arquivo, sem pastas e só com letras seguras (o resto vira `_`).
fn nome_seguro(nome: &str) -> String {
    let base = nome.rsplit(['/', '\\']).next().unwrap_or(nome);
    let n: String = base.chars().map(|c| if c.is_alphanumeric() || "-_. ".contains(c) { c } else { '_' }).collect();
    let n = n.trim_matches(['.', ' ']).to_string();
    if n.is_empty() { "arquivo".into() } else { n }
}

/// Liga o Eng Campo: os plugins e os comandos do PDF e dos arquivos.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_sharekit::init())
        .invoke_handler(tauri::generate_handler![gerar_pdf, guardar_arquivo])
        .run(tauri::generate_context!())
        .expect("o Eng Campo não abriu");
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F8-R06] o relatório da tela vira o PDF: as fotos `data:` decodificadas, a data da pendência no texto.
    #[test]
    fn f8_r06_relatorio_da_tela() {
        const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
        let r: RelatorioDaTela = serde_json::from_value(serde_json::json!({
            "titulo": "Relatório de inspeção", "rodape": null, "logo": PNG, "empresa": "Engenharia Exemplo",
            "ficha": [["Locadora", "Locadora Exemplo"]],
            "itens": [{ "texto": "Cabo de aço", "resposta": "nao_conforme", "observacao": "Fios partidos", "fotos": [PNG, "data:image/jpeg;base64,@@@"] }],
            "novas": [{ "texto": "Cabo de aço", "aberta_em": "26/11/2026", "observacao": null, "fotos": [] }],
            "corrigidas": [], "continuam": [], "observacoes": null
        }))
        .unwrap();
        let d = dados(&r);
        assert_eq!(d.itens[0].fotos.len(), 1, "a foto quebrada fica de fora");
        assert!(d.logo.is_some());
        assert_eq!(d.novas[0].texto, "Cabo de aço (aberta em 26/11/2026)");
        let pdf = relatorio::gerar(&d).unwrap();
        assert!(pdf.starts_with(b"%PDF-1.5"));
    }

    /// [F8-R14] o nome do arquivo aberto no celular fica sem pastas e sem letras perigosas.
    #[test]
    fn f8_r14_nome_seguro() {
        assert_eq!(nome_seguro("../../ART de instalação.pdf"), "ART de instalação.pdf");
        assert_eq!(nome_seguro("C:\\x\\manual:v2.pdf"), "manual_v2.pdf");
        assert_eq!(nome_seguro(".."), "arquivo");
    }
}
