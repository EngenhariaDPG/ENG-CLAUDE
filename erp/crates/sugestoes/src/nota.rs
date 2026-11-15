//! A leitura da nota fiscal para lançar a conta a pagar (ou conferir a receber): do **XML** (NF-e,
//! NFS-e no padrão ABRASF ou a nacional) os campos saem pelas marcas, sem IA; do **PDF** sai o texto,
//! as regras acham CNPJ, valor, datas e número, e a IA (se houver) completa o que faltou — o nome
//! de quem emitiu e a descrição. Foto da nota ainda não: precisaria de OCR.

use crate::{perguntar, Sugestao, SEM_IA};
use chrono::NaiveDate;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::config::ConfigIa;
use eng_sistema::ia::{Esquema, Ia};
use quick_xml::events::Event;
use quick_xml::Reader;
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// O que se leu da nota (tudo opcional: o que não se achou fica vazio para a pessoa preencher).
#[derive(Debug, Clone, Default, Serialize, TS, PartialEq)]
pub struct DadosNota {
    /// Quem emitiu (razão social).
    pub emitente: Option<String>,
    /// CNPJ (ou CPF) de quem emitiu, só os dígitos.
    pub documento: Option<String>,
    /// Número da nota.
    pub numero: Option<String>,
    /// Data de emissão.
    pub emissao: Option<NaiveDate>,
    /// Vencimento (a primeira duplicata).
    pub vencimento: Option<NaiveDate>,
    /// Valor (o líquido, quando a nota diz).
    #[ts(type = "string | null")]
    pub valor: Option<Decimal>,
    /// O que foi vendido ou prestado (o primeiro item ou a discriminação).
    pub descricao: Option<String>,
    /// De onde veio: `xml` ou `pdf`.
    pub origem: String,
}

/// O XML em pares (caminho das marcas, texto), na ordem. O texto de uma marca junta os pedaços e
/// as entidades (`&amp;` vira `&`).
fn folhas(xml: &str) -> Vec<(String, String)> {
    let mut r = Reader::from_str(xml);
    let mut pilha: Vec<String> = Vec::new();
    let mut texto = String::new();
    let mut l = Vec::new();
    loop {
        match r.read_event() {
            Ok(Event::Start(e)) => {
                pilha.push(e.local_name().into_inner().to_string());
                texto.clear();
            }
            Ok(Event::Text(t)) => texto.push_str(&t),
            Ok(Event::CData(t)) => texto.push_str(&t),
            Ok(Event::GeneralRef(e)) => texto.push_str(match &*e {
                "amp" => "&",
                "lt" => "<",
                "gt" => ">",
                "quot" => "\"",
                "apos" => "'",
                _ => "",
            }),
            Ok(Event::End(_)) => {
                let t = texto.trim();
                if !t.is_empty() {
                    l.push((pilha.join("/"), t.to_string()));
                }
                texto.clear();
                pilha.pop();
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    l
}

/// O texto da primeira das `marcas` (em ordem de preferência) que aparece no XML; com `dentro`,
/// só as que estão dentro de uma dessas marcas (o emitente, não o destinatário).
fn achar(f: &[(String, String)], marcas: &[&str], dentro: &[&str]) -> Option<String> {
    marcas.iter().find_map(|m| {
        f.iter()
            .find(|(c, _)| {
                let fim = c.rsplit('/').next().unwrap_or("");
                m.eq_ignore_ascii_case(fim)
                    && (dentro.is_empty() || dentro.iter().any(|d| c.contains(d)))
            })
            .map(|(_, t)| t.clone())
    })
}

/// "2026-11-10T09:00:00-03:00" ou "2026-11-10" → a data.
fn data_iso(t: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(t.get(..10)?, "%Y-%m-%d").ok()
}

/// Só os dígitos.
fn digitos(t: &str) -> String {
    t.chars().filter(char::is_ascii_digit).collect()
}

/// Lê o XML da NF-e ou da NFS-e.
pub fn de_xml(xml: &str) -> DadosNota {
    let f = folhas(xml);
    let emit = ["emit", "Prestador", "prest"];
    DadosNota {
        emitente: achar(&f, &["xNome", "RazaoSocial", "xFant"], &emit),
        documento: achar(&f, &["CNPJ", "Cnpj", "CPF", "Cpf"], &emit).map(|d| digitos(&d)),
        numero: achar(&f, &["nNF", "nNFSe", "Numero"], &[]),
        emissao: achar(&f, &["dhEmi", "dEmi", "DataEmissao", "dhProc"], &[])
            .and_then(|d| data_iso(&d)),
        vencimento: achar(&f, &["dVenc"], &[]).and_then(|d| data_iso(&d)),
        valor: achar(
            &f,
            &["vLiq", "ValorLiquidoNfse", "vNF", "ValorServicos", "vServ"],
            &[],
        )
        .and_then(|v| v.trim().parse().ok()),
        descricao: achar(&f, &["xProd", "Discriminacao", "xDescServ"], &[])
            .map(|d| d.chars().take(200).collect()),
        origem: "xml".into(),
    }
}

/// O texto logo depois do primeiro dos `rotulos` (em ordem de preferência) que aparece.
fn depois_de<'a>(t: &'a str, rotulos: &[&str]) -> Option<&'a str> {
    let baixo = t.to_lowercase();
    rotulos
        .iter()
        .find_map(|r| baixo.find(r).map(|i| i + r.len()))
        .and_then(|i| t.get(i..))
}

/// O primeiro valor em reais no texto ("1.234,56").
fn primeiro_valor(t: &str) -> Option<Decimal> {
    t.split(|c: char| c.is_whitespace() || c == '$' || c == ':')
        .map(|p| p.trim_matches(|c: char| !c.is_ascii_digit()))
        .find(|p| p.len() >= 4 && p.as_bytes()[p.len() - 3] == b',')
        .and_then(|p| p.replace('.', "").replace(',', ".").parse().ok())
}

/// A primeira data dd/mm/aaaa no texto.
fn primeira_data(t: &str) -> Option<NaiveDate> {
    let b = t.as_bytes();
    (0..b.len().saturating_sub(9)).find_map(|i| {
        let s = t.get(i..i + 10)?;
        (b[i + 2] == b'/' && b[i + 5] == b'/')
            .then(|| NaiveDate::parse_from_str(s, "%d/%m/%Y").ok())
            .flatten()
    })
}

/// O primeiro CNPJ (14 dígitos com a pontuação) que não é o `proprio`.
fn primeiro_cnpj(t: &str, proprio: Option<&str>) -> Option<String> {
    let b = t.as_bytes();
    (0..b.len().saturating_sub(17)).find_map(|i| {
        let s = t.get(i..i + 18)?;
        let ok = b[i + 2] == b'.' && b[i + 6] == b'.' && b[i + 10] == b'/' && b[i + 15] == b'-';
        let d = digitos(s);
        (ok && d.len() == 14 && Some(d.as_str()) != proprio).then_some(d)
    })
}

/// O que as regras acham no texto do PDF.
pub fn de_texto(t: &str, proprio_cnpj: Option<&str>) -> DadosNota {
    let valor = depois_de(
        t,
        &[
            "valor líquido",
            "valor liquido",
            "valor total da nota",
            "valor total",
            "total da nota",
            "valor do serviço",
            "valor dos serviços",
        ],
    )
    .and_then(primeiro_valor)
    .or_else(|| primeiro_valor(t));
    let numero = depois_de(
        t,
        &[
            "número da nota",
            "numero da nota",
            "nº da nota",
            "nfs-e nº",
            "nota fiscal nº",
            "número:",
            "nº",
        ],
    )
    .and_then(|r| {
        r.split_whitespace()
            .map(digitos)
            .find(|d| !d.is_empty() && d.len() <= 15)
    });
    DadosNota {
        emitente: None,
        documento: primeiro_cnpj(t, proprio_cnpj),
        numero,
        emissao: depois_de(t, &["emissão", "emissao"])
            .and_then(primeira_data)
            .or_else(|| primeira_data(t)),
        vencimento: depois_de(t, &["vencimento"]).and_then(primeira_data),
        valor,
        descricao: None,
        origem: "pdf".into(),
    }
}

/// Completa com a IA o que as regras não acharam no texto (nunca troca o que elas acharam).
async fn completar(
    ia_srv: &Ia,
    cfg: &ConfigIa,
    texto: &str,
    mut n: DadosNota,
) -> Sugestao<DadosNota> {
    let trecho: String = texto.chars().take(3500).collect();
    let sistema = "Você lê o texto de uma nota fiscal brasileira e copia os dados dela. Copie como está no texto; \
o que não estiver no texto fica null. Emitente é quem prestou o serviço ou vendeu (prestador/emitente), não o tomador.";
    let esquema = Esquema::Objeto(vec![
        ("emitente", Esquema::Opcional(Box::new(Esquema::Mensagem))),
        ("descricao", Esquema::Opcional(Box::new(Esquema::Mensagem))),
        ("vencimento", Esquema::Opcional(Box::new(Esquema::Data))),
    ]);
    match perguntar(
        ia_srv,
        cfg,
        sistema,
        &format!("Texto da nota:\n{trecho}"),
        &esquema,
        300,
    )
    .await
    {
        Ok(r) => {
            let txt = |k: &str| {
                r[k].as_str()
                    .map(str::trim)
                    .filter(|x| !x.is_empty())
                    .map(String::from)
            };
            n.emitente = n.emitente.or_else(|| txt("emitente"));
            n.descricao = n
                .descricao
                .or_else(|| txt("descricao").map(|d| d.chars().take(200).collect()));
            n.vencimento = n
                .vencimento
                .or_else(|| txt("vencimento").and_then(|d| data_iso(&d)));
            Sugestao::da_ia(n)
        }
        Err(aviso) => Sugestao::sem_ia(n, aviso),
    }
}

/// Lê a nota (`nome` do arquivo e o conteúdo). `proprio_cnpj`: o da empresa, para não confundir o
/// tomador com quem emitiu.
pub async fn ler(
    ia_srv: &Ia,
    cfg: &ConfigIa,
    nome: &str,
    conteudo: &[u8],
    proprio_cnpj: Option<&str>,
) -> Resultado<Sugestao<DadosNota>> {
    let inicio = String::from_utf8_lossy(&conteudo[..conteudo.len().min(64)])
        .trim_start_matches('\u{feff}')
        .trim_start()
        .to_string();
    if inicio.starts_with('<') {
        let xml = String::from_utf8_lossy(conteudo);
        return Ok(Sugestao::sem_ia(
            de_xml(&xml),
            "Lido do XML da nota (sem a IA: os campos vêm das marcas)",
        )
        .sem_aviso());
    }
    if !conteudo.starts_with(b"%PDF") {
        return Err(Erro::validacao(
            "arquivo",
            format!("{nome}: mande o XML ou o PDF da nota (foto ainda não dá para ler)"),
        ));
    }
    let texto = pdf_extract::extract_text_from_mem(conteudo)
        .map_err(|e| Erro::validacao("arquivo", format!("{nome}: não consegui ler o PDF ({e})")))?;
    if texto.trim().len() < 30 {
        return Err(Erro::validacao(
            "arquivo",
            format!("{nome}: o PDF não tem texto (é uma imagem escaneada); digite os dados"),
        ));
    }
    let n = de_texto(&texto, proprio_cnpj);
    Ok(match crate::ia_pronta(cfg) {
        true => completar(ia_srv, cfg, &texto, n).await,
        false => Sugestao::sem_ia(n, SEM_IA),
    })
}

impl<T> Sugestao<T> {
    /// A mesma sugestão, sem aviso (o caminho sem IA é o certo, como no XML).
    pub fn sem_aviso(mut self) -> Self {
        self.aviso = None;
        self
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    const NFE: &str = r#"<?xml version="1.0"?><nfeProc><NFe><infNFe><ide><nNF>4521</nNF><dhEmi>2026-11-10T09:00:00-03:00</dhEmi></ide>
<emit><CNPJ>11222333000181</CNPJ><xNome>Fornecedora Exemplo Ltda</xNome></emit>
<dest><CNPJ>98765432000198</CNPJ><xNome>Engenharia Exemplo</xNome></dest>
<det nItem="1"><prod><xProd>Filtro de ar G4</xProd></prod></det>
<total><ICMSTot><vNF>1250.40</vNF></ICMSTot></total><cobr><dup><dVenc>2026-12-10</dVenc></dup></cobr></infNFe></NFe></nfeProc>"#;

    const NFSE: &str = r#"<CompNfse><Nfse><InfNfse><Numero>88</Numero><DataEmissao>2026-11-05T10:00:00</DataEmissao>
<Servico><Valores><ValorServicos>3000.00</ValorServicos></Valores><Discriminacao>Manutenção preventiva</Discriminacao></Servico>
<PrestadorServico><IdentificacaoPrestador><CpfCnpj><Cnpj>11222333000181</Cnpj></CpfCnpj></IdentificacaoPrestador><RazaoSocial>Prestadora Exemplo</RazaoSocial></PrestadorServico>
<ValoresNfse><ValorLiquidoNfse>2835.00</ValorLiquidoNfse></ValoresNfse></InfNfse></Nfse></CompNfse>"#;

    #[test]
    fn xml_da_nfe_e_da_nfse() {
        let n = de_xml(NFE);
        assert_eq!(
            n.emitente.as_deref(),
            Some("Fornecedora Exemplo Ltda"),
            "o emitente, não o destinatário"
        );
        assert_eq!(n.documento.as_deref(), Some("11222333000181"));
        assert_eq!(
            (n.numero.as_deref(), n.valor),
            (Some("4521"), Some(dec!(1250.40)))
        );
        assert_eq!(n.vencimento, NaiveDate::from_ymd_opt(2026, 12, 10));
        assert_eq!(n.descricao.as_deref(), Some("Filtro de ar G4"));
        let s = de_xml(NFSE);
        assert_eq!(s.emitente.as_deref(), Some("Prestadora Exemplo"));
        assert_eq!(
            (s.numero.as_deref(), s.valor),
            (Some("88"), Some(dec!(2835.00))),
            "o líquido"
        );
        assert_eq!(s.emissao, NaiveDate::from_ymd_opt(2026, 11, 5));
    }

    #[test]
    fn texto_do_pdf() {
        let t = "PREFEITURA DE EXEMPLO  NFS-e Nº 000123\nData de emissão: 05/11/2026\nPrestador: CNPJ 11.222.333/0001-81\n\
Tomador: CNPJ 98.765.432/0001-98\nDiscriminação: manutenção\nValor dos serviços R$ 3.000,00\nValor líquido R$ 2.835,00\nVencimento 20/11/2026";
        let n = de_texto(t, Some("98765432000198"));
        assert_eq!(n.documento.as_deref(), Some("11222333000181"));
        assert_eq!(n.valor, Some(dec!(2835.00)), "o líquido vem antes do total");
        assert_eq!(n.emissao, NaiveDate::from_ymd_opt(2026, 11, 5));
        assert_eq!(n.vencimento, NaiveDate::from_ymd_opt(2026, 11, 20));
        assert_eq!(n.numero.as_deref(), Some("000123"));
        let n = de_texto(t, Some("11222333000181"));
        assert_eq!(
            n.documento.as_deref(),
            Some("98765432000198"),
            "pula o próprio"
        );
    }

    #[tokio::test]
    async fn arquivo_que_nao_e_nota() {
        let ia = Ia::default();
        let cfg = ConfigIa::default();
        assert!(ler(&ia, &cfg, "foto.jpg", &[0xff, 0xd8, 0xff], None)
            .await
            .is_err());
        let r = ler(&ia, &cfg, "nota.xml", NFE.as_bytes(), None)
            .await
            .unwrap();
        assert_eq!((r.valor.numero.as_deref(), r.aviso), (Some("4521"), None));
    }
}
