//! Um `cno.zip` de exemplo, no leiaute da Receita, para os testes (deste crate, do Eng CRM e do Eng ERP) e para o
//! ponta a ponta `fase9.py` (`eng-cno-exemplo`). Dados fictícios.
//!
//! O cabeçalho usa os nomes do leiaute com acentos, o texto vai em latin-1 e há campos com vírgula entre aspas,
//! como no arquivo da Receita.

use std::io::Write;
use std::path::Path;

/// Uma obra de exemplo (só o que os testes usam; o resto do leiaute vai vazio ou fixo).
#[derive(Debug, Clone)]
pub struct ObraExemplo {
    /// 12 algarismos (pode vir sem os zeros da esquerda, como a Receita às vezes manda).
    pub cno: &'static str,
    /// O nome da obra.
    pub nome: &'static str,
    /// O código da situação ("02" ativa, "14" paralisada…).
    pub situacao: &'static str,
    /// A data da situação (`AAAA-MM-DD`).
    pub data_situacao: &'static str,
    /// A data de início (`AAAA-MM-DD`).
    pub data_inicio: &'static str,
    /// O CNPJ do responsável (vazio = pessoa física).
    pub cnpj: &'static str,
    /// O nome empresarial.
    pub empresa: &'static str,
    /// O código TOM do município.
    pub municipio_codigo: &'static str,
    /// O nome do município.
    pub municipio: &'static str,
    /// A UF.
    pub uf: &'static str,
    /// A área total.
    pub area: &'static str,
    /// Os CNAEs.
    pub cnaes: &'static [&'static str],
}

/// O cabeçalho do `cno.csv` no leiaute da Receita.
pub const CABECALHO: &str = "CNO,Código do Pais,Nome do pais,Data de início,Data de inicio da responsabilidade,Data de registro,CNO vinculado,CEP,NI do responsável,Qualificação do responsavel,Nome,Código do municipio,Nome do municipio,Tipo de logradouro,Logradouro,Número do logradouro,Bairro,Estado,Caixa Postal,Complemento,Unidade de medida,Área total,Situação,Data da situação,Nome empresarial,Código de localização";

/// Um campo CSV com aspas quando precisa.
fn campo(t: &str) -> String {
    if t.contains([',', '"', '\n']) {
        format!("\"{}\"", t.replace('"', "\"\""))
    } else {
        t.to_string()
    }
}

/// A linha do `cno.csv` de uma obra.
fn linha(o: &ObraExemplo) -> String {
    let qualificacao = if o.cnpj.is_empty() { "0070" } else { "0053" };
    let v = [
        o.cno,
        "105",
        "BRASIL",
        o.data_inicio,
        o.data_inicio,
        o.data_inicio,
        "",
        "36000000",
        o.cnpj,
        qualificacao,
        o.nome,
        o.municipio_codigo,
        o.municipio,
        "RUA",
        "Exemplo, trecho 2",
        "100",
        "Centro",
        o.uf,
        "",
        "Lote 1",
        "M2",
        o.area,
        o.situacao,
        o.data_situacao,
        o.empresa,
        "",
    ];
    v.iter().map(|t| campo(t)).collect::<Vec<_>>().join(",")
}

/// Grava o `cno.zip` de exemplo (o `cno.csv` e o `cno_cnaes.csv`, em latin-1).
pub fn gravar(caminho: &Path, obras: &[ObraExemplo]) -> std::io::Result<()> {
    let mut csv = format!("{CABECALHO}\r\n");
    let mut cnaes = String::from("CNO,CNAE,Data de registro\r\n");
    for o in obras {
        csv.push_str(&linha(o));
        csv.push_str("\r\n");
        for c in o.cnaes {
            cnaes.push_str(&format!("{},{c},{}\r\n", o.cno, o.data_inicio));
        }
    }
    let latin1 = |t: &str| encoding_rs::WINDOWS_1252.encode(t).0.into_owned();
    let mut z = zip::ZipWriter::new(std::fs::File::create(caminho)?);
    let op = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    z.start_file("cno.csv", op)?;
    z.write_all(&latin1(&csv))?;
    z.start_file("cno_cnaes.csv", op)?;
    z.write_all(&latin1(&cnaes))?;
    z.finish()?;
    Ok(())
}

/// As obras de exemplo do ponta a ponta: três em Juiz de Fora (uma ativa nova, uma paralisada, uma de pessoa
/// física), uma em Belo Horizonte e uma encerrada em Juiz de Fora.
pub fn obras_padrao() -> Vec<ObraExemplo> {
    let base = ObraExemplo {
        cno: "",
        nome: "",
        situacao: "02",
        data_situacao: "2026-10-01",
        data_inicio: "2026-10-01",
        cnpj: "",
        empresa: "",
        municipio_codigo: "4733",
        municipio: "JUIZ DE FORA",
        uf: "MG",
        area: "1500.50",
        cnaes: &["4120400"],
    };
    vec![
        ObraExemplo {
            cno: "900000000001",
            nome: "RESIDENCIAL EXEMPLO TORRE A",
            cnpj: "11222333000181",
            empresa: "CONSTRUTORA EXEMPLO LTDA",
            ..base.clone()
        },
        ObraExemplo {
            cno: "900000000002",
            nome: "EDIFICIO EXEMPLO, BLOCO 2",
            situacao: "14",
            data_situacao: "2026-11-20",
            cnpj: "44555666000150",
            empresa: "INCORPORADORA EXEMPLO S.A.",
            ..base.clone()
        },
        ObraExemplo {
            cno: "900000000003",
            nome: "CASA EXEMPLO",
            ..base.clone()
        },
        ObraExemplo {
            cno: "900000000004",
            nome: "GALPAO EXEMPLO",
            municipio_codigo: "4123",
            municipio: "BELO HORIZONTE",
            cnpj: "77888999000110",
            empresa: "OBRAS EXEMPLO BH LTDA",
            ..base.clone()
        },
        ObraExemplo {
            cno: "900000000005",
            nome: "PREDIO ANTIGO EXEMPLO",
            situacao: "15",
            data_situacao: "2025-01-10",
            data_inicio: "2019-03-01",
            cnpj: "11222333000181",
            empresa: "CONSTRUTORA EXEMPLO LTDA",
            ..base
        },
    ]
}
