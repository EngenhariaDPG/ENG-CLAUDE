//! A leitura do extrato OFX que o banco exporta (o OFX 1 em SGML, de tags sem fechamento, e o OFX 2
//! em XML). Pega de cada `<STMTTRN>` o identificador (`FITID`), o dia (`DTPOSTED`), o valor
//! (`TRNAMT`, negativo = saída) e a descrição (`NAME` e `MEMO`); do extrato, o período e o saldo
//! final. O texto vem em UTF-8 ou em Windows-1252 (o `CHARSET:1252` dos bancos brasileiros). Sem banco.

use chrono::NaiveDate;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use std::str::FromStr;

/// Um lançamento do extrato.
#[derive(Debug, Clone, PartialEq)]
pub struct LancamentoOfx {
    /// O identificador do banco (quando falta, um feito do dia, do valor e da descrição).
    pub fitid: String,
    /// O dia.
    pub data: NaiveDate,
    /// O valor (positivo entra, negativo sai).
    pub valor: Decimal,
    /// A descrição.
    pub descricao: String,
}

/// O extrato lido.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ExtratoOfx {
    /// O número da conta no arquivo (`ACCTID`).
    pub conta: Option<String>,
    /// O primeiro dia.
    pub de: Option<NaiveDate>,
    /// O último dia.
    pub ate: Option<NaiveDate>,
    /// O saldo no fim (`LEDGERBAL`).
    pub saldo_final: Option<Decimal>,
    /// Os lançamentos.
    pub lancamentos: Vec<LancamentoOfx>,
}

/// O texto do arquivo: UTF-8 quando é, senão Windows-1252.
pub fn texto(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.trim_start_matches('\u{feff}').to_string(),
        Err(_) => encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned(),
    }
}

/// O valor do elemento `<tag>` dentro de `bloco` (até o próximo `<`), sem as entidades do XML.
fn campo(bloco: &str, tag: &str) -> Option<String> {
    let abre = format!("<{tag}>");
    let ini = bloco.find(&abre)? + abre.len();
    let resto = &bloco[ini..];
    let fim = resto.find('<').unwrap_or(resto.len());
    let v = resto[..fim]
        .trim()
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&apos;", "'")
        .replace("&quot;", "\"");
    (!v.is_empty()).then_some(v)
}

/// Os blocos `<tag>…</tag>` (os agregados do OFX fecham também no SGML).
fn blocos<'a>(texto: &'a str, tag: &str) -> Vec<&'a str> {
    let (abre, fecha) = (format!("<{tag}>"), format!("</{tag}>"));
    let mut l = Vec::new();
    let mut resto = texto;
    while let Some(i) = resto.find(&abre) {
        let depois = &resto[i + abre.len()..];
        let fim = depois.find(&fecha).unwrap_or(depois.len());
        l.push(&depois[..fim]);
        resto = &depois[fim..];
    }
    l
}

/// O dia de uma data do OFX (`20261105`, `20261105120000[-3:BRT]`).
fn dia(v: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(v.get(..8)?, "%Y%m%d").ok()
}

/// O valor (aceita a vírgula decimal que alguns bancos usam).
fn valor(v: &str) -> Option<Decimal> {
    let v = v.trim().replace(' ', "");
    let v = if v.contains(',') && !v.contains('.') {
        v.replace(',', ".")
    } else {
        v.replace(',', "")
    };
    Decimal::from_str(&v).ok()
}

/// Lê o extrato. Erro se não houver nenhum lançamento nem o cabeçalho do OFX.
pub fn ler(bytes: &[u8]) -> Resultado<ExtratoOfx> {
    let t = texto(bytes);
    let maiusculo = t.to_uppercase();
    if !maiusculo.contains("<OFX>") {
        return Err(Erro::validacao(
            "arquivo",
            "Isso não parece um extrato OFX (exporte do banco no formato OFX ou Money)",
        ));
    }
    // as tags do OFX são maiúsculas; o texto dos campos fica como veio
    let t = normalizar_tags(&t);
    let mut e = ExtratoOfx {
        conta: campo(&t, "ACCTID"),
        de: campo(&t, "DTSTART").as_deref().and_then(dia),
        ate: campo(&t, "DTEND").as_deref().and_then(dia),
        saldo_final: blocos(&t, "LEDGERBAL")
            .first()
            .and_then(|b| campo(b, "BALAMT"))
            .as_deref()
            .and_then(valor),
        lancamentos: Vec::new(),
    };
    for (n, b) in blocos(&t, "STMTTRN").into_iter().enumerate() {
        let (Some(data), Some(v)) = (
            campo(b, "DTPOSTED").as_deref().and_then(dia),
            campo(b, "TRNAMT").as_deref().and_then(valor),
        ) else {
            continue;
        };
        if v.is_zero() {
            continue;
        }
        let nome = campo(b, "NAME").unwrap_or_default();
        let memo = campo(b, "MEMO").unwrap_or_default();
        let descricao = match (nome.is_empty(), memo.is_empty() || memo == nome) {
            (true, _) => memo,
            (false, true) => nome,
            (false, false) => format!("{nome} — {memo}"),
        };
        let fitid = campo(b, "FITID")
            .unwrap_or_else(|| format!("{}:{}:{}:{n}", data.format("%Y%m%d"), v, descricao));
        e.lancamentos.push(LancamentoOfx {
            fitid: fitid.chars().take(120).collect(),
            data,
            valor: v.round_dp(2),
            descricao: descricao.chars().take(250).collect(),
        });
    }
    Ok(e)
}

/// Põe em maiúsculas o nome de cada tag (`<stmttrn>` vira `<STMTTRN>`), sem mexer no texto entre elas.
fn normalizar_tags(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    let mut dentro = false;
    for c in t.chars() {
        match c {
            '<' => {
                dentro = true;
                s.push(c);
            }
            '>' => {
                dentro = false;
                s.push(c);
            }
            _ if dentro => s.extend(c.to_uppercase()),
            _ => s.push(c),
        }
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    const SGML: &str = "OFXHEADER:100\r\nDATA:OFXSGML\r\nCHARSET:1252\r\n\r\n<OFX><BANKMSGSRSV1><STMTTRNRS><STMTRS>\
        <BANKACCTFROM><BANKID>001<ACCTID>12345-6</BANKACCTFROM><BANKTRANLIST><DTSTART>20261101<DTEND>20261130\
        <STMTTRN><TRNTYPE>CREDIT<DTPOSTED>20261110120000[-3:BRT]<TRNAMT>900.00<FITID>A1<MEMO>PIX RECEBIDO CONDOMINIO</STMTTRN>\
        <STMTTRN><TRNTYPE>DEBIT<DTPOSTED>20261112<TRNAMT>-1200,00<FITID>A2<NAME>ALUGUEL<MEMO>SALA 3</STMTTRN>\
        <STMTTRN><TRNTYPE>DEBIT<DTPOSTED>20261115<TRNAMT>-12.90<NAME>TARIFA &amp; PACOTE</STMTTRN>\
        </BANKTRANLIST><LEDGERBAL><BALAMT>4687.10<DTASOF>20261130</LEDGERBAL></STMTRS></STMTTRNRS></BANKMSGSRSV1></OFX>";

    #[test]
    fn le_o_ofx_do_banco() {
        let e = ler(SGML.as_bytes()).unwrap();
        assert_eq!(e.conta.as_deref(), Some("12345-6"));
        assert_eq!(e.saldo_final, Some(dec!(4687.10)));
        assert_eq!(e.de, NaiveDate::from_ymd_opt(2026, 11, 1));
        let v: Vec<Decimal> = e.lancamentos.iter().map(|l| l.valor).collect();
        assert_eq!(v, [dec!(900.00), dec!(-1200.00), dec!(-12.90)]);
        assert_eq!(e.lancamentos[1].descricao, "ALUGUEL — SALA 3");
        assert_eq!(e.lancamentos[2].descricao, "TARIFA & PACOTE");
        assert!(
            e.lancamentos[2].fitid.starts_with("20261115:"),
            "sem FITID, um feito dos dados"
        );
    }

    #[test]
    fn xml_minusculo_e_latin1() {
        let xml = "<?xml version=\"1.0\"?><ofx><stmttrn><dtposted>20261103</dtposted><trnamt>-50.00</trnamt>\
            <fitid>X</fitid><memo>PADARIA S\u{e3}O JO\u{e3}O</memo></stmttrn></ofx>";
        let (bytes, _, _) = encoding_rs::WINDOWS_1252.encode(xml);
        let e = ler(&bytes).unwrap();
        assert_eq!(e.lancamentos[0].descricao, "PADARIA SãO JOãO");
        assert!(ler(b"nada").is_err());
    }
}
