//! Testes do gerador de PDF [F8-R06]: o texto em WinAnsi, a quebra de linha, as fotos (JPEG e PNG) e o
//! relatório inteiro, aberto de novo com o `lopdf` para conferir as páginas e o texto.

use super::layout::{preencher, Alinhamento, Bloco, EstiloTexto, ImagemDoBloco, Layout};
use super::relatorio::{
    gerar, gerar_com, AssinaturaDoRelatorio, DadosRelatorio, ItemDoRelatorio, PendenciaDoRelatorio,
    Valor,
};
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
                ..Default::default()
            })
            .collect(),
        novas: vec![PendenciaDoRelatorio {
            texto: "Cabo de aço da porta".into(),
            ..Default::default()
        }],
        corrigidas: vec![],
        continuam: vec![],
        observacoes: Some("Sem mais.".into()),
        ..Default::default()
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

/// Os dados de uma inspeção com seções, valores, imagens e assinaturas (fictícios).
fn dados_fase_11() -> DadosRelatorio {
    let valor = |chave: &str, rotulo: &str, v: &str| Valor {
        chave: chave.into(),
        rotulo: rotulo.into(),
        valor: v.into(),
    };
    DadosRelatorio {
        titulo: "Inspeção da betoneira".into(),
        empresa: "Engenharia Exemplo Ltda".into(),
        logo: Some(bytes(PNG)),
        valores: vec![
            valor("equipamento", "Equipamento", "Betoneira BT-400 Exemplo"),
            valor("obra", "Obra", "Residencial Exemplo"),
            valor("data", "Data da inspeção", "10/11/2026"),
            valor("inspetor", "Responsável técnico", "Eng. Fulano Exemplo"),
        ],
        imagens: vec![
            ("logo_cliente".into(), bytes(JPEG)),
            ("biblioteca:7".into(), bytes(PNG)),
        ],
        itens: vec![
            ItemDoRelatorio {
                texto: "Tensão de alimentação".into(),
                resposta: Some(Resposta::Conforme),
                secao: Some("Elétrica".into()),
                referencia: Some("NR-12".into()),
                valor: Some("220 V (de 200 a 240 V)".into()),
                fotos: vec![bytes(JPEG)],
                ..Default::default()
            },
            ItemDoRelatorio {
                texto: "Tipo de motor".into(),
                resposta: Some(Resposta::Informado),
                secao: Some("Elétrica".into()),
                valor: Some("Monofásico".into()),
                ..Default::default()
            },
        ],
        assinaturas: vec![AssinaturaDoRelatorio {
            papel: "Responsável na obra".into(),
            nome: "Beltrano Exemplo".into(),
            cargo: Some("Mestre de obras".into()),
            imagem: bytes(PNG),
        }],
        ..Default::default()
    }
}

/// Um modelo com o texto em Times, os títulos em Courier vermelho, título centrado, dados em grade, seções, página
/// nova, fotos e assinaturas.
fn layout_de_teste() -> Layout {
    let letra = |fonte, tamanho, cor: &str, negrito| EstiloTexto {
        fonte,
        tamanho,
        cor: cor.into(),
        negrito,
    };
    Layout {
        tema: Some("Personalizado".into()),
        cor: "#1f4e79".into(),
        titulos: letra(Familia::Courier, 20.0, "#b91c1c", true),
        subtitulos: letra(Familia::Times, 13.0, "#1f4e79", true),
        texto: letra(Familia::Times, 11.0, "#111827", false),
        rodape: Some("{equipamento} · {data}".into()),
        blocos: vec![
            Bloco::Titulo {
                texto: "Laudo da {equipamento}".into(),
                tamanho: 18.0,
                alinhamento: Alinhamento::Centro,
            },
            Bloco::Dados {
                titulo: Some("Identificação".into()),
                chaves: vec!["obra".into(), "data".into()],
                colunas: 2,
            },
            Bloco::Linha,
            Bloco::Checklist {
                titulo: Some("Perguntas".into()),
                por_secao: true,
                referencia: true,
                observacao: true,
                fotos: false,
                resumo: true,
            },
            Bloco::Texto {
                titulo: Some("Vazio".into()),
                texto: "{observacoes}".into(),
            },
            Bloco::Pagina,
            Bloco::Fotos {
                titulo: Some("Fotos".into()),
                por_linha: 3,
            },
            Bloco::Assinaturas {
                titulo: Some("Assinaturas".into()),
                colunas: 2,
            },
        ],
    }
    .conferir()
    .unwrap()
}

/// [F11-R03] o relatório segue os blocos: a letra, a ordem, os dados escolhidos, as seções, o valor, as variáveis,
/// a página nova e as assinaturas.
#[test]
fn f11_r03_relatorio_pelos_blocos() {
    let layout = layout_de_teste();
    let pdf = gerar_com(&dados_fase_11(), &layout).unwrap();
    if let Some(caminho) = std::env::var_os("ENG_PDF_AMOSTRA_11") {
        std::fs::write(caminho, &pdf).unwrap();
    }
    let doc = lopdf::Document::load_mem(&pdf).unwrap();
    assert_eq!(
        doc.get_pages().len(),
        2,
        "o bloco de página nova manda as fotos para a página 2"
    );
    let p1 = doc.extract_text(&[1]).unwrap();
    for esperado in [
        "Laudo da Betoneira BT-400 Exemplo",
        "Residencial Exemplo",
        "Elétrica",
        "Referência: NR-12",
        "Resposta: 220 V (de 200 a 240 V)",
        "Informado",
        "1 informados",
        "Betoneira BT-400 Exemplo · 10/11/2026",
    ] {
        assert!(
            p1.contains(esperado),
            "falta \"{esperado}\" na página 1: {p1}"
        );
    }
    assert!(
        !p1.contains("Vazio"),
        "o texto sem nada depois das variáveis some"
    );
    assert!(
        !p1.contains("Responsável técnico"),
        "o bloco de dados mostra só as chaves escolhidas"
    );
    let p2 = doc.extract_text(&[2]).unwrap();
    for esperado in [
        "1. Tensão de alimentação",
        "Beltrano Exemplo",
        "Mestre de obras · Responsável na obra",
    ] {
        assert!(
            p2.contains(esperado),
            "falta \"{esperado}\" na página 2: {p2}"
        );
    }
    // [F11-R07] cada parte na letra do tema: o título em Courier negrito (F6), o texto em Times (F3)
    let fontes = fontes_usadas(&doc, 1);
    assert!(
        fontes.contains(&"F6".to_string()) && fontes.contains(&"F3".to_string()),
        "{fontes:?}"
    );
    assert!(
        !fontes.contains(&"F1".to_string()),
        "nada em Helvetica: {fontes:?}"
    );
}

/// [F11-R03] o relatório padrão continua igual ao de sempre e as assinaturas só saem quando a inspeção tem.
#[test]
fn f11_r03_padrao_sem_assinaturas() {
    let doc = lopdf::Document::load_mem(&gerar(&dados(1)).unwrap()).unwrap();
    let texto = doc.extract_text(&[1]).unwrap();
    assert!(
        texto.contains("Checklist") && !texto.contains("Assinaturas"),
        "{texto}"
    );
}

/// [F11-R04] as imagens vêm pela origem (o logo da empresa, o do cliente, a biblioteca); a origem sem imagem some.
#[test]
fn f11_r04_imagens_pela_origem() {
    let imagem = |o: &str| ImagemDoBloco {
        origem: o.into(),
        altura: 40.0,
    };
    let com = |imagens: Vec<ImagemDoBloco>| Layout {
        blocos: vec![Bloco::Imagens {
            imagens,
            alinhamento: Alinhamento::Espalhado,
        }],
        ..Layout::padrao()
    };
    let contar = |l: &Layout| {
        let doc = lopdf::Document::load_mem(&gerar_com(&dados_fase_11(), l).unwrap()).unwrap();
        doc.objects
            .values()
            .filter(|o| {
                o.as_stream().is_ok_and(|s| {
                    s.dict
                        .get(b"Subtype")
                        .is_ok_and(|t| t.as_name().is_ok_and(|n| n == b"Image"))
                })
            })
            .count()
    };
    let tres = com(vec![
        imagem("logo_empresa"),
        imagem("logo_cliente"),
        imagem("biblioteca:7"),
    ])
    .conferir()
    .unwrap();
    assert_eq!(contar(&tres), 3);
    let falta = com(vec![imagem("logo_cliente"), imagem("biblioteca:99")])
        .conferir()
        .unwrap();
    assert_eq!(
        contar(&falta),
        1,
        "a imagem que não veio fica de fora, sem erro"
    );
    assert!(com(vec![imagem("http://fora")]).conferir().is_err());
    assert!(com(vec![]).conferir().is_err());
    let quatro = com(vec![imagem("logo_empresa"); 4]);
    assert!(quatro.conferir().is_err(), "no máximo três por fileira");
}

/// [F11-R03] o modelo conferido: a cor, as faixas dos números e os dados conhecidos; as variáveis trocadas.
#[test]
fn f11_r03_conferir_layout() {
    let mut l = Layout::padrao();
    l.cor = "1F4E79".into();
    l.texto.tamanho = 30.0;
    l.titulos.tamanho = 5.0;
    l.subtitulos.cor = "#ABCDEF".into();
    let l = l.conferir().unwrap();
    assert_eq!(
        (l.cor.as_str(), l.texto.tamanho, l.titulos.tamanho),
        ("#1f4e79", 12.0, 12.0)
    );
    assert_eq!(l.subtitulos.cor, "#abcdef");
    let mut sem_cor = Layout::padrao();
    sem_cor.titulos.cor = "vermelho".into();
    assert!(sem_cor.conferir().is_err());
    assert!(Layout {
        cor: "azul".into(),
        ..Layout::padrao()
    }
    .conferir()
    .is_err());
    assert!(Layout {
        blocos: vec![],
        ..Layout::padrao()
    }
    .conferir()
    .is_err());
    let dado_ruim = Layout {
        blocos: vec![Bloco::Dados {
            titulo: None,
            chaves: vec!["senha".into()],
            colunas: 9,
        }],
        ..Layout::padrao()
    };
    assert!(dado_ruim.conferir().is_err());
    let valor = |k: &str| (k == "obra").then(|| "Residencial".to_string());
    assert_eq!(
        preencher("Obra {obra}{nada} {x y} {", valor),
        "Obra Residencial {x y} {"
    );
    // o JSON do modelo vai e volta igual
    let json = serde_json::to_string(&Layout::padrao()).unwrap();
    assert!(json.contains(r#""bloco":"cabecalho""#));
    assert_eq!(
        serde_json::from_str::<Layout>(&json).unwrap(),
        Layout::padrao()
    );
}

/// [F11-R03] a prévia: os dados de exemplo seguem o modelo (a medição no meio da faixa, as assinaturas pedidas, o
/// logo do cliente de exemplo) e o PDF abre.
#[test]
fn f11_r03_previa_com_dados_de_exemplo() {
    use crate::checklist::{DefinicaoItem, Formato, ItemChecklist};
    use crate::modelo_checklist::{AssinaturaPedida, DadosModelo};
    let medicao = DefinicaoItem {
        formato: Formato::Medicao,
        unidade: Some("V".into()),
        minimo: Some(200.0),
        maximo: Some(240.0),
        ..Default::default()
    };
    let m = DadosModelo {
        nome: "Modelo".into(),
        norma: None,
        descricao: None,
        itens: vec![
            ItemChecklist {
                definicao: medicao,
                ..ItemChecklist::simples("t", "Tensão")
            },
            ItemChecklist::simples("a", "A"),
            ItemChecklist::simples("b", "B"),
            ItemChecklist::simples("c", "C"),
        ],
        assinaturas: vec![AssinaturaPedida {
            papel: "Responsável na obra".into(),
            obrigatoria: true,
        }],
        relatorio: Layout {
            blocos: vec![
                Bloco::Imagens {
                    imagens: vec![ImagemDoBloco {
                        origem: "logo_cliente".into(),
                        altura: 40.0,
                    }],
                    alinhamento: Alinhamento::Direita,
                },
                Bloco::Checklist {
                    titulo: None,
                    por_secao: false,
                    referencia: false,
                    observacao: true,
                    fotos: false,
                    resumo: false,
                },
                Bloco::Pendencias {
                    titulo: Some("Pendências".into()),
                },
                Bloco::Assinaturas {
                    titulo: None,
                    colunas: 2,
                },
            ],
            ..Layout::padrao()
        },
        laudo: Layout::laudo_padrao(),
    };
    let d = super::exemplo::dados_de_exemplo(&m, "Relatório", "Engenharia Exemplo", None);
    assert_eq!(d.itens[0].valor.as_deref(), Some("220 V (de 200 a 240 V)"));
    assert_eq!(d.itens[0].resposta, Some(Resposta::Conforme));
    assert_eq!(
        d.itens[3].resposta,
        Some(Resposta::NaoConforme),
        "a quarta pergunta mostra o não conforme"
    );
    assert_eq!(d.novas.len(), 1);
    let doc = lopdf::Document::load_mem(&gerar_com(&d, &m.relatorio).unwrap()).unwrap();
    let texto = doc.extract_text(&[1]).unwrap();
    assert!(
        texto.contains("Nome de exemplo") && texto.contains("Responsável na obra"),
        "{texto}"
    );
}

/// As fontes (F1 a F6) que a página `n` usa.
fn fontes_usadas(doc: &lopdf::Document, n: u32) -> Vec<String> {
    let id = doc.get_pages()[&n];
    let conteudo = doc.get_and_decode_page_content(id).unwrap();
    let mut f: Vec<String> = conteudo
        .operations
        .iter()
        .filter(|o| o.operator == "Tf")
        .filter_map(|o| {
            o.operands
                .first()?
                .as_name()
                .ok()
                .map(|n| String::from_utf8_lossy(n).to_string())
        })
        .collect();
    f.sort();
    f.dedup();
    f
}

/// [F11-R07] o tema padrão: os títulos e os subtítulos em Helvetica negrito, o texto em Helvetica; o JSON de cada
/// parte vai e volta.
#[test]
fn f11_r07_tema_por_parte() {
    let l = Layout::padrao();
    assert_eq!(
        (l.titulos.tamanho, l.subtitulos.tamanho, l.texto.tamanho),
        (16.0, 12.0, 10.0)
    );
    assert!(l.titulos.negrito && !l.texto.negrito);
    let doc = lopdf::Document::load_mem(&gerar(&dados(1)).unwrap()).unwrap();
    let fontes = fontes_usadas(&doc, 1);
    assert_eq!(
        fontes,
        vec!["F1".to_string(), "F2".to_string()],
        "só Helvetica"
    );
    let json = serde_json::to_value(&l).unwrap();
    assert_eq!(json["subtitulos"]["fonte"], "helvetica");
}

/// [F12-R02] o laudo padrão com os dados de exemplo: o número no título, a norma, a conclusão sugerida com as
/// recomendações; o relatório da inspeção não aceita o bloco de conclusão.
#[test]
fn f12_r02_laudo_padrao() {
    use crate::checklist::ItemChecklist;
    use crate::modelo_checklist::{conferir_modelo, AssinaturaPedida, DadosModelo};
    let m = DadosModelo {
        nome: "Betoneira".into(),
        norma: Some("NR-12, NR-18".into()),
        descricao: None,
        itens: ["Correia", "Coroa", "Tambor", "Freio"]
            .iter()
            .enumerate()
            .map(|(k, t)| ItemChecklist::simples(format!("i{k}"), *t))
            .collect(),
        assinaturas: vec![AssinaturaPedida {
            papel: "Responsável técnico".into(),
            obrigatoria: true,
        }],
        relatorio: Layout::padrao(),
        laudo: Layout::laudo_padrao(),
    };
    let d = super::exemplo::dados_de_exemplo(&m, "Relatório", "Engenharia Exemplo", None);
    let pdf = gerar_com(&d, &m.laudo).unwrap();
    if let Some(caminho) = std::env::var_os("ENG_PDF_AMOSTRA_12") {
        std::fs::write(caminho, &pdf).unwrap();
    }
    let doc = lopdf::Document::load_mem(&pdf).unwrap();
    let paginas: Vec<u32> = doc.get_pages().keys().copied().collect();
    let texto = doc.extract_text(&paginas).unwrap();
    for esperado in [
        "Laudo técnico LAU-2026-0001",
        "NR-12, NR-18",
        "APTO COM RESTRIÇÃO",
        "Recomendações",
        "1. Corrigir: Freio",
    ] {
        assert!(
            texto.contains(esperado),
            "falta \"{esperado}\" no laudo: {texto}"
        );
    }
    // o relatório da inspeção com o bloco de conclusão: recusado (o Eng Campo 1.3 não conhece o bloco)
    let mut ruim = m.clone();
    ruim.relatorio
        .blocos
        .push(Bloco::Conclusao { titulo: None });
    assert!(conferir_modelo(ruim).is_err());
    // o modelo antigo, sem o laudo no JSON, ganha o laudo padrão
    let mut json = serde_json::to_value(&m).unwrap();
    json.as_object_mut().unwrap().remove("laudo");
    assert_eq!(
        serde_json::from_value::<DadosModelo>(json).unwrap().laudo,
        Layout::laudo_padrao()
    );
}

/// [F14-R01] o relatório padrão fecha com o resumo das pendências em aberto, antes das assinaturas: as novas e as que
/// continuam, numeradas, só com o texto (a que continua diz desde quando); as corrigidas ficam de fora.
#[test]
fn f14_r01_resumo_das_pendencias() {
    let blocos = Layout::padrao().blocos;
    let lugar = |f: fn(&Bloco) -> bool| blocos.iter().position(f).unwrap();
    assert!(
        lugar(|b| matches!(b, Bloco::ResumoPendencias { .. }))
            < lugar(|b| matches!(b, Bloco::Assinaturas { .. }))
    );
    let mut d = dados(1);
    d.continuam = vec![PendenciaDoRelatorio {
        texto: "Freio do motor".into(),
        aberta_em: chrono::NaiveDate::from_ymd_opt(2026, 11, 2),
        ..Default::default()
    }];
    d.corrigidas = vec![PendenciaDoRelatorio {
        texto: "Placa de capacidade".into(),
        ..Default::default()
    }];
    let doc = lopdf::Document::load_mem(&gerar(&d).unwrap()).unwrap();
    // o resumo pode começar na penúltima página (fase 18: o título de cada lista ocupa uma linha a mais)
    let paginas: Vec<u32> = (1..=doc.get_pages().len() as u32).collect();
    let texto = doc.extract_text(&paginas).unwrap();
    let resumo = &texto[texto.rfind("Resumo das pendências").expect(&texto)..];
    assert!(
        resumo.contains("1. Cabo de aço da porta")
            && resumo.contains("2. Freio do motor (aberta desde 02/11/2026)")
            && !resumo.contains("Placa de capacidade"),
        "{resumo}"
    );
    // sem pendência em aberto, o bloco diz isso
    let mut vazio = dados(1);
    vazio.novas.clear();
    let doc = lopdf::Document::load_mem(&gerar(&vazio).unwrap()).unwrap();
    let texto = doc.extract_text(&[doc.get_pages().len() as u32]).unwrap();
    assert!(texto.contains("Nenhuma pendência em aberto."), "{texto}");
}

/// [F18-R03] o resumo separa as pendências do dono do equipamento (com o nome dele) das pendências da obra, e cada
/// pendência da inspeção diz quem resolve.
#[test]
fn f18_r03_resumo_separado() {
    use crate::checklist::Responsavel;
    let mut d = dados(1);
    d.dono = Some("Locadora Exemplo".into());
    d.continuam = vec![PendenciaDoRelatorio {
        texto: "Guarda-corpo do pavimento".into(),
        responsavel: Responsavel::Obra,
        ..Default::default()
    }];
    let doc = lopdf::Document::load_mem(&gerar(&d).unwrap()).unwrap();
    let paginas: Vec<u32> = (1..=doc.get_pages().len() as u32).collect();
    let texto = doc.extract_text(&paginas).unwrap();
    let resumo = &texto[texto.rfind("Resumo das pendências").expect(&texto)..];
    let dono = resumo.find("Pendências de Locadora Exemplo").expect(resumo);
    let obra = resumo.find("Pendências da obra").expect(resumo);
    assert!(dono < obra, "{resumo}");
    assert!(
        resumo[dono..obra].contains("1. Cabo de aço da porta"),
        "{resumo}"
    );
    assert!(
        resumo[obra..].contains("1. Guarda-corpo do pavimento"),
        "{resumo}"
    );
    assert!(
        texto.contains("Responsável: Obra") && texto.contains("Responsável: Locadora Exemplo"),
        "{texto}"
    );
}

/// [F18-R04] o relatório da obra com só a parte dela: as perguntas e as pendências da obra; o título diz isso.
#[test]
fn f18_r04_so_da_obra() {
    use crate::checklist::Responsavel;
    let mut d = dados(2);
    d.itens[1].responsavel = Responsavel::Obra;
    d.continuam = vec![PendenciaDoRelatorio {
        texto: "Isolamento da área".into(),
        responsavel: Responsavel::Obra,
        ..Default::default()
    }];
    let obra = d.so_da_obra();
    assert_eq!(obra.itens.len(), 1);
    assert_eq!(obra.itens[0].texto, d.itens[1].texto);
    assert!(obra.novas.is_empty(), "a nova do dono fica de fora");
    assert_eq!(obra.continuam.len(), 1);
    assert!(obra.titulo.ends_with("parte da obra"));
    assert!(gerar(&obra).unwrap().starts_with(b"%PDF"));
}
