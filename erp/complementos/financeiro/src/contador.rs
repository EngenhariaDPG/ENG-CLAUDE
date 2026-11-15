//! O pacote mensal para o contador (Financeiro 1.1): numa pasta em Documentos\Eng ERP\Pacote do
//! contador\AAAA-MM e num .zip com tudo, as receitas e as despesas da competência, o movimento das
//! contas (as baixas, dizendo se o extrato comprovou), os impostos apurados com a memória do
//! cálculo, o DRE e as notas fiscais anexadas. As planilhas são CSV com ponto e vírgula e vírgula
//! decimal (abrem direto no Excel em português). Gerar de novo regrava os arquivos do mês.

use crate::fiscal::{apuracao::pct, servico as fiscal};
use crate::modelo::mes;
use crate::relatorios::servico as relatorios;
use crate::repositorio::anexos::Anexos;
use crate::repositorio::relatorios::{MovimentoBaixa, Relatorios};
use crate::repositorio::titulos::{Titulo, Titulos};
use chrono::NaiveDate;
use eng_plataforma::banco::Db;
use eng_plataforma::dinheiro::reais;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::Serialize;
use std::io::Write;
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// O pacote gerado.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Pacote {
    /// A pasta do mês.
    pub pasta: String,
    /// O .zip com tudo (o arquivo para mandar).
    pub zip: String,
    /// Os arquivos, pelo nome.
    pub arquivos: Vec<String>,
}

/// Uma célula de texto do CSV (entre aspas quando tem `;`, aspas ou quebra de linha).
fn celula(s: &str) -> String {
    if s.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// O CSV (com o BOM do UTF-8, para o Excel reconhecer os acentos).
pub fn csv(cabecalho: &[&str], linhas: &[Vec<String>]) -> String {
    let mut s = String::from("\u{feff}");
    let linha = |c: Vec<String>| c.iter().map(|x| celula(x)).collect::<Vec<_>>().join(";");
    s.push_str(&linha(cabecalho.iter().map(|x| x.to_string()).collect()));
    s.push_str("\r\n");
    for l in linhas {
        s.push_str(&linha(l.clone()));
        s.push_str("\r\n");
    }
    s
}

/// "1234,56" (sem separador de milhar, para a planilha somar).
pub fn num(v: Decimal) -> String {
    format!("{:.2}", v.round_dp(2)).replace('.', ",")
}

/// "05/11/2026".
fn data(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// As linhas de receitas ou despesas.
fn titulos_csv(l: &[&Titulo], receber: bool) -> String {
    let pessoa = if receber { "Cliente" } else { "Fornecedor" };
    let cab = [
        "Código",
        pessoa,
        "CNPJ/CPF",
        "Descrição",
        "Categoria",
        "Nota fiscal",
        "Competência",
        "Vencimento",
        "Valor",
        "Retenções",
        "Líquido",
        "Quitado",
        "Última baixa",
        "Situação",
    ];
    let linhas: Vec<Vec<String>> = l
        .iter()
        .map(|t| {
            vec![
                t.codigo.clone(),
                t.pessoa.clone(),
                t.pessoa_documento.clone().unwrap_or_default(),
                t.descricao.clone(),
                t.categoria_nome.clone().unwrap_or_default(),
                t.documento_fiscal.clone().unwrap_or_default(),
                t.competencia.format("%m/%Y").to_string(),
                data(t.vencimento),
                num(t.valor),
                num(t.retencoes),
                num(t.valor - t.retencoes),
                num(t.quitado),
                t.ultima_baixa.map(data).unwrap_or_default(),
                t.status.clone(),
            ]
        })
        .collect();
    csv(&cab, &linhas)
}

/// O movimento das contas.
fn movimento_csv(l: &[MovimentoBaixa]) -> String {
    let cab = [
        "Data",
        "Conta",
        "Entrada/Saída",
        "Título",
        "Cliente/Fornecedor",
        "Descrição",
        "Valor",
        "Juros",
        "Multa",
        "Desconto",
        "Total na conta",
        "Forma",
        "Comprovado pelo extrato",
    ];
    let linhas: Vec<Vec<String>> = l
        .iter()
        .map(|b| {
            let lado = if b.tipo == "receber" {
                "Entrada"
            } else {
                "Saída"
            };
            vec![
                data(b.data),
                b.conta.clone(),
                lado.into(),
                b.codigo.clone(),
                b.pessoa.clone(),
                b.descricao.clone(),
                num(b.valor),
                num(b.juros),
                num(b.multa),
                num(b.desconto),
                num(b.valor + b.juros + b.multa),
                b.forma.clone(),
                if b.conciliada { "sim" } else { "não" }.into(),
            ]
        })
        .collect();
    csv(&cab, &linhas)
}

/// A pasta base: `ENG_PACOTE_DIR` (testes) ou Documentos\Eng ERP\Pacote do contador.
fn pasta_base() -> PathBuf {
    if let Ok(p) = std::env::var("ENG_PACOTE_DIR") {
        return PathBuf::from(p);
    }
    dirs::document_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("Eng ERP")
        .join("Pacote do contador")
}

/// Um nome de arquivo sem os caracteres que o Windows recusa.
fn nome_seguro(s: &str) -> String {
    s.chars()
        .map(|c| {
            if "<>:\"/\\|?*".contains(c) || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect()
}

/// Grava os arquivos na pasta do mês e o .zip com todos.
fn gravar(pasta: &Path, arquivos: &[(String, Vec<u8>)], zip: &Path) -> Resultado<()> {
    let erro = |e: std::io::Error| Erro::Regra(format!("Não consegui gravar o pacote: {e}"));
    std::fs::create_dir_all(pasta.join("notas")).map_err(erro)?;
    for (nome, bytes) in arquivos {
        std::fs::write(pasta.join(nome), bytes).map_err(erro)?;
    }
    let f = std::fs::File::create(zip).map_err(erro)?;
    let mut z = zip::ZipWriter::new(f);
    let opcoes = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (nome, bytes) in arquivos {
        z.start_file(nome.replace('\\', "/"), opcoes)
            .map_err(|e| Erro::Regra(format!("Não consegui montar o .zip: {e}")))?;
        z.write_all(bytes).map_err(erro)?;
    }
    z.finish()
        .map_err(|e| Erro::Regra(format!("Não consegui fechar o .zip: {e}")))?;
    Ok(())
}

/// O texto de leitura do pacote, com os totais.
fn leia_me(
    comp: NaiveDate,
    rec: &[&Titulo],
    desp: &[&Titulo],
    impostos: Decimal,
    notas: usize,
) -> String {
    let soma = |l: &[&Titulo]| {
        l.iter()
            .filter(|t| t.status != "cancelado")
            .map(|t| t.valor)
            .sum::<Decimal>()
    };
    format!(
        "Pacote do contador — competência {}\r\n\r\n\
         receitas.csv     títulos a receber do mês ({} títulos, {} sem os cancelados)\r\n\
         despesas.csv     títulos a pagar do mês ({} títulos, {})\r\n\
         movimento.csv    o que entrou e saiu das contas no mês (e se o extrato do banco comprovou)\r\n\
         impostos.csv     os impostos apurados pelo programa, com a memória do cálculo ({})\r\n\
         dre.csv          o DRE gerencial do mês e do ano, pela competência\r\n\
         notas\\          as notas fiscais e documentos anexados ({notas})\r\n\r\n\
         Os impostos são uma estimativa pelas tabelas cadastradas no Eng ERP Financeiro: confira antes de pagar.\r\n",
        comp.format("%m/%Y"),
        rec.len(),
        reais(soma(rec)),
        desp.len(),
        reais(soma(desp)),
        reais(impostos),
    )
}

/// Os arquivos de impostos e do DRE.
async fn impostos_e_dre(db: &Db, comp: NaiveDate) -> Resultado<(String, String, Decimal)> {
    let a = fiscal::apurar(db, comp).await?;
    let mut linhas: Vec<Vec<String>> = a
        .impostos
        .iter()
        .map(|i| {
            vec![
                i.nome.clone(),
                num(i.base),
                pct(i.aliquota),
                num(i.valor),
                data(i.vencimento),
                i.memoria.clone(),
            ]
        })
        .collect();
    linhas.push(vec![
        "Retido pelos clientes nas notas".into(),
        String::new(),
        String::new(),
        num(a.retido),
        String::new(),
        String::new(),
    ]);
    for aviso in &a.avisos {
        linhas.push(vec![
            format!("Aviso: {aviso}"),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ]);
    }
    let impostos = csv(
        &[
            "Imposto",
            "Base",
            "Alíquota",
            "Valor",
            "Vencimento",
            "Memória do cálculo",
        ],
        &linhas,
    );
    let d = relatorios::dre(db, comp, "competencia").await?;
    let linhas: Vec<Vec<String>> = d
        .linhas
        .iter()
        .map(|l| {
            vec![
                format!(
                    "{}{}",
                    "  ".repeat(l.nivel.saturating_sub(1) as usize),
                    l.rotulo
                ),
                num(l.mes),
                num(l.ano),
            ]
        })
        .collect();
    let dre = csv(&["Linha", "No mês", "No ano"], &linhas);
    Ok((impostos, dre, a.total))
}

/// Gera o pacote da competência `comp`.
pub async fn gerar(db: &Db, comp: NaiveDate) -> Resultado<Pacote> {
    let comp = mes(comp);
    let titulos = Titulos::da_competencia(db, comp).await?;
    let rec: Vec<&Titulo> = titulos.iter().filter(|t| t.tipo == "receber").collect();
    let desp: Vec<&Titulo> = titulos.iter().filter(|t| t.tipo == "pagar").collect();
    let (impostos, dre, total_impostos) = impostos_e_dre(db, comp).await?;
    let notas = Anexos::da_competencia(db, comp).await?;
    let mut arquivos: Vec<(String, Vec<u8>)> = vec![
        (
            "LEIA-ME.txt".into(),
            leia_me(comp, &rec, &desp, total_impostos, notas.len()).into_bytes(),
        ),
        ("receitas.csv".into(), titulos_csv(&rec, true).into_bytes()),
        (
            "despesas.csv".into(),
            titulos_csv(&desp, false).into_bytes(),
        ),
        (
            "movimento.csv".into(),
            movimento_csv(&Relatorios::movimento(db, comp).await?).into_bytes(),
        ),
        ("impostos.csv".into(), impostos.into_bytes()),
        ("dre.csv".into(), dre.into_bytes()),
    ];
    for (i, (codigo, nome, bytes)) in notas.into_iter().enumerate() {
        arquivos.push((
            format!(
                "notas\\{codigo} - {}{}",
                i + 1,
                nome_seguro(&format!(" {nome}"))
            ),
            bytes,
        ));
    }
    let mes_txt = comp.format("%Y-%m").to_string();
    let pasta = pasta_base().join(&mes_txt);
    let zip = pasta_base().join(format!("Pacote do contador {mes_txt}.zip"));
    let em_disco: Vec<(String, Vec<u8>)> = arquivos
        .iter()
        .map(|(n, b)| (n.replace('\\', std::path::MAIN_SEPARATOR_STR), b.clone()))
        .collect();
    gravar(&pasta, &em_disco, &zip)?;
    Ok(Pacote {
        pasta: pasta.display().to_string(),
        zip: zip.display().to_string(),
        arquivos: arquivos.into_iter().map(|(n, _)| n).collect(),
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn csv_para_o_excel_em_portugues() {
        let s = csv(
            &["A", "B"],
            &[
                vec!["x;y".into(), num(dec!(1234.5))],
                vec!["diz \"oi\"".into(), num(dec!(-3))],
            ],
        );
        assert!(s.starts_with('\u{feff}'));
        assert_eq!(
            s.trim_start_matches('\u{feff}'),
            "A;B\r\n\"x;y\";1234,50\r\n\"diz \"\"oi\"\"\";-3,00\r\n"
        );
        assert_eq!(
            nome_seguro("NF 12/2026: final?.pdf"),
            "NF 12_2026_ final_.pdf"
        );
    }
}
