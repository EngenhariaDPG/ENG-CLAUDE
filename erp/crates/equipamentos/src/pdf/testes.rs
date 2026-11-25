//! Testes do gerador de PDF [F8-R06]: o texto em WinAnsi, a quebra de linha, as fotos (JPEG e PNG) e o
//! relatório inteiro, aberto de novo com o `lopdf` para conferir as páginas e o texto.

use super::relatorio::{gerar, DadosRelatorio, ItemDoRelatorio, PendenciaDoRelatorio};
use super::*;
use crate::inspecao::Resposta;
use base64::Engine;

/// Uma foto JPEG de 40×30 (fictícia, um retângulo de uma cor).
const JPEG: &str = "/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAAoHBwgHBgoICAgLCgoLDhgQDg0NDh0VFhEYIx8lJCIfIiEmKzcvJik0KSEiMEExNDk7Pj4+JS5ESUM8SDc9Pjv/2wBDAQoLCw4NDhwQEBw7KCIoOzs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozs7Ozv/wAARCAAeACgDASIAAhEBAxEB/8QAHwAAAQUBAQEBAQEAAAAAAAAAAAECAwQFBgcICQoL/8QAtRAAAgEDAwIEAwUFBAQAAAF9AQIDAAQRBRIhMUEGE1FhByJxFDKBkaEII0KxwRVS0fAkM2JyggkKFhcYGRolJicoKSo0NTY3ODk6Q0RFRkdISUpTVFVWV1hZWmNkZWZnaGlqc3R1dnd4eXqDhIWGh4iJipKTlJWWl5iZmqKjpKWmp6ipqrKztLW2t7i5usLDxMXGx8jJytLT1NXW19jZ2uHi4+Tl5ufo6erx8vP09fb3+Pn6/8QAHwEAAwEBAQEBAQEBAQAAAAAAAAECAwQFBgcICQoL/8QAtREAAgECBAQDBAcFBAQAAQJ3AAECAxEEBSExBhJBUQdhcRMiMoEIFEKRobHBCSMzUvAVYnLRChYkNOEl8RcYGRomJygpKjU2Nzg5OkNERUZHSElKU1RVVldYWVpjZGVmZ2hpanN0dXZ3eHl6goOEhYaHiImKkpOUlZaXmJmaoqOkpaanqKmqsrO0tba3uLm6wsPExcbHyMnK0tPU1dbX2Nna4uPk5ebn6Onq8vP09fb3+Pn6/9oADAMBAAIRAxEAPwCjRRRXz59kFFFFABRRRQAUUUUAFFFFABRRRQB//9k=";
/// Uma foto PNG de 1×1 (fictícia).
const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

fn bytes(b64: &str) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(b64)
        .unwrap()
}

/// [F8-R06] os acentos do português e os sinais do cp1252 saem certos; o resto vira "?".
#[test]
fn f8_r06_winansi() {
    assert_eq!(winansi("Ação é"), vec![b'A', 0xE7, 0xE3, b'o', b' ', 0xE9]);
    assert_eq!(
        winansi("€ – “x”"),
        vec![0x80, b' ', 0x96, b' ', 0x93, b'x', 0x94]
    );
    assert_eq!(winansi("✓"), vec![b'?']);
}

/// [F8-R06] a largura vem das métricas da Helvetica e a quebra respeita a largura.
#[test]
fn f8_r06_quebra_de_linha() {
    assert!((largura("A", Fonte::Normal, 10.0) - 6.67).abs() < 0.01);
    assert!(largura("A", Fonte::Negrito, 10.0) > largura("i", Fonte::Negrito, 10.0));
    let texto = "Cremalheira e pinhões lubrificados e sem desgaste aparente nos dentes";
    let linhas = quebrar(texto, Fonte::Normal, 10.0, 120.0);
    assert!(linhas.len() > 1);
    assert!(linhas
        .iter()
        .all(|l| largura(l, Fonte::Normal, 10.0) <= 120.0));
    assert_eq!(linhas.join(" "), texto, "nenhuma palavra se perde");
    assert_eq!(
        quebrar("um\ndois", Fonte::Normal, 10.0, 500.0),
        ["um", "dois"]
    );
    let enorme = quebrar(&"x".repeat(200), Fonte::Normal, 10.0, 50.0);
    assert!(
        enorme.len() > 1
            && enorme
                .iter()
                .all(|l| largura(l, Fonte::Normal, 10.0) <= 50.0)
    );
}

/// [F8-R06] o JPEG entra como está (o tamanho vem do cabeçalho); o PNG é aberto; o resto fica de fora.
#[test]
fn f8_r06_fotos() {
    let j = imagem::Imagem::ler(&bytes(JPEG)).unwrap();
    assert_eq!((j.largura, j.altura), (40, 30));
    let p = imagem::Imagem::ler(&bytes(PNG)).unwrap();
    assert_eq!((p.largura, p.altura), (1, 1));
    assert!(imagem::Imagem::ler(b"RIFF....WEBP").is_none());
    assert!(
        imagem::Imagem::ler(&[0xFF, 0xD8, 0xFF]).is_none(),
        "JPEG quebrado"
    );
}

fn dados(itens: usize) -> DadosRelatorio {
    let foto = bytes(JPEG);
    DadosRelatorio {
        titulo: "Relatório de inspeção".into(),
        rodape: Some("Locadora Exemplo — rodapé fictício".into()),
        logo: Some(bytes(PNG)),
        empresa: "Engenharia Exemplo Ltda".into(),
        ficha: vec![
            ("Locadora".into(), "Locadora Exemplo de Elevadores".into()),
            ("Obra".into(), "Residencial Exemplo, torre B".into()),
            (
                "Responsável técnico".into(),
                "Eng. Exemplo — CREA-MG 000000/D".into(),
            ),
        ],
        itens: (0..itens)
            .map(|k| ItemDoRelatorio {
                texto: format!("Item {k} do checklist de inspeção"),
                resposta: Some(if k % 3 == 0 {
                    Resposta::NaoConforme
                } else {
                    Resposta::Conforme
                }),
                observacao: Some("Observação fictícia".into()),
                fotos: vec![foto.clone(), foto.clone()],
            })
            .collect(),
        novas: vec![PendenciaDoRelatorio {
            texto: "Cabo de aço da porta".into(),
            ..Default::default()
        }],
        corrigidas: vec![],
        continuam: vec![],
        observacoes: Some("Sem mais.".into()),
    }
}

/// [F8-R06] o relatório abre de novo, tem o título, as respostas e as pendências, e cresce com as fotos.
#[test]
fn f8_r06_relatorio() {
    let curto = gerar(&dados(1)).unwrap();
    let longo = gerar(&dados(12)).unwrap();
    // para olhar o relatório: ENG_PDF_AMOSTRA=/tmp/amostra.pdf cargo test -p eng-erp-equipamentos pdf
    if let Some(caminho) = std::env::var_os("ENG_PDF_AMOSTRA") {
        std::fs::write(caminho, &longo).unwrap();
    }
    assert!(curto.starts_with(b"%PDF-1.5"));
    let doc = lopdf::Document::load_mem(&longo).unwrap();
    let paginas = doc.get_pages().len();
    assert!(
        paginas >= 3,
        "12 itens com duas fotos cada passam de uma página ({paginas})"
    );
    assert_eq!(
        lopdf::Document::load_mem(&curto).unwrap().get_pages().len(),
        1
    );
    let texto = doc.extract_text(&[1]).unwrap();
    for esperado in [
        "Relatório de inspeção",
        "Locadora Exemplo de Elevadores",
        "Não conforme",
        "Página 1 de",
    ] {
        assert!(
            texto.contains(esperado),
            "falta \"{esperado}\" na página 1: {texto}"
        );
    }
    let ultima = doc.extract_text(&[paginas as u32]).unwrap();
    assert!(
        ultima.contains("Cabo de aço da porta") && ultima.contains("Novas nesta inspeção"),
        "{ultima}"
    );
}
