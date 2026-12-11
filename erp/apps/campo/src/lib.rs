//! O Eng Campo (fase 8 do acabamento, etapa E3): o aplicativo Android do RT.
//!
//! As telas e a lógica (o pareamento, a cópia dos dados, a fila, a sincronia) são TypeScript, em
//! `app/src/campo` (construídas em `app/dist-campo`). Aqui fica só o que o navegador não faz:
//! - `gerar_pdf`: o relatório em PDF, com o mesmo código do Eng ERP (`eng-erp-inspecao-base::pdf`);
//! - compartilhar o PDF (plugin `sharekit`: o menu do Android com e-mail, WhatsApp…);
//! - o GPS e o mapa da obra (fase 15: plugins `geolocation` e `opener`);
//! - o laudo técnico em PDF (fase 16, F16-R02): o mesmo `gerar_pdf`, com a conclusão e o desenho do laudo;
//! - a prévia do modelo de checklist (fase 16, F16-R03): `previa_modelo`, com os dados de exemplo do ERP.
//! O código QR do pareamento é lido pela página (`app/src/campo/leitorQr.ts`, câmera do WebView).

use base64::Engine;
use eng_erp_inspecao_base::inspecao::Resposta;
use eng_erp_inspecao_base::checklist::Responsavel;
use eng_erp_inspecao_base::laudo::Conclusao;
use eng_erp_inspecao_base::pdf::layout::Layout;
use eng_erp_inspecao_base::pdf::relatorio::{
    self, AssinaturaDoRelatorio, ConclusaoDoRelatorio, DadosRelatorio, ItemDoRelatorio, PendenciaDoRelatorio, Valor,
};
use serde::Deserialize;
use std::path::PathBuf;
use tauri::Manager;

/// Um item do relatório como a tela manda (as fotos em endereço `data:`).
#[derive(Debug, Deserialize)]
pub struct ItemDaTela {
    texto: String,
    resposta: Resposta,
    /// A seção, a referência e o valor já pronto para ler (F11-R05; o app 1.2 não manda).
    #[serde(default)]
    secao: Option<String>,
    #[serde(default)]
    referencia: Option<String>,
    #[serde(default)]
    valor: Option<String>,
    observacao: Option<String>,
    fotos: Vec<String>,
    /// De quem é a pendência da pergunta (F18-R01); sem nada, o dono do equipamento.
    #[serde(default)]
    responsavel: Responsavel,
}

/// Um dado pela chave, como a tela manda (F11-R03).
#[derive(Debug, Deserialize)]
pub struct ValorDaTela {
    chave: String,
    rotulo: String,
    valor: String,
}

/// Uma assinatura como a tela manda (o desenho em endereço `data:`; F11-R05).
#[derive(Debug, Deserialize)]
pub struct AssinaturaDaTela {
    papel: String,
    nome: String,
    cargo: Option<String>,
    imagem: String,
}

/// Uma pendência como a tela manda (a data já escrita como no Brasil).
#[derive(Debug, Deserialize)]
pub struct PendenciaDaTela {
    texto: String,
    aberta_em: Option<String>,
    observacao: Option<String>,
    fotos: Vec<String>,
    /// Quem resolve (F18-R01); sem nada, o dono do equipamento.
    #[serde(default)]
    responsavel: Responsavel,
}

/// A conclusão do laudo como a tela manda (fase 16, F16-R02).
#[derive(Debug, Deserialize)]
pub struct ConclusaoDaTela {
    situacao: Conclusao,
    parecer: String,
    recomendacoes: Vec<String>,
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
    /// Os blocos do modelo (sem modelo: o relatório de sempre).
    #[serde(default)]
    layout: Option<Layout>,
    /// Os dados pela chave.
    #[serde(default)]
    valores: Vec<ValorDaTela>,
    /// As imagens pela origem ("logo_cliente", "biblioteca:ID"), em endereço `data:`.
    #[serde(default)]
    imagens: Vec<(String, String)>,
    /// As assinaturas.
    #[serde(default)]
    assinaturas: Vec<AssinaturaDaTela>,
    /// A conclusão do laudo (F16-R02): com ela, o PDF é o laudo técnico.
    #[serde(default)]
    conclusao: Option<ConclusaoDaTela>,
    /// O nome do dono do equipamento, para os títulos das pendências (F18-R03).
    #[serde(default)]
    dono: Option<String>,
    /// O relatório da obra só com a parte dela (F18-R04).
    #[serde(default)]
    so_da_obra: bool,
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
    PendenciaDoRelatorio {
        texto,
        aberta_em: None,
        observacao: p.observacao.clone(),
        fotos: fotos(&p.fotos),
        responsavel: p.responsavel,
    }
}

/// O relatório da tela no formato do gerador de PDF; com `so_da_obra`, só a parte da obra (F18-R04).
pub fn dados(r: &RelatorioDaTela) -> DadosRelatorio {
    let d = todos_os_dados(r);
    if r.so_da_obra {
        d.so_da_obra()
    } else {
        d
    }
}

/// O relatório completo da tela no formato do gerador de PDF.
fn todos_os_dados(r: &RelatorioDaTela) -> DadosRelatorio {
    DadosRelatorio {
        titulo: r.titulo.clone(),
        rodape: r.rodape.clone(),
        logo: r.logo.as_deref().and_then(bytes_de),
        empresa: r.empresa.clone(),
        ficha: r.ficha.clone(),
        itens: r
            .itens
            .iter()
            .map(|i| ItemDoRelatorio {
                texto: i.texto.clone(),
                resposta: Some(i.resposta),
                secao: i.secao.clone(),
                referencia: i.referencia.clone(),
                valor: i.valor.clone(),
                observacao: i.observacao.clone(),
                fotos: fotos(&i.fotos),
                responsavel: i.responsavel,
            })
            .collect(),
        novas: r.novas.iter().map(pendencia).collect(),
        corrigidas: r.corrigidas.iter().map(pendencia).collect(),
        continuam: r.continuam.iter().map(pendencia).collect(),
        observacoes: r.observacoes.clone(),
        valores: r.valores.iter().map(|v| Valor { chave: v.chave.clone(), rotulo: v.rotulo.clone(), valor: v.valor.clone() }).collect(),
        imagens: r.imagens.iter().filter_map(|(o, b)| Some((o.clone(), bytes_de(b)?))).collect(),
        assinaturas: r
            .assinaturas
            .iter()
            .filter_map(|a| {
                let imagem = bytes_de(&a.imagem)?;
                Some(AssinaturaDoRelatorio { papel: a.papel.clone(), nome: a.nome.clone(), cargo: a.cargo.clone(), imagem })
            })
            .collect(),
        // o laudo do celular (F16-R02); no relatório da inspeção, vazio
        conclusao: r.conclusao.as_ref().map(|c| ConclusaoDoRelatorio {
            situacao: c.situacao,
            parecer: c.parecer.clone(),
            recomendacoes: c.recomendacoes.clone(),
        }),
        dono: r.dono.clone(),
    }
}

/// O que a prévia do modelo precisa além dele (fase 16, F16-R03): os ajustes do relatório e as imagens em `data:`.
#[derive(Debug, Deserialize)]
pub struct PreviaDaTela {
    /// O modelo como está no editor.
    modelo: eng_erp_inspecao_base::modelo_checklist::DadosModelo,
    /// O laudo (F12-R02) em vez do relatório da inspeção.
    #[serde(default)]
    laudo: bool,
    titulo: String,
    rodape: Option<String>,
    empresa: String,
    logo: Option<String>,
    /// As imagens da biblioteca e o logo do cliente, pela origem.
    #[serde(default)]
    imagens: Vec<(String, String)>,
}

/// A prévia do modelo (F16-R03): o PDF com os dados de exemplo, como no ERP, em endereço `data:` (a tela mostra
/// num quadro). O modelo é conferido como no ERP: o que não passa volta com o motivo.
fn previa(p: PreviaDaTela) -> Result<String, String> {
    use eng_erp_inspecao_base::modelo_checklist::conferir_modelo;
    use eng_erp_inspecao_base::pdf::exemplo::dados_de_exemplo;
    let m = conferir_modelo(p.modelo).map_err(|e| e.to_string())?;
    let mut exemplo = dados_de_exemplo(&m, &p.titulo, &p.empresa, p.logo.as_deref().and_then(bytes_de));
    exemplo.rodape = p.rodape;
    exemplo.imagens.extend(p.imagens.iter().filter_map(|(o, b)| Some((o.clone(), bytes_de(b)?))));
    let desenho = if p.laudo { &m.laudo } else { &m.relatorio };
    let pdf = relatorio::gerar_com(&exemplo, desenho).map_err(|e| e.to_string())?;
    Ok(format!("data:application/pdf;base64,{}", base64::engine::general_purpose::STANDARD.encode(pdf)))
}

/// O comando da prévia do modelo (F16-R03).
#[tauri::command]
async fn previa_modelo(pedido: PreviaDaTela) -> Result<String, String> {
    previa(pedido)
}

/// O desenho do PDF: o do modelo, conferido de novo (o que não passa volta ao de sempre). O de sempre é o relatório
/// da inspeção ou, com a conclusão (F16-R02), o laudo padrão.
fn desenho(r: &RelatorioDaTela) -> Layout {
    let padrao = if r.conclusao.is_some() { Layout::laudo_padrao } else { Layout::padrao };
    r.layout.clone().and_then(|l| l.conferir().ok()).unwrap_or_else(padrao)
}

/// Gera o PDF na pasta de relatórios do app e devolve o caminho (o compartilhar lê dali).
#[tauri::command]
async fn gerar_pdf(app: tauri::AppHandle, nome: String, relatorio: RelatorioDaTela) -> Result<String, String> {
    let pasta: PathBuf = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("relatorios");
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    // só o nome do arquivo (sem pastas) entra no caminho
    let nome: String = nome.chars().filter(|c| c.is_ascii_alphanumeric() || "-_.".contains(*c)).collect();
    let caminho = pasta.join(if nome.ends_with(".pdf") { nome } else { format!("{nome}.pdf") });
    let pdf = relatorio::gerar_com(&dados(&relatorio), &desenho(&relatorio)).map_err(|e| e.to_string())?;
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
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_sharekit::init())
        // fase 15 (F15-R03): o mapa (abre o ponto da obra no aplicativo de mapas)
        .plugin(tauri_plugin_opener::init());
    // o GPS só existe no celular (no computador, a página usa o do navegador)
    #[cfg(mobile)]
    let app = app.plugin(tauri_plugin_geolocation::init());
    app.invoke_handler(tauri::generate_handler![gerar_pdf, guardar_arquivo, previa_modelo])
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

    /// [F11-R05] o relatório da tela com o modelo: o valor, a seção, os dados, as imagens e as assinaturas.
    #[test]
    fn f11_r05_relatorio_com_modelo() {
        const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
        let mut layout = serde_json::to_value(Layout::padrao()).unwrap();
        layout["cor"] = "#0f766e".into();
        let r: RelatorioDaTela = serde_json::from_value(serde_json::json!({
            "titulo": "Inspeção", "rodape": null, "logo": null, "empresa": "Engenharia Exemplo",
            "ficha": [], "novas": [], "corrigidas": [], "continuam": [], "observacoes": null,
            "itens": [{ "texto": "Tensão", "resposta": "conforme", "secao": "Elétrica", "valor": "220 V (de 200 a 240 V)",
                        "observacao": null, "fotos": [] }],
            "layout": layout,
            "valores": [{ "chave": "obra", "rotulo": "Obra", "valor": "Residencial Exemplo" }],
            "imagens": [["logo_cliente", PNG], ["biblioteca:3", "data:image/png;base64,@@@"]],
            "assinaturas": [{ "papel": "Responsável na obra", "nome": "Fulano Exemplo", "cargo": null, "imagem": PNG }]
        }))
        .unwrap();
        let d = dados(&r);
        assert_eq!(d.itens[0].valor.as_deref(), Some("220 V (de 200 a 240 V)"));
        assert_eq!(d.imagens.len(), 1, "a imagem quebrada fica de fora");
        assert_eq!((d.valores.len(), d.assinaturas.len()), (1, 1));
        assert_eq!(r.layout.unwrap().cor, "#0f766e");
    }

    /// [F16-R02] com a conclusão, o PDF é o laudo: sem modelo, o desenho é o laudo padrão.
    #[test]
    fn f16_r02_laudo_do_celular() {
        let r: RelatorioDaTela = serde_json::from_value(serde_json::json!({
            "titulo": "Relatório de inspeção", "rodape": null, "logo": null, "empresa": "Engenharia Exemplo",
            "ficha": [], "itens": [], "novas": [], "corrigidas": [], "continuam": [], "observacoes": null,
            "valores": [{ "chave": "laudo", "rotulo": "Laudo", "valor": "número provisório" }],
            "conclusao": { "situacao": "apto_com_restricao", "parecer": "Pode operar.", "recomendacoes": ["Corrigir: Freio"] }
        }))
        .unwrap();
        let d = dados(&r);
        assert_eq!(d.conclusao.as_ref().unwrap().recomendacoes, vec!["Corrigir: Freio".to_string()]);
        assert_eq!(desenho(&r), Layout::laudo_padrao());
        assert!(relatorio::gerar_com(&d, &desenho(&r)).unwrap().starts_with(b"%PDF"));
    }

    /// [F16-R03] a prévia do modelo do celular: o PDF de exemplo do relatório e do laudo; o modelo sem nome volta.
    #[test]
    fn f16_r03_previa_do_modelo() {
        let p = |nome: &str, laudo: bool| PreviaDaTela {
            modelo: serde_json::from_value(serde_json::json!({ "nome": nome, "itens": [{ "id": "a", "texto": "Piso" }] })).unwrap(),
            laudo,
            titulo: "Relatório de inspeção".into(),
            rodape: None,
            empresa: "Engenharia Exemplo".into(),
            logo: None,
            imagens: vec![],
        };
        assert!(previa(p("Plataforma", false)).unwrap().starts_with("data:application/pdf;base64,"));
        assert!(previa(p("Plataforma", true)).is_ok());
        assert!(previa(p(" ", false)).is_err());
    }

    /// [F8-R14] o nome do arquivo aberto no celular fica sem pastas e sem letras perigosas.
    #[test]
    fn f8_r14_nome_seguro() {
        assert_eq!(nome_seguro("../../ART de instalação.pdf"), "ART de instalação.pdf");
        assert_eq!(nome_seguro("C:\\x\\manual:v2.pdf"), "manual_v2.pdf");
        assert_eq!(nome_seguro(".."), "arquivo");
    }
}
