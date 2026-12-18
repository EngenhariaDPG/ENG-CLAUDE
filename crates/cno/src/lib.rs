//! # eng-cno
//!
//! O Cadastro Nacional de Obras (CNO) da Receita Federal, para a fase 9 do acabamento: o Eng CRM acha as obras
//! novas de uma cidade para prospectar (F9-R03, F9-R04) e o Eng ERP confere a situação das obras que têm o
//! número (F9-R02).
//!
//! A fonte é o dado aberto da Receita: um `cno.zip` (cerca de 300 MB) na mesma pasta pública da base do CNPJ,
//! atualizado nos dias úteis. Dentro: `cno.csv` (as obras), `cno_cnaes.csv` e outros. Nada é pago e nada pede
//! login.
//!
//! | Módulo | O que faz |
//! | --- | --- |
//! | [`baixar`] | O download retomado, com cabeçalhos de navegador (o WAF da Receita) e a cópia única do computador |
//! | [`ler`] | A leitura do `cno.csv` e do `cno_cnaes.csv` direto do zip, linha por linha |
//! | [`exemplo`] | Um `cno.zip` de exemplo (dados fictícios) para os testes e o ponta a ponta |

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use ts_rs::TS;

pub mod baixar;
pub mod exemplo;
pub mod ler;

pub use baixar::{baixar, sondar, Baixado};
pub use ler::{ler_cnaes, ler_obras, Linha, ObraCno};

/// O endereço do `cno.zip`; `{token}` é o código de compartilhamento da pasta da Receita (o mesmo da base do
/// CNPJ, `ConfigReceita.token`).
pub const URL_PADRAO: &str = "https://arquivos.receitafederal.gov.br/public.php/dav/files/{token}/Dados/Cadastros/CNO/cno.zip";

/// O endereço do `cno.zip` com o código de compartilhamento (`ENG_CNO_URL` troca tudo, nos testes).
pub fn url(token: &str) -> String {
    std::env::var("ENG_CNO_URL").unwrap_or_else(|_| URL_PADRAO.replace("{token}", token))
}

/// A pasta da cópia única do computador: `%LOCALAPPDATA%\Eng Receita\cno` (o Eng CRM e o Eng ERP usam a
/// mesma), ou `ENG_CNO_DIR`.
pub fn pasta_compartilhada() -> PathBuf {
    match std::env::var_os("ENG_CNO_DIR") {
        Some(p) => PathBuf::from(p),
        None => dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Eng Receita")
            .join("cno"),
    }
}

/// O número do CNO com 12 algarismos, de um texto com ou sem pontos e barra (a Receita às vezes tira os zeros
/// da esquerda: eles voltam). Mais de 12 algarismos, ou nenhum, é `None`.
pub fn numero(texto: &str) -> Option<String> {
    let d: String = texto.chars().filter(char::is_ascii_digit).collect();
    if d.is_empty() || d.len() > 12 || d.chars().all(|c| c == '0') {
        return None;
    }
    Some(format!("{d:0>12}"))
}

/// O número como a Receita mostra: `00.000.00000/00`.
pub fn formatar(numero: &str) -> String {
    if numero.len() != 12 || !numero.chars().all(|c| c.is_ascii_digit()) {
        return numero.to_string();
    }
    format!(
        "{}.{}.{}/{}",
        &numero[0..2],
        &numero[2..5],
        &numero[5..10],
        &numero[10..12]
    )
}

/// A situação da obra no CNO (códigos da Receita: 01 nula, 02 ativa, 03 suspensa, 14 paralisada, 15 encerrada).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
#[ts(rename = "SituacaoCno")]
pub enum Situacao {
    /// 02.
    Ativa,
    /// 03.
    Suspensa,
    /// 14.
    Paralisada,
    /// 15.
    Encerrada,
    /// 01.
    Nula,
    /// Um código que o leiaute não tem.
    Outra,
}

impl Situacao {
    /// A situação pelo código da Receita ("2", "02" ou o texto "ATIVA").
    pub fn do_codigo(c: &str) -> Situacao {
        let c = c.trim();
        match c.trim_start_matches('0') {
            "2" => Situacao::Ativa,
            "3" => Situacao::Suspensa,
            "14" => Situacao::Paralisada,
            "15" => Situacao::Encerrada,
            "1" => Situacao::Nula,
            _ => match ler::normalizar(c).as_str() {
                "ativa" => Situacao::Ativa,
                "suspensa" => Situacao::Suspensa,
                "paralisada" => Situacao::Paralisada,
                "encerrada" => Situacao::Encerrada,
                "nula" => Situacao::Nula,
                _ => Situacao::Outra,
            },
        }
    }

    /// Como a tela escreve.
    pub fn texto(self) -> &'static str {
        match self {
            Situacao::Ativa => "Ativa",
            Situacao::Suspensa => "Suspensa",
            Situacao::Paralisada => "Paralisada",
            Situacao::Encerrada => "Encerrada",
            Situacao::Nula => "Nula",
            Situacao::Outra => "Outra",
        }
    }

    /// A obra parou ou acabou (o ERP avisa no Hoje quando tem equipamento nela).
    pub fn parou(self) -> bool {
        !matches!(self, Situacao::Ativa)
    }
}

/// A qualificação do responsável como a tela escreve (códigos do leiaute da Receita).
pub fn qualificacao(codigo: &str) -> &'static str {
    match codigo.trim_start_matches('0') {
        "70" => "Proprietário do imóvel",
        "57" => "Dono da obra",
        "64" => "Incorporador",
        "53" => "Construtora",
        "111" => "Sociedade líder de consórcio",
        "109" => "Consórcio",
        "110" => "Construção em nome coletivo",
        _ => "Responsável",
    }
}

#[cfg(test)]
mod testes;
