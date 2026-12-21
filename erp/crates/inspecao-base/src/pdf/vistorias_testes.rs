//! Testes do relatório de vistorias do período (fase 31, F31-R02): o resumo com os totais e uma tabela por grupo, e a
//! junção do resumo com os relatórios completos num PDF só. Os PDFs abrem de novo com o `lopdf` para conferir as
//! páginas, o texto e o que cada página herdava (as letras e o tamanho).

use super::juntar::juntar;
use super::relatorio::{gerar as gerar_inspecao, DadosRelatorio, ItemDoRelatorio};
use super::vistorias::{gerar, ColunaDoGrupo, GrupoDoResumo, LinhaDoResumo, ResumoDoPeriodo};
use crate::inspecao::Resposta;
use chrono::NaiveDate;

fn dia(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
}

/// Uma vistoria fictícia do equipamento `eq`.
fn linha(eq: i64, d: u32, nc: i64) -> LinhaDoResumo {
    LinhaDoResumo {
        data: dia(d),
        codigo: format!("INS-2026-{eq:02}{d:02}"),
        equipamento_id: eq,
        equipamento: format!("Elevador {eq} (elevador cremalheira)"),
        obra: "Residencial Exemplo, torre B, com um nome de obra comprido".into(),
        cliente: "Locadora Exemplo".into(),
        conformes: 20,
        nao_conformes: nc,
        nao_se_aplica: 2,
        pendencias_abertas: nc,
        pendencias_corrigidas: 1,
    }
}

/// Dois grupos: o primeiro com `n` vistorias de 3 equipamentos, o segundo com uma.
fn resumo(n: usize) -> ResumoDoPeriodo {
    ResumoDoPeriodo {
        empresa: "Engenharia Exemplo Ltda".into(),
        cnpj: Some("00.000.000/0001-00".into()),
        rt: Some("Eng. Exemplo · CREA-MG 000000/D".into()),
        de: dia(1),
        ate: dia(31),
        filtros: vec!["Cliente: Locadora Exemplo".into()],
        agrupado_por: "obra".into(),
        sem_coluna: ColunaDoGrupo::Obra,
        grupos: vec![
            GrupoDoResumo {
                titulo: "Obra: Residencial Exemplo".into(),
                linhas: (0..n)
                    .map(|k| linha(k as i64 % 3, 1 + (k as u32 % 28), (k % 2) as i64))
                    .collect(),
            },
            GrupoDoResumo {
                titulo: "Obra: Galpão Exemplo".into(),
                linhas: vec![linha(9, 20, 0)],
            },
        ],
        gerado_em: dia(21),
        cor: 0x1f4e79,
    }
}

/// [F31-R02] os totais somam os grupos e contam cada equipamento uma vez.
#[test]
fn f31_r02_totais() {
    let t = resumo(6).totais();
    assert_eq!((t.vistorias, t.equipamentos), (7, 4));
    assert_eq!(
        (
            t.nao_conformes,
            t.pendencias_abertas,
            t.pendencias_corrigidas
        ),
        (3, 3, 7)
    );
}

/// [F31-R02] o resumo abre de novo, traz o cabeçalho, os totais e os grupos, e a tabela passa de página.
#[test]
fn f31_r02_resumo() {
    let pdf = gerar(&resumo(80)).unwrap();
    // para olhar: ENG_PDF_AMOSTRA=/tmp/vistorias.pdf cargo test -p eng-erp-inspecao-base f31
    if let Some(caminho) = std::env::var_os("ENG_PDF_AMOSTRA") {
        std::fs::write(caminho, &pdf).unwrap();
    }
    let doc = lopdf::Document::load_mem(&pdf).unwrap();
    let paginas = doc.get_pages().len() as u32;
    assert!(
        paginas >= 3,
        "81 vistorias passam de duas páginas ({paginas})"
    );
    let primeira = doc.extract_text(&[1]).unwrap();
    for esperado in [
        "Relatório de vistorias",
        "Engenharia Exemplo Ltda",
        "Período: 01/12/2026 a 31/12/2026",
        "Cliente: Locadora Exemplo",
        "Agrupado por obra",
        "pendências corrigidas",
        "Obra: Residencial Exemplo — 80 vistorias",
        "Equipamento",
    ] {
        assert!(
            primeira.contains(esperado),
            "falta \"{esperado}\" na página 1: {primeira}"
        );
    }
    // agrupado por obra, a coluna Obra sai da tabela
    assert!(
        !primeira.contains("Obra\n") && !primeira.contains("Residencial Exemplo, torre B"),
        "{primeira}"
    );
    let ultima = doc.extract_text(&[paginas]).unwrap();
    assert!(
        ultima.contains("Galpão Exemplo — 1 vistoria") && ultima.contains("Data"),
        "{ultima}"
    );
}

/// Um relatório completo fictício de uma página.
fn completo(titulo: &str) -> Vec<u8> {
    gerar_inspecao(&DadosRelatorio {
        titulo: titulo.into(),
        empresa: "Engenharia Exemplo Ltda".into(),
        itens: vec![ItemDoRelatorio {
            texto: "Cremalheira lubrificada".into(),
            resposta: Some(Resposta::Conforme),
            ..Default::default()
        }],
        ..Default::default()
    })
    .unwrap()
}

/// [F31-R02] o resumo e dois completos viram um PDF: as páginas somam, na ordem, e cada página tem as letras e o
/// tamanho que herdava.
#[test]
fn f31_r02_juntar() {
    let partes = vec![
        gerar(&resumo(80)).unwrap(),
        completo("Vistoria A"),
        completo("Vistoria B"),
    ];
    let antes: Vec<usize> = partes
        .iter()
        .map(|p| lopdf::Document::load_mem(p).unwrap().get_pages().len())
        .collect();
    let junto = juntar(&partes).unwrap();
    let doc = lopdf::Document::load_mem(&junto).unwrap();
    let paginas = doc.get_pages();
    assert_eq!(paginas.len(), antes.iter().sum::<usize>());
    for id in paginas.values() {
        let p = doc.get_dictionary(*id).unwrap();
        assert!(
            p.has(b"Resources") && p.has(b"MediaBox"),
            "a página {id:?} perdeu o que herdava"
        );
    }
    let n = paginas.len() as u32;
    assert!(doc
        .extract_text(&[1])
        .unwrap()
        .contains("Relatório de vistorias"));
    assert!(doc.extract_text(&[n - 1]).unwrap().contains("Vistoria A"));
    assert!(doc.extract_text(&[n]).unwrap().contains("Vistoria B"));
    // um PDF só volta como está
    assert_eq!(juntar(&partes[1..2]).unwrap(), partes[1]);
}
