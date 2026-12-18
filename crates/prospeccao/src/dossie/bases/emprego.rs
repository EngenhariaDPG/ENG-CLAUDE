//! Empregos por setor e cidade (F24-R06): os microdados públicos da RAIS (estabelecimentos) e do Novo Caged
//! (movimentações), no FTP do Ministério do Trabalho (`ftp://ftp.mtps.gov.br/pdet/microdados/`), em 7z com um texto
//! `;` dentro. Ficam só as somas por município e classe do CNAE, das UFs da base da Receita:
//! - da RAIS do ano mais novo (sai no fim do ano seguinte): os estabelecimentos com empregado e os vínculos ativos;
//! - do Novo Caged dos 12 meses mais novos: o saldo (admissões menos desligamentos).
//!
//! Os arquivos são grandes (a RAIS tem cerca de 150 MB e cada mês do Caged cerca de 20 MB), então o texto é lido
//! direto de dentro do 7z, sem descompactar no disco, e cada arquivo é apagado depois de lido.

use super::comum::{self, Colunas};
use super::fase24_repositorio::{SetorEmprego, Setores};
use super::ftp;
use chrono::{Datelike, Months};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::Db;
use std::collections::HashMap;
use std::path::Path;

/// A pasta dos microdados no FTP (a variável `ENG_BASE_EMPREGO` troca nos testes).
const FTP: &str = "ftp://ftp.mtps.gov.br/pdet/microdados";

/// As somas por (município, classe do CNAE).
type Somas = HashMap<(i32, String), SetorEmprego>;

/// Os números de um campo (o que não é número vira `None`).
fn numero(b: &[u8]) -> Option<i64> {
    std::str::from_utf8(b).ok()?.trim().parse().ok()
}

/// A classe do CNAE com 4 algarismos (a da RAIS tem 5, a subclasse do Caged tem 7).
fn classe(b: &[u8]) -> Option<String> {
    let d: String = b
        .iter()
        .filter(|c| c.is_ascii_digit())
        .map(|&c| c as char)
        .collect();
    (d.len() >= 4 && d != "0000").then(|| d[..4].to_string())
}

/// O município de 6 algarismos, se a UF dele entra na importação.
fn municipio(b: &[u8], ufs: &[String]) -> Option<i32> {
    let m = numero(b).filter(|m| (110_000..=539_999).contains(m))? as i32;
    comum::uf_aceita(ufs, comum::uf_do_codigo(m as u32)).then_some(m)
}

/// O arquivo de dentro do 7z é o dos dados? Os microdados vêm em `.txt`, `.csv` ou `.COMT` (a RAIS mais nova) e às
/// vezes sem extensão; os documentos que podem vir junto (layout, leia-me) ficam de fora (F28-R03).
fn e_dados(nome: &str) -> bool {
    let n = nome.to_lowercase();
    let arquivo = n.rsplit(['/', '\\']).next().unwrap_or(&n);
    let documento = [".pdf", ".doc", ".docx", ".xls", ".xlsx", ".odt", ".ods", ".html", ".htm", ".md", ".rtf"]
        .iter()
        .any(|x| arquivo.ends_with(x))
        || arquivo.starts_with("leia")
        || arquivo.starts_with("layout")
        || arquivo.starts_with("readme");
    !documento
}

/// Lê o primeiro texto (`.txt` ou `.csv`) de dentro do 7z: `preparar` acha as colunas no cabeçalho e devolve o que
/// faz com cada linha (os campos vêm em bytes, para não converter o que não se usa). Devolve as linhas lidas.
pub fn ler_7z<F: FnMut(&csv::ByteRecord)>(
    caminho: &Path,
    base: &str,
    preparar: impl FnOnce(&Colunas) -> Resultado<F>,
) -> Resultado<u64> {
    let mut a = sevenz_rust2::ArchiveReader::open(caminho, sevenz_rust2::Password::empty())
        .map_err(|e| Erro::Regra(format!("{base}: o 7z não abriu ({e})")))?;
    let mut preparar = Some(preparar);
    let mut resultado: Option<Resultado<u64>> = None;
    let mut nomes = Vec::new();
    a.for_each_entries(|e, r| {
        let nome = e.name().to_string();
        nomes.push(nome.clone());
        if resultado.is_some() || e.is_directory() || !e_dados(&nome) {
            std::io::copy(r, &mut std::io::sink())?;
            return Ok(true);
        }
        let p = preparar.take().expect("um texto só");
        resultado = Some(ler_texto(r, base, p));
        Ok(true)
    })
    .map_err(|e| Erro::Regra(format!("{base}: o 7z está estragado ({e})")))?;
    resultado.unwrap_or_else(|| {
        Err(Erro::Regra(format!(
            "{base}: o 7z não tem o texto dos dados (veio: {})",
            nomes.join(", ")
        )))
    })
}

/// Lê o texto `;` linha a linha.
fn ler_texto<F: FnMut(&csv::ByteRecord)>(
    r: &mut dyn std::io::Read,
    base: &str,
    preparar: impl FnOnce(&Colunas) -> Resultado<F>,
) -> Resultado<u64> {
    let mut leitor = csv::ReaderBuilder::new()
        .delimiter(b';')
        .flexible(true)
        .from_reader(r);
    let cab: Vec<String> = leitor
        .byte_headers()
        .map_err(|e| Erro::Regra(format!("{base}: {e}")))?
        .iter()
        .map(comum::decodificar)
        .collect();
    let mut cada = preparar(&Colunas::new(&cab))?;
    let mut reg = csv::ByteRecord::new();
    let mut n = 0u64;
    while leitor
        .read_byte_record(&mut reg)
        .map_err(|e| Erro::Regra(format!("{base}: {e}")))?
    {
        cada(&reg);
        n += 1;
    }
    Ok(n)
}

/// Soma a RAIS dos estabelecimentos: vínculos ativos e estabelecimentos com empregado.
pub fn somar_rais(caminho: &Path, ufs: &[String], somas: &mut Somas) -> Resultado<u64> {
    ler_7z(caminho, "RAIS", |c| {
        let m = c.exigir("RAIS", "do município", &["Município"])?;
        let cn = c.exigir("RAIS", "da classe do CNAE", &["CNAE 2.0 Classe"])?;
        let v = c.exigir("RAIS", "dos vínculos ativos", &["Qtd Vínculos Ativos"])?;
        Ok(move |r: &csv::ByteRecord| {
            let (Some(m), Some(cn)) = (
                r.get(m).and_then(|b| municipio(b, ufs)),
                r.get(cn).and_then(classe),
            ) else {
                return;
            };
            let v = r.get(v).and_then(numero).unwrap_or(0).max(0) as i32;
            if v == 0 {
                return;
            }
            let s = somas.entry((m, cn.clone())).or_insert_with(|| novo(m, cn));
            s.estabelecimentos += 1;
            s.vinculos += v;
        })
    })
}

/// Soma o saldo de um mês do Novo Caged.
pub fn somar_caged(caminho: &Path, ufs: &[String], somas: &mut Somas) -> Resultado<u64> {
    ler_7z(caminho, "Novo Caged", |c| {
        let m = c.exigir("Novo Caged", "do município", &["município"])?;
        let cn = c.exigir("Novo Caged", "da subclasse do CNAE", &["subclasse"])?;
        let s = c.exigir("Novo Caged", "do saldo", &["saldomovimentação"])?;
        Ok(move |r: &csv::ByteRecord| {
            let (Some(m), Some(cn)) = (
                r.get(m).and_then(|b| municipio(b, ufs)),
                r.get(cn).and_then(classe),
            ) else {
                return;
            };
            let saldo = r.get(s).and_then(numero).unwrap_or(0) as i32;
            somas
                .entry((m, cn.clone()))
                .or_insert_with(|| novo(m, cn))
                .saldo_12_meses += saldo;
        })
    })
}

/// Uma soma zerada.
fn novo(municipio: i32, cnae: String) -> SetorEmprego {
    SetorEmprego {
        municipio,
        cnae,
        estabelecimentos: 0,
        vinculos: 0,
        saldo_12_meses: 0,
    }
}

/// Baixa um arquivo do FTP para a pasta das bases (confere o disco antes) e devolve o caminho.
fn baixar(url: &str, nome: &str, t: &Trabalho) -> Resultado<std::path::PathBuf> {
    let destino = super::pasta().join(nome);
    let total = ftp::tamanho(url).unwrap_or(0);
    eng_sistema::disco::exigir(
        &eng_sistema::servidor_postgres::pasta_base(),
        total.saturating_mul(2),
        "baixar a base pública",
    )?;
    ftp::baixar(url, &destino, t)?;
    Ok(destino)
}

/// A RAIS mais nova publicada (tenta o ano passado e volta até três anos).
fn ano_da_rais(base: &str, hoje: chrono::NaiveDate) -> Option<(i32, String)> {
    (hoje.year() - 3..hoje.year()).rev().find_map(|ano| {
        let url = format!("{base}/RAIS/{ano}/RAIS_ESTAB_PUB.7z");
        ftp::tamanho(&url).map(|_| (ano, url))
    })
}

/// Os 12 meses mais novos do Novo Caged que já saíram (procura nos últimos 18), do mais novo para o mais velho.
fn meses_do_caged(base: &str, hoje: chrono::NaiveDate) -> Vec<(String, String)> {
    (1..=18u32)
        .filter_map(|k| hoje.checked_sub_months(Months::new(k)))
        .map(|d| format!("{:04}{:02}", d.year(), d.month()))
        .filter_map(|am| {
            let url = format!("{base}/NOVO CAGED/{}/{am}/CAGEDMOV{am}.7z", &am[..4]);
            ftp::tamanho(&url).map(|_| (am, url))
        })
        .take(12)
        .collect()
}

/// Baixa e soma a RAIS e o Caged (bloqueante: roda fora do tokio). Devolve as somas e a referência.
fn montar(base: &str, ufs: &[String], t: &Trabalho) -> Resultado<(Vec<SetorEmprego>, String)> {
    let hoje = eng_plataforma::tempo::agora().date();
    let mut somas = Somas::new();
    t.texto("RAIS: procurando o ano mais novo no FTP do Ministério do Trabalho");
    let (ano, url) = ano_da_rais(base, hoje).ok_or_else(|| {
        Erro::Regra("RAIS: o FTP do Ministério do Trabalho não respondeu (internet?)".into())
    })?;
    let caminho = baixar(&url, "rais.7z", t)?;
    t.texto(format!("RAIS {ano}: somando os vínculos"));
    let lido = somar_rais(&caminho, ufs, &mut somas);
    let _ = std::fs::remove_file(&caminho);
    lido?;
    t.texto("Novo Caged: procurando os meses no FTP");
    let meses = meses_do_caged(base, hoje);
    for (am, url) in &meses {
        if t.cancelado() {
            return Err(Erro::Regra("Importação cancelada".into()));
        }
        let caminho = baixar(url, "caged.7z", t)?;
        t.texto(format!(
            "Novo Caged {}/{}: somando o saldo",
            &am[4..],
            &am[..4]
        ));
        let lido = somar_caged(&caminho, ufs, &mut somas);
        let _ = std::fs::remove_file(&caminho);
        lido?;
    }
    let caged = match (meses.last(), meses.first()) {
        (Some(a), Some(b)) => format!(
            ", Caged {}/{} a {}/{}",
            &a.0[4..],
            &a.0[..4],
            &b.0[4..],
            &b.0[..4]
        ),
        _ => String::new(),
    };
    Ok((somas.into_values().collect(), format!("RAIS {ano}{caged}")))
}

/// Baixa a RAIS e o Caged e troca a cópia local.
pub async fn importar(db: &Db, ufs: &[String], t: &Trabalho) -> Resultado<u64> {
    let base = comum::endereco("emprego", FTP);
    let (u, t2) = (ufs.to_vec(), t.clone());
    let (lista, referencia) = tokio::task::spawn_blocking(move || montar(&base, &u, &t2))
        .await
        .map_err(|e| Erro::Regra(format!("RAIS: {e}")))??;
    Setores::substituir_empregos(db, &lista, &referencia).await
}


/// [F26-R06] O relatório de funcionamento: procura no FTP o ano mais novo da RAIS e o mês mais novo do Caged, sem baixar.
pub(super) async fn sondar() -> Resultado<String> {
    let base = comum::endereco("emprego", FTP);
    tokio::task::spawn_blocking(move || {
        let hoje = eng_plataforma::tempo::agora().date();
        let (ano, _) = ano_da_rais(&base, hoje).ok_or_else(|| {
            Erro::Regra("RAIS: o FTP do Ministério do Trabalho não respondeu (internet?)".into())
        })?;
        let caged = (1..=18u32)
            .filter_map(|k| hoje.checked_sub_months(Months::new(k)))
            .map(|d| format!("{:04}{:02}", d.year(), d.month()))
            .find(|am| ftp::tamanho(&format!("{base}/NOVO CAGED/{}/{am}/CAGEDMOV{am}.7z", &am[..4])).is_some());
        Ok(match caged {
            Some(am) => format!("RAIS {ano}; Caged de {}/{}", &am[4..], &am[..4]),
            None => format!("RAIS {ano}; nenhum mês do Caged achado"),
        })
    })
    .await
    .map_err(|e| Erro::Regra(format!("RAIS: {e}")))?
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;

    /// [F28-R03] O arquivo dos dados no 7z: `.txt`, `.csv`, `.COMT` e sem extensão; os documentos ficam de fora.
    #[test]
    fn f28_r03_arquivo_dos_dados() {
        for n in ["RAIS_ESTAB_PUB.txt", "RAIS_ESTAB_PUB.COMT", "CAGEDMOV202610.txt", "dados/RAIS_ESTAB_PUB", "x.csv"] {
            assert!(e_dados(n), "{n}");
        }
        for n in ["Layout RAIS.xls", "leia-me.txt", "dicionario.pdf", "pasta/README"] {
            assert!(!e_dados(n), "{n}");
        }
    }

    /// Um 7z com um texto dentro (para os testes).
    pub(crate) fn sete_z(nome: &str, dados: &[u8]) -> Vec<u8> {
        let mut saida = std::io::Cursor::new(Vec::new());
        {
            let mut w = sevenz_rust2::ArchiveWriter::new(&mut saida).unwrap();
            w.push_archive_entry(sevenz_rust2::ArchiveEntry::new_file(nome), Some(dados))
                .unwrap();
            w.finish().unwrap();
        }
        saida.into_inner()
    }

    /// A RAIS e um mês do Caged de mentira (MG e SP), no formato do Ministério do Trabalho.
    pub(crate) fn arquivos() -> (Vec<u8>, Vec<u8>) {
        let rais = "Bairros SP;CNAE 2.0 Classe;Qtd Vínculos CLT;Qtd Vínculos Ativos;Município;UF\n\
                    0;41204;10;12;313670;31\n\
                    0;41204;3;3;313670;31\n\
                    0;41204;0;0;313670;31\n\
                    0;56112;40;40;313670;31\n\
                    0;41204;9;9;355030;35\n";
        let caged = "competênciamov;região;uf;município;seção;subclasse;saldomovimentação\n\
                     202609;3;31;313670;F;4120400;1\n\
                     202609;3;31;313670;F;4120400;1\n\
                     202609;3;31;313670;F;4120400;-1\n\
                     202609;3;31;313670;I;5611201;-1\n\
                     202609;3;35;355030;F;4120400;1\n";
        (
            // a RAIS vem em latin1; o Caged, em UTF-8
            sete_z(
                "RAIS_ESTAB_PUB.txt",
                &rais.chars().map(|c| c as u32 as u8).collect::<Vec<u8>>(),
            ),
            sete_z("CAGEDMOV202609.txt", caged.as_bytes()),
        )
    }

    /// [F24-R06] soma a RAIS e o Caged lidos de dentro do 7z: só MG, por município e classe com 4 algarismos.
    #[test]
    fn f24_r06_soma_rais_e_caged() {
        let (rais, caged) = arquivos();
        let dir = std::env::temp_dir().join(format!("eng-emprego-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("r.7z"), rais).unwrap();
        std::fs::write(dir.join("c.7z"), caged).unwrap();
        let mut s = Somas::new();
        let ufs = vec!["MG".to_string()];
        assert_eq!(somar_rais(&dir.join("r.7z"), &ufs, &mut s).unwrap(), 5);
        assert_eq!(somar_caged(&dir.join("c.7z"), &ufs, &mut s).unwrap(), 5);
        let obra = &s[&(313670, "4120".to_string())];
        assert_eq!(
            (obra.estabelecimentos, obra.vinculos, obra.saldo_12_meses),
            (2, 15, 1)
        );
        assert_eq!(s[&(313670, "5611".to_string())].saldo_12_meses, -1);
        assert_eq!(s.len(), 2);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// [F24-R06] o ano da RAIS e os meses do Caged pelo FTP (o servidor falso só tem 2025 e dois meses).
    #[test]
    fn f24_r06_acha_ano_e_meses_no_ftp() {
        let (rais, caged) = arquivos();
        let url = ftp::falso::servidor(
            [
                ("/pdet/RAIS/2025/RAIS_ESTAB_PUB.7z".to_string(), rais),
                (
                    "/pdet/NOVO CAGED/2026/202609/CAGEDMOV202609.7z".to_string(),
                    caged.clone(),
                ),
                (
                    "/pdet/NOVO CAGED/2026/202608/CAGEDMOV202608.7z".to_string(),
                    caged,
                ),
            ]
            .into_iter()
            .collect(),
        );
        let base = format!("{url}/pdet");
        let hoje = chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        assert_eq!(ano_da_rais(&base, hoje).map(|a| a.0), Some(2025));
        let meses: Vec<String> = meses_do_caged(&base, hoje)
            .into_iter()
            .map(|m| m.0)
            .collect();
        assert_eq!(meses, vec!["202609", "202608"]);
    }
}
