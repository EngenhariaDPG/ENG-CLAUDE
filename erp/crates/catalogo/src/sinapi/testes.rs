//! Testes da leitura do SINAPI com uma planilha de exemplo no leiaute da Caixa (dados fictícios): o título com o mês,
//! o cabeçalho abaixo do título, uma aba com a UF direto no cabeçalho e outra com a sigla da UF em cima e a coluna da
//! origem do preço ao lado.

use super::ler::{ler, ItemSinapi};
use rust_decimal::Decimal;

/// A planilha de exemplo (aba Menu, ISD e CSD).
pub fn planilha_exemplo() -> Vec<u8> {
    let mut w = rust_xlsxwriter::Workbook::new();
    w.add_worksheet()
        .set_name("Menu")
        .unwrap()
        .write(0, 0, "SINAPI")
        .unwrap();
    let isd = w.add_worksheet().set_name("ISD").unwrap();
    isd.write(
        0,
        0,
        "SINAPI - Insumos sem desoneração - Mês de referência: 10/2026",
    )
    .unwrap();
    for (j, c) in [
        "Classificação",
        "Código do Insumo",
        "Descrição do Insumo",
        "Unidade",
        "MG",
        "RJ",
    ]
    .iter()
    .enumerate()
    {
        isd.write(2, j as u16, *c).unwrap();
    }
    let linhas: [(&str, f64, &str, &str, f64, f64); 2] = [
        ("MATERIAL", 88316.0, "SERVENTE DE OBRAS", "H", 23.5, 25.1),
        (
            "MATERIAL",
            370.0,
            "AREIA MEDIA - POSTO JAZIDA/FORNECEDOR",
            "M3",
            110.0,
            125.0,
        ),
    ];
    for (i, (c, cod, d, u, mg, rj)) in linhas.iter().enumerate() {
        let r = 3 + i as u32;
        isd.write(r, 0, *c).unwrap();
        isd.write(r, 1, *cod).unwrap();
        isd.write(r, 2, *d).unwrap();
        isd.write(r, 3, *u).unwrap();
        isd.write(r, 4, *mg).unwrap();
        isd.write(r, 5, *rj).unwrap();
    }
    let csd = w.add_worksheet().set_name("CSD").unwrap();
    csd.write(0, 0, "Composições sem desoneração").unwrap();
    csd.write(1, 3, "MG").unwrap();
    for (j, c) in [
        "Código da Composição",
        "Descrição",
        "Unidade",
        "Origem",
        "Custo",
    ]
    .iter()
    .enumerate()
    {
        csd.write(2, j as u16, *c).unwrap();
    }
    csd.write(3, 0, 97631.0).unwrap();
    csd.write(3, 1, "DEMOLIÇÃO DE ARGAMASSAS, DE FORMA MANUAL")
        .unwrap();
    csd.write(3, 2, "M2").unwrap();
    csd.write(3, 3, "C").unwrap();
    csd.write(3, 4, "4,87").unwrap();
    w.save_to_buffer().unwrap()
}

/// O pacote zip da Caixa com a planilha e um PDF ao lado.
pub fn pacote_exemplo() -> Vec<u8> {
    use std::io::Write;
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let op = zip::write::SimpleFileOptions::default();
    z.start_file("Leia-me.pdf", op).unwrap();
    z.write_all(b"%PDF").unwrap();
    z.start_file("SINAPI_Referência_2026_10.xlsx", op).unwrap();
    z.write_all(&planilha_exemplo()).unwrap();
    z.finish().unwrap().into_inner()
}

/// [F10-R07] a planilha: o mês do título, as duas abas, a UF ao lado da origem e o pacote zip.
#[test]
fn f10_r07_le_a_planilha_do_sinapi() {
    let l = ler(planilha_exemplo(), "qualquer.xlsx").unwrap();
    assert_eq!(l.mes, chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap());
    assert_eq!(l.itens.len(), 3);
    let servente: &ItemSinapi = l.itens.iter().find(|i| i.codigo == "88316").unwrap();
    assert_eq!(
        (
            servente.tipo,
            servente.desonerado,
            servente.unidade.as_deref()
        ),
        ("insumo", false, Some("H"))
    );
    assert_eq!(servente.precos.get("MG"), Some(&Decimal::new(2350, 2)));
    let demolicao = l.itens.iter().find(|i| i.codigo == "97631").unwrap();
    assert_eq!(demolicao.tipo, "composicao");
    assert_eq!(
        demolicao.precos.get("MG"),
        Some(&Decimal::new(487, 2)),
        "a coluna do custo, não a da origem"
    );
    let do_zip = ler(pacote_exemplo(), "SINAPI-2026-10-formato-xlsx.zip").unwrap();
    assert_eq!(do_zip.itens.len(), 3, "a planilha de dentro do pacote");
    let errado = ler(b"PK\x03\x04nada".to_vec(), "x.zip")
        .unwrap_err()
        .to_string();
    assert!(errado.contains("SINAPI"), "{errado}");
}
