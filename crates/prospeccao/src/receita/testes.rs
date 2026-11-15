//! Testes da leitura dos arquivos e da importação da Receita.

use super::*;

fn rec(campos: &[&str]) -> csv::ByteRecord {
    csv::ByteRecord::from(campos.to_vec())
}

/// Uma linha de estabelecimento no formato da Receita (para os testes)
pub fn linha_estab(basico: &str, uf: &str, sit: &str) -> Vec<String> {
    let mut v = vec![
        basico,
        "0001",
        "81",
        "1",
        "CONSTRUTORA ALFA",
        sit,
        "20150312",
        "00",
        "",
        "",
        "20100105",
        "4120400",
        "7112000,7111100",
        "RUA",
        "DAS FLORES",
        "100",
        "SALA 2",
        "CENTRO",
        "30140071",
        uf,
        "4123",
        "31",
        "33334444",
        "31",
        "988887777",
        "",
        "",
        "contato@alfa.com.br",
        "",
        "",
    ]
    .into_iter()
    .map(String::from)
    .collect::<Vec<_>>();
    v.truncate(30);
    v
}

#[test]
fn le_estabelecimento_ativo_da_uf() {
    let l = linha_estab("11222333", "MG", "02");
    let r = rec(&l.iter().map(|s| s.as_str()).collect::<Vec<_>>());
    let e = ler_estabelecimento(&r, &["MG".into()]).unwrap();
    assert_eq!(e.cnpj, "11222333000181");
    assert_eq!(e.cnae_principal, 4120400);
    assert_eq!(e.telefone1.as_deref(), Some("3133334444"));
    assert_eq!(e.telefone2.as_deref(), Some("31988887777"));
    assert_eq!(e.cep.as_deref(), Some("30140071"));
    assert_eq!(e.data_inicio, NaiveDate::from_ymd_opt(2010, 1, 5));
    assert!(e.matriz);
    assert!(ler_estabelecimento(&r, &["SP".into()]).is_none());
    let l = linha_estab("11222333", "MG", "08");
    let r = rec(&l.iter().map(|s| s.as_str()).collect::<Vec<_>>());
    assert!(ler_estabelecimento(&r, &["MG".into()]).is_none()); // filial com CNPJ alfanumérico (00.000.000/E08G-12, o primeiro emitido pela Receita)
    let mut l = linha_estab("00000000", "MG", "02");
    l[1] = "E08G".into();
    l[2] = "12".into();
    let r = rec(&l.iter().map(|s| s.as_str()).collect::<Vec<_>>());
    let e = ler_estabelecimento(&r, &["MG".into()]).unwrap();
    assert_eq!(e.cnpj, "00000000E08G12");
    assert!(
        eng_sistema::db::validar_cnpj(&e.cnpj).is_ok(),
        "DV do exemplo oficial confere"
    );
}

#[test]
fn le_empresa_com_capital_em_virgula() {
    let b: HashSet<i32> = [11222333].into_iter().collect();
    let r = rec(&[
        "11222333",
        "CONSTRUTORA ALFA LTDA",
        "2062",
        "49",
        "150000,00",
        "03",
        "",
    ]);
    let e = ler_empresa(&r, &b).unwrap();
    assert_eq!(e.capital_social, Decimal::from(150000));
    assert_eq!(e.porte.as_deref(), Some("03"));
    let r = rec(&["99999999", "X", "2062", "49", "1,00", "01", ""]);
    assert!(ler_empresa(&r, &b).is_none());
}

#[test]
fn latin1_vira_utf8() {
    let r = csv::ByteRecord::from(vec![b"S\xc3O PAULO".to_vec()]);
    assert_eq!(latin1(r.get(0).unwrap()), "SÃO PAULO");
}

#[test]
fn webdav_lista_meses_e_arquivos() {
    let xml = r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns">
<d:response><d:href>/public.php/webdav/Dados/Cadastros/CNPJ/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response>
<d:response><d:href>/public.php/webdav/Dados/Cadastros/CNPJ/2026-08/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response>
<d:response><d:href>/public.php/webdav/Dados/Cadastros/CNPJ/2026-09/Empresas0.zip</d:href><d:propstat><d:prop><d:getcontentlength>12345</d:getcontentlength></d:prop></d:propstat></d:response>
</d:multistatus>"#;
    let r = respostas_webdav(xml);
    assert_eq!(r.len(), 3);
    assert_eq!(mes_do_href(&r[1].0).as_deref(), Some("2026-08"));
    assert_eq!(r[2].1, 12345);
    assert!(mes_do_href(&r[0].0).is_none());
}

#[test]
fn decodifica_url() {
    assert_eq!(
        decodificar_url("Estabelecimentos%200.zip"),
        "Estabelecimentos 0.zip"
    );
    assert_eq!(decodificar_url("a%"), "a%");
}
