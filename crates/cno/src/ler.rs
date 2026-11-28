//! A leitura do `cno.zip` (fase 9): o `cno.csv` (uma obra por linha) e o `cno_cnaes.csv`, direto do zip, sem
//! descompactar no disco e sem abrir tudo na memória (o Brasil inteiro tem milhões de linhas).
//!
//! O CSV vem com cabeçalho, separador `,`, aspas e codificação latin-1. As colunas são achadas pelo nome sem
//! acento e sem maiúsculas ("Situação", "situacao" e "SITUACAO" são a mesma): os nomes vieram da documentação
//! (leiaute da Receita e Base dos Dados), não de um arquivo real, e a Receita já trocou acentos entre versões.

use crate::{numero, Situacao};
use chrono::NaiveDate;
use eng_plataforma::erro::{Erro, Resultado};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use ts_rs::TS;

/// Uma obra do CNO, como o Eng guarda.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ObraCno {
    /// O número do CNO (12 algarismos).
    pub cno: String,
    /// O CNO a que esta obra está ligada.
    #[ts(optional = nullable)]
    pub cno_vinculado: Option<String>,
    /// O nome da obra.
    #[ts(optional = nullable)]
    pub nome: Option<String>,
    /// A situação.
    pub situacao: Situacao,
    /// Desde quando está nesta situação.
    #[ts(optional = nullable)]
    pub data_situacao: Option<NaiveDate>,
    /// O início da obra.
    #[ts(optional = nullable)]
    pub data_inicio: Option<NaiveDate>,
    /// O registro no CNO.
    #[ts(optional = nullable)]
    pub data_registro: Option<NaiveDate>,
    /// O CNPJ do responsável (vazio quando é pessoa física: o CNO não traz o CPF).
    #[ts(optional = nullable)]
    pub cnpj_responsavel: Option<String>,
    /// A qualificação do responsável (código da Receita, 4 algarismos).
    #[ts(optional = nullable)]
    pub qualificacao: Option<String>,
    /// O nome empresarial do responsável (vazio quando é pessoa física).
    #[ts(optional = nullable)]
    pub nome_empresarial: Option<String>,
    /// O código do município na Receita (TOM, 4 algarismos).
    #[ts(optional = nullable)]
    pub municipio_codigo: Option<String>,
    /// O nome do município.
    #[ts(optional = nullable)]
    pub municipio: Option<String>,
    /// A UF (o CNO chama de "Estado").
    #[ts(optional = nullable)]
    pub uf: Option<String>,
    /// O CEP (8 algarismos).
    #[ts(optional = nullable)]
    pub cep: Option<String>,
    /// O endereço numa linha: tipo, logradouro, número, complemento e bairro.
    #[ts(optional = nullable)]
    pub endereco: Option<String>,
    /// A área total.
    #[ts(optional = nullable)]
    pub area: Option<f64>,
    /// A unidade da área (m², por exemplo).
    #[ts(optional = nullable)]
    pub unidade: Option<String>,
}

/// O nome da coluna sem acento, sem maiúsculas e sem espaços sobrando.
pub fn normalizar(nome: &str) -> String {
    let sem_acento: String = nome
        .trim()
        .trim_start_matches('\u{feff}')
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'Á' | 'À' | 'Â' | 'Ã' => 'a',
            'é' | 'ê' | 'É' | 'Ê' => 'e',
            'í' | 'Í' => 'i',
            'ó' | 'ô' | 'õ' | 'Ó' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ü' | 'Ú' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            c => c.to_ascii_lowercase(),
        })
        .collect();
    sem_acento.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Um campo do CSV em texto (latin-1 → UTF-8), sem espaços nas pontas; vazio vira `None`.
fn texto(b: &[u8]) -> Option<String> {
    let (t, _, _) = encoding_rs::WINDOWS_1252.decode(b);
    let t = t.trim();
    (!t.is_empty() && t != "nan").then(|| t.to_string())
}

/// Uma data do CNO: `AAAA-MM-DD` ou `AAAAMMDD`. Vazia, zerada ou "9999-…" (sem data) vira `None`.
pub fn data(t: &str) -> Option<NaiveDate> {
    let t = t.trim();
    if t.is_empty() || t.starts_with("9999") || t.chars().all(|c| c == '0' || c == '-') {
        return None;
    }
    NaiveDate::parse_from_str(t, "%Y-%m-%d")
        .or_else(|_| NaiveDate::parse_from_str(t, "%Y%m%d"))
        .or_else(|_| NaiveDate::parse_from_str(t, "%d/%m/%Y"))
        .ok()
}

/// A área: "1234.56" ou "1234,56" (os dois aparecem em dados da Receita).
fn area(t: &str) -> Option<f64> {
    t.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|a| *a > 0.0)
}

/// Abre a entrada do zip pelo nome, sem diferença de maiúsculas (`cno.csv` ou `CNO.CSV`).
fn entrada<'a>(
    zip: &'a mut zip::ZipArchive<File>,
    nome: &str,
) -> Resultado<zip::read::ZipFile<'a>> {
    let achado = zip
        .file_names()
        .find(|n| {
            n.rsplit('/')
                .next()
                .is_some_and(|b| b.eq_ignore_ascii_case(nome))
        })
        .map(str::to_string)
        .ok_or_else(|| {
            Erro::Regra(format!(
                "O arquivo do CNO não tem o {nome}: a Receita mudou o pacote?"
            ))
        })?;
    zip.by_name(&achado)
        .map_err(|e| Erro::Regra(format!("O {nome} do CNO não abre: {e}")))
}

/// Abre o zip do CNO.
fn abrir(caminho: &Path) -> Resultado<zip::ZipArchive<File>> {
    let f = File::open(caminho).map_err(|e| Erro::Io(format!("{}: {e}", caminho.display())))?;
    zip::ZipArchive::new(f).map_err(|e| {
        Erro::Regra(format!(
            "O arquivo do CNO está estragado ({e}): baixe de novo"
        ))
    })
}

/// O leitor de CSV do CNO sobre a entrada do zip.
fn leitor<R: Read>(r: R) -> csv::Reader<R> {
    csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(r)
}

/// As posições das colunas, pelo nome normalizado.
struct Colunas(HashMap<String, usize>);

impl Colunas {
    fn de(cab: &csv::ByteRecord) -> Colunas {
        let mapa = cab
            .iter()
            .enumerate()
            .map(|(i, b)| (normalizar(&encoding_rs::WINDOWS_1252.decode(b).0), i))
            .collect();
        Colunas(mapa)
    }

    /// A posição da primeira coluna que existe entre os nomes dados.
    fn achar(&self, nomes: &[&str]) -> Option<usize> {
        nomes.iter().find_map(|n| self.0.get(*n).copied())
    }

    fn exigir(&self, nomes: &[&str]) -> Resultado<usize> {
        self.achar(nomes).ok_or_else(|| {
            Erro::Regra(format!(
                "O arquivo do CNO não tem a coluna \"{}\": a Receita mudou o leiaute?",
                nomes[0]
            ))
        })
    }
}

/// Uma linha do `cno.csv` antes de virar [`ObraCno`]: o filtro olha só o que precisa (é barato).
pub struct Linha<'a> {
    reg: &'a csv::ByteRecord,
    col: &'a Posicoes,
}

/// As posições das colunas usadas.
struct Posicoes {
    cno: usize,
    situacao: usize,
    vinculado: Option<usize>,
    nome: Option<usize>,
    data_situacao: Option<usize>,
    data_inicio: Option<usize>,
    data_registro: Option<usize>,
    ni: Option<usize>,
    qualificacao: Option<usize>,
    nome_empresarial: Option<usize>,
    municipio_codigo: Option<usize>,
    municipio: Option<usize>,
    uf: Option<usize>,
    cep: Option<usize>,
    tipo_logradouro: Option<usize>,
    logradouro: Option<usize>,
    numero: Option<usize>,
    bairro: Option<usize>,
    complemento: Option<usize>,
    area: Option<usize>,
    unidade: Option<usize>,
}

impl Posicoes {
    fn de(c: &Colunas) -> Resultado<Posicoes> {
        Ok(Posicoes {
            cno: c.exigir(&["cno", "numero do cno"])?,
            situacao: c.exigir(&["situacao", "situacao da obra"])?,
            vinculado: c.achar(&["cno vinculado"]),
            nome: c.achar(&["nome", "nome da obra"]),
            data_situacao: c.achar(&["data da situacao"]),
            data_inicio: c.achar(&["data de inicio", "data de inicio da obra"]),
            data_registro: c.achar(&["data de registro"]),
            ni: c.achar(&["ni do responsavel"]),
            qualificacao: c.achar(&["qualificacao do responsavel"]),
            nome_empresarial: c.achar(&["nome empresarial"]),
            municipio_codigo: c.achar(&["codigo do municipio"]),
            municipio: c.achar(&["nome do municipio", "municipio"]),
            uf: c.achar(&["estado", "uf", "sigla da uf"]),
            cep: c.achar(&["cep"]),
            tipo_logradouro: c.achar(&["tipo de logradouro"]),
            logradouro: c.achar(&["logradouro"]),
            numero: c.achar(&["numero do logradouro", "numero"]),
            bairro: c.achar(&["bairro"]),
            complemento: c.achar(&["complemento"]),
            area: c.achar(&["area total", "area"]),
            unidade: c.achar(&["unidade de medida"]),
        })
    }
}

impl Linha<'_> {
    fn campo(&self, i: Option<usize>) -> Option<String> {
        i.and_then(|i| self.reg.get(i)).and_then(texto)
    }

    /// O número do CNO (12 algarismos; a Receita às vezes tira os zeros da esquerda).
    pub fn cno(&self) -> Option<String> {
        self.reg
            .get(self.col.cno)
            .and_then(|b| numero(&String::from_utf8_lossy(b)))
    }

    /// A UF em maiúsculas.
    pub fn uf(&self) -> Option<String> {
        self.campo(self.col.uf).map(|u| u.to_uppercase())
    }

    /// O nome do município, normalizado (sem acento e minúsculo), para comparar.
    pub fn municipio_normalizado(&self) -> Option<String> {
        self.campo(self.col.municipio).map(|m| normalizar(&m))
    }

    /// O código do município na Receita (sem zeros à esquerda faltando: 4 algarismos).
    pub fn municipio_codigo(&self) -> Option<String> {
        self.campo(self.col.municipio_codigo)
            .map(|c| format!("{:0>4}", c))
    }

    /// A situação.
    pub fn situacao(&self) -> Situacao {
        Situacao::do_codigo(&self.campo(Some(self.col.situacao)).unwrap_or_default())
    }

    /// A data de início.
    pub fn data_inicio(&self) -> Option<NaiveDate> {
        self.campo(self.col.data_inicio).and_then(|d| data(&d))
    }

    /// A linha inteira como [`ObraCno`].
    pub fn obra(&self) -> Option<ObraCno> {
        let c = self.col;
        let endereco = [
            [self.campo(c.tipo_logradouro), self.campo(c.logradouro)]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" "),
            self.campo(c.numero).unwrap_or_default(),
            self.campo(c.complemento).unwrap_or_default(),
            self.campo(c.bairro).unwrap_or_default(),
        ]
        .into_iter()
        .filter(|p| !p.trim().is_empty())
        .collect::<Vec<_>>()
        .join(", ");
        Some(ObraCno {
            cno: self.cno()?,
            cno_vinculado: self.campo(c.vinculado).and_then(|v| numero(&v)),
            nome: self.campo(c.nome),
            situacao: self.situacao(),
            data_situacao: self.campo(c.data_situacao).and_then(|d| data(&d)),
            data_inicio: self.data_inicio(),
            data_registro: self.campo(c.data_registro).and_then(|d| data(&d)),
            cnpj_responsavel: self
                .campo(c.ni)
                .map(|n| n.chars().filter(char::is_ascii_digit).collect::<String>())
                .filter(|n| n.len() == 14),
            qualificacao: self.campo(c.qualificacao).map(|q| format!("{:0>4}", q)),
            nome_empresarial: self.campo(c.nome_empresarial),
            municipio_codigo: self.municipio_codigo(),
            municipio: self.campo(c.municipio),
            uf: self.uf(),
            cep: self.campo(c.cep).map(|c| {
                format!(
                    "{:0>8}",
                    c.chars().filter(char::is_ascii_digit).collect::<String>()
                )
            }),
            endereco: (!endereco.is_empty()).then_some(endereco),
            area: self.campo(c.area).and_then(|a| area(&a)),
            unidade: self.campo(c.unidade),
        })
    }
}

/// Lê o `cno.csv` do zip. Para cada linha, `filtro` decide se interessa (barato: só olha os campos que usa);
/// as que interessam vão para `cada`. Devolve quantas linhas o arquivo tem. `parar` interrompe no meio.
pub fn ler_obras(
    caminho: &Path,
    mut filtro: impl FnMut(&Linha<'_>) -> bool,
    mut cada: impl FnMut(ObraCno) -> Resultado<()>,
    parar: &dyn Fn() -> bool,
) -> Resultado<u64> {
    let mut zip = abrir(caminho)?;
    let mut csv = leitor(entrada(&mut zip, "cno.csv")?);
    let col = Posicoes::de(&Colunas::de(
        csv.byte_headers()
            .map_err(|e| Erro::Regra(format!("cno.csv: {e}")))?,
    ))?;
    let mut reg = csv::ByteRecord::new();
    let mut linhas = 0u64;
    while csv
        .read_byte_record(&mut reg)
        .map_err(|e| Erro::Regra(format!("cno.csv, linha {}: {e}", linhas + 2)))?
    {
        linhas += 1;
        if linhas % 100_000 == 0 && parar() {
            return Err(Erro::Regra("Parado".into()));
        }
        let l = Linha {
            reg: &reg,
            col: &col,
        };
        if filtro(&l) {
            if let Some(o) = l.obra() {
                cada(o)?;
            }
        }
    }
    Ok(linhas)
}

/// Os CNAEs (7 algarismos) das obras pedidas, do `cno_cnaes.csv`. Sem o arquivo no zip, volta vazio.
pub fn ler_cnaes(
    caminho: &Path,
    cnos: &HashSet<String>,
) -> Resultado<HashMap<String, Vec<String>>> {
    let mut zip = abrir(caminho)?;
    let Ok(e) = entrada(&mut zip, "cno_cnaes.csv") else {
        return Ok(HashMap::new());
    };
    let mut csv = leitor(e);
    let c = Colunas::de(
        csv.byte_headers()
            .map_err(|e| Erro::Regra(format!("cno_cnaes.csv: {e}")))?,
    );
    let (i_cno, i_cnae) = (c.exigir(&["cno"])?, c.exigir(&["cnae"])?);
    let mut saida: HashMap<String, Vec<String>> = HashMap::new();
    let mut reg = csv::ByteRecord::new();
    while csv
        .read_byte_record(&mut reg)
        .map_err(|e| Erro::Regra(format!("cno_cnaes.csv: {e}")))?
    {
        let Some(cno) = reg
            .get(i_cno)
            .and_then(|b| numero(&String::from_utf8_lossy(b)))
        else {
            continue;
        };
        if !cnos.contains(&cno) {
            continue;
        }
        if let Some(cnae) = reg.get(i_cnae).and_then(texto) {
            let cnae = format!(
                "{:0>7}",
                cnae.chars()
                    .filter(char::is_ascii_digit)
                    .collect::<String>()
            );
            let l = saida.entry(cno).or_default();
            if !l.contains(&cnae) {
                l.push(cnae);
            }
        }
    }
    Ok(saida)
}
