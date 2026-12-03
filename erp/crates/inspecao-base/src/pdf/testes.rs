//! Testes do gerador de PDF [F8-R06]: o texto em WinAnsi, a quebra de linha, as fotos (JPEG e PNG) e o
//! relatório inteiro, aberto de novo com o `lopdf` para conferir as páginas e o texto.

use super::layout::{preencher, Alinhamento, Bloco, ImagemDoBloco, Layout};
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

/// Um modelo com letra Times, título centrado, dados em grade, seções, página nova, fotos e assinaturas.
fn layout_de_teste() -> Layout {
    Layout {
        cor: "#1f4e79".into(),
        fonte: Familia::Times,
        tamanho: 11.0,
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
    let bruto = String::from_utf8_lossy(&pdf);
    assert!(bruto.contains("Times-Roman") && bruto.contains("Times-Bold"));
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
    l.tamanho = 30.0;
    let l = l.conferir().unwrap();
    assert_eq!((l.cor.as_str(), l.tamanho), ("#1f4e79", 12.0));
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
