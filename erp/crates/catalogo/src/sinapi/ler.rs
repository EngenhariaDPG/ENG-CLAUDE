//! A leitura do arquivo do SINAPI (F10-R07). A Caixa publica todo mês um pacote zip com a planilha nacional
//! `SINAPI_Referência_AAAA_MM.xlsx`; o Denys baixa no site da Caixa (que recusa programas) e escolhe aqui o zip ou a
//! planilha. As abas que valem:
//!
//! | Aba | O que tem |
//! | --- | --- |
//! | ISD | insumos sem desoneração |
//! | ICD | insumos com desoneração |
//! | CSD | composições sem desoneração |
//! | CCD | composições com desoneração |
//!
//! O leiaute muda de um ano para outro, então nada é achado pela posição: a linha do cabeçalho é a que tem "Código do
//! Insumo" (ou "Código da Composição"); a descrição e a unidade vêm pelo nome; cada UF é a coluna com a sigla dela no
//! cabeçalho (ou logo acima ou abaixo). Quando ao lado da sigla há a coluna da origem do preço ("C", "CR"), o preço é a
//! coluna vizinha que tem número. O mês vem do texto "mm/aaaa" no alto da planilha ou do nome do arquivo.

use chrono::NaiveDate;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use std::io::Read;

/// As UFs que podem ter coluna de preço.
pub const UFS: [&str; 27] = [
    "AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS", "MT", "PA", "PB", "PE",
    "PI", "PR", "RJ", "RN", "RO", "RR", "RS", "SC", "SE", "SP", "TO",
];

/// Um insumo ou uma composição com o preço de cada UF.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemSinapi {
    /// Com desoneração (CD) ou sem (SD).
    pub desonerado: bool,
    /// "insumo" ou "composicao".
    pub tipo: &'static str,
    /// O código da Caixa.
    pub codigo: String,
    /// A descrição.
    pub descricao: String,
    /// A unidade (H, M2, KG…).
    pub unidade: Option<String>,
    /// O preço de cada UF.
    pub precos: BTreeMap<String, Decimal>,
}

/// O que o arquivo trouxe.
#[derive(Debug, Clone, PartialEq)]
pub struct LeituraSinapi {
    /// O mês de referência (dia 1).
    pub mes: NaiveDate,
    /// Os itens de todas as abas lidas.
    pub itens: Vec<ItemSinapi>,
}

/// O nome comparável: sem acento, minúsculo, só letras e números separados por um espaço.
fn chave(s: &str) -> String {
    eng_plataforma::texto::normalizar(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// O texto de uma célula (o número inteiro sem ".0", para o código não estragar).
fn celula(c: &calamine::Data) -> String {
    use calamine::Data;
    match c {
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) if f.fract() == 0.0 && f.abs() < 1e15 => format!("{}", *f as i64),
        Data::Float(f) => f.to_string(),
        Data::Int(i) => i.to_string(),
        Data::DateTime(d) => {
            let (a, m, dia, ..) = d.to_ymd_hms_milli();
            format!("{dia:02}/{m:02}/{a:04}")
        }
        Data::DateTimeIso(s) => s.clone(),
        _ => String::new(),
    }
}

/// O preço de uma célula: número da planilha ("1234.5") ou texto brasileiro ("1.234,50"). Duas casas.
pub fn preco(s: &str) -> Option<Decimal> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let normal = if t.contains(',') {
        t.replace('.', "").replace(',', ".")
    } else {
        t.to_string()
    };
    normal
        .parse::<Decimal>()
        .ok()
        .filter(|d| *d >= Decimal::ZERO)
        .map(|d| d.round_dp(2))
}

/// A planilha de dentro do pacote zip da Caixa (ou o próprio arquivo, quando já é a planilha).
fn planilha(bytes: Vec<u8>) -> Resultado<Vec<u8>> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes))
        .map_err(|_| Erro::Regra("SINAPI: o arquivo não é zip nem planilha xlsx".into()))?;
    if z.by_name("xl/workbook.xml").is_ok() {
        return Ok(bytes);
    }
    let nomes: Vec<String> = z
        .file_names()
        .filter(|n| n.to_lowercase().ends_with(".xlsx"))
        .map(String::from)
        .collect();
    let escolhido = nomes
        .iter()
        .find(|n| chave(n).contains("referencia"))
        .or_else(|| nomes.first())
        .ok_or_else(|| Erro::Regra("SINAPI: o zip não tem a planilha (.xlsx)".into()))?
        .clone();
    let mut f = z
        .by_name(&escolhido)
        .map_err(|e| Erro::Regra(format!("SINAPI: {e}")))?;
    let mut saida = Vec::new();
    f.read_to_end(&mut saida)?;
    Ok(saida)
}

/// O tipo e a desoneração pelo nome da aba (ISD, ICD, CSD, CCD); `None` para as outras abas.
fn aba(nome: &str) -> Option<(&'static str, bool)> {
    let n = chave(nome);
    let inicio = n.split(' ').next().unwrap_or("");
    match inicio {
        "isd" => Some(("insumo", false)),
        "icd" => Some(("insumo", true)),
        "csd" => Some(("composicao", false)),
        "ccd" => Some(("composicao", true)),
        _ => None,
    }
}

/// O mês "mm/aaaa" no texto (o alto da planilha) ou "AAAA_MM" no nome do arquivo.
fn mes_de(texto: &str) -> Option<NaiveDate> {
    let b = texto.as_bytes();
    for i in 0..b.len().saturating_sub(6) {
        let Some(pedaco) = texto.get(i..i + 7) else {
            continue;
        };
        if let [m1, m2, b'/', a1, a2, a3, a4] = pedaco.as_bytes() {
            if [m1, m2, a1, a2, a3, a4].iter().all(|c| c.is_ascii_digit()) {
                let (m, a) = (pedaco[..2].parse().ok()?, pedaco[3..].parse().ok()?);
                if let Some(d) =
                    NaiveDate::from_ymd_opt(a, m, 1).filter(|_| (2000..2100).contains(&a))
                {
                    return Some(d);
                }
            }
        }
    }
    None
}

/// O mês pelo nome do arquivo: "SINAPI_Referência_2026_10.xlsx" ou "SINAPI-2026-10-formato-xlsx.zip".
fn mes_do_nome(nome: &str) -> Option<NaiveDate> {
    let ns: Vec<u32> = nome
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|p| p.parse().ok())
        .collect();
    ns.windows(2)
        .find(|w| (2000..2100).contains(&w[0]) && (1..=12).contains(&w[1]))
        .and_then(|w| NaiveDate::from_ymd_opt(w[0] as i32, w[1], 1))
}

/// As colunas de uma aba: o código, a descrição, a unidade e as UFs (a coluna do preço de cada uma).
struct Colunas {
    cabecalho: usize,
    codigo: usize,
    descricao: Option<usize>,
    unidade: Option<usize>,
    ufs: Vec<(String, usize)>,
}

/// Acha o cabeçalho e as colunas numa aba.
fn colunas(linhas: &[Vec<String>]) -> Option<Colunas> {
    let (cabecalho, codigo) = linhas.iter().take(30).enumerate().find_map(|(i, l)| {
        l.iter()
            .position(|c| {
                let k = chave(c);
                k.contains("codigo do insumo")
                    || k.contains("codigo da composicao")
                    || k == "codigo"
            })
            .map(|j| (i, j))
    })?;
    let cab = &linhas[cabecalho];
    let achar = |p: &str| cab.iter().position(|c| chave(c).contains(p));
    let perto = cabecalho.saturating_sub(2)..(cabecalho + 3).min(linhas.len());
    let mut ufs = Vec::new();
    for uf in UFS {
        let col = perto
            .clone()
            .find_map(|i| linhas[i].iter().position(|c| c.trim() == uf));
        if let Some(j) = col {
            // a coluna da sigla ou a vizinha: a que tem mais números nas primeiras linhas de dado
            let numeros = |j: usize| {
                linhas
                    .iter()
                    .skip(cabecalho + 1)
                    .take(40)
                    .filter(|l| l.get(j).and_then(|c| preco(c)).is_some())
                    .count()
            };
            let melhor = if numeros(j + 1) > numeros(j) {
                j + 1
            } else {
                j
            };
            ufs.push((uf.to_string(), melhor));
        }
    }
    (!ufs.is_empty()).then(|| Colunas {
        cabecalho,
        codigo,
        descricao: achar("descricao"),
        unidade: achar("unidade"),
        ufs,
    })
}

/// Os itens de uma aba.
fn itens(linhas: &[Vec<String>], tipo: &'static str, desonerado: bool) -> Vec<ItemSinapi> {
    let Some(c) = colunas(linhas) else {
        return vec![];
    };
    let pega = |l: &Vec<String>, j: Option<usize>| {
        j.and_then(|j| l.get(j))
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    linhas
        .iter()
        .skip(c.cabecalho + 1)
        .filter_map(|l| {
            let codigo = pega(l, Some(c.codigo));
            let descricao = pega(l, c.descricao);
            if codigo.is_empty()
                || !codigo.chars().all(|x| x.is_ascii_digit())
                || descricao.is_empty()
            {
                return None;
            }
            let precos: BTreeMap<String, Decimal> = c
                .ufs
                .iter()
                .filter_map(|(uf, j)| l.get(*j).and_then(|v| preco(v)).map(|p| (uf.clone(), p)))
                .collect();
            (!precos.is_empty()).then(|| ItemSinapi {
                desonerado,
                tipo,
                codigo,
                descricao,
                unidade: Some(pega(l, c.unidade)).filter(|u| !u.is_empty()),
                precos,
            })
        })
        .collect()
}

/// Lê o arquivo escolhido (o zip da Caixa ou a planilha). `nome` ajuda a achar o mês.
pub fn ler(bytes: Vec<u8>, nome: &str) -> Resultado<LeituraSinapi> {
    use calamine::{Reader, Xlsx};
    let mut x: Xlsx<_> = Xlsx::new(std::io::Cursor::new(planilha(bytes)?))
        .map_err(|e| Erro::Regra(format!("SINAPI: {e}")))?;
    let mut mes = None;
    let mut todos = Vec::new();
    for nome_aba in x.sheet_names() {
        let Some((tipo, desonerado)) = aba(&nome_aba) else {
            continue;
        };
        let r = x
            .worksheet_range(&nome_aba)
            .map_err(|e| Erro::Regra(format!("SINAPI: {e}")))?;
        let linhas: Vec<Vec<String>> = r.rows().map(|l| l.iter().map(celula).collect()).collect();
        if mes.is_none() {
            mes = linhas
                .iter()
                .take(10)
                .flat_map(|l| l.iter())
                .find_map(|c| mes_de(c));
        }
        todos.extend(itens(&linhas, tipo, desonerado));
    }
    if todos.is_empty() {
        return Err(Erro::Regra(
            "SINAPI: a planilha não tem as abas ISD, ICD, CSD ou CCD com o código e as UFs. Escolha o arquivo \
             \"SINAPI_Referência\" do pacote da Caixa"
                .into(),
        ));
    }
    let mes = mes.or_else(|| mes_do_nome(nome)).ok_or_else(|| {
        Erro::Regra(
            "SINAPI: não achei o mês de referência na planilha nem no nome do arquivo".into(),
        )
    })?;
    Ok(LeituraSinapi { mes, itens: todos })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn preco_mes_e_aba() {
        assert_eq!(preco("1.234,56"), Some(Decimal::new(123456, 2)));
        assert_eq!(preco("27.5"), Some(Decimal::new(2750, 2)));
        assert_eq!(preco("C"), None);
        assert_eq!(
            mes_de("Mês de referência: 10/2026"),
            NaiveDate::from_ymd_opt(2026, 10, 1)
        );
        assert_eq!(
            mes_do_nome("SINAPI_Referência_2026_09.xlsx"),
            NaiveDate::from_ymd_opt(2026, 9, 1)
        );
        assert_eq!(aba("ISD"), Some(("insumo", false)));
        assert_eq!(aba("CCD - Composições"), Some(("composicao", true)));
        assert_eq!(aba("Menu"), None);
    }
}
