//! Bases públicas em lote (ADR 0027): baixadas inteiras, guardadas no PostgreSQL como a base da
//! Receita e cruzadas pelo CNPJ na hora do Raio-X, sem depender da internet.
//!
//! | Base | Arquivo | Origem | Tamanho | Atualização |
//! | --- | --- | --- | --- | --- |
//! | Dívida ativa da União (PGFN) | [`pgfn`] | `dadosabertos.pgfn.gov.br`, zips por trimestre | 100 MB (FGTS + previdenciária); 1,4 GB a não previdenciária, opcional | trimestral |
//! | Inspeção federal (SIF/MAPA) | [`sif`] | `dados.agricultura.gov.br`, CSV | 17 MB | mensal |
//! | Licenças ambientais de MG (Semad) | [`semad`] | GeoServer da IDE-Sisema (WFS, JSON) | 20 MB | mensal |
//! | Empresas punidas (CEIS e CNEP, F10-R01) | [`sancoes`] | Portal da Transparência, zip por dia | 10 MB | diária |
//! | Transportadoras de carga (RNTRC, F10-R02) | [`rntrc`] | `dados.antt.gov.br` (CKAN), CSV | 130 MB | mensal |
//! | Hotéis e pousadas (Cadastur, F10-R03) | [`cadastur`] | `dados.turismo.gov.br` (CKAN), xlsx | 3 MB | trimestral |
//! | Equipamentos de saúde (CNES, F10-R04) | [`saude_equip`] | DATASUS, zip da base mensal | 740 MB | mensal |
//! | Atividades poluidoras (CTF do IBAMA, F24-R02) | [`ibama`] | `dadosabertos.ibama.gov.br` (CKAN), CSV | 60 MB | mensal |
//! | Escolas privadas (Censo Escolar, F24-R03) | [`escolas`] | `download.inep.gov.br`, zip dos microdados | 30 MB | anual |
//! | Empregos por setor (RAIS e Novo Caged, F24-R06) | [`emprego`] | FTP do Ministério do Trabalho, 7z | 400 MB | anual e mensal |
//! | Acidentes de trabalho (CAT, F24-R06) | [`cat`] | `dadosabertos.inss.gov.br` (CKAN), zip por mês | 55 MB | mensal |
//!
//! Cada importação apaga e regrava a cópia daquela base numa transação: é cache de dado público,
//! não registro do escritório (sem auditoria nem arquivamento, como a Receita).

pub mod cadastur;
pub mod cat;
pub mod comum;
pub mod emprego;
pub mod escolas;
pub mod fase24_repositorio;
pub mod ftp;
pub mod ibama;
pub mod obras;
pub mod painel;
pub mod pgfn;
pub mod registros_repositorio;
pub mod repositorio;
pub mod rntrc;
pub mod sancoes;
pub mod saude_equip;
pub mod semad;
pub mod sif;
pub mod sondagem;

use chrono::NaiveDateTime;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::Db;
use repositorio::Bases;
use serde::Serialize;
use std::path::PathBuf;
use ts_rs::TS;

/// As bases que o Eng sabe importar, na ordem da tela: código e nome (o relatório de funcionamento, F26-R03).
pub fn conhecidas() -> Vec<(&'static str, &'static str)> {
    BASES.iter().map(|b| (b.0, b.1)).collect()
}

/// Uma base pública que o Eng sabe importar, com a situação da cópia local.
#[derive(Debug, Clone, Serialize, TS)]
pub struct BasePublica {
    /// Código ("pgfn", "sif", "semad").
    pub fonte: String,
    /// Nome para a tela.
    pub nome: String,
    /// O que ela diz sobre a empresa e que serviço indica.
    pub descricao: String,
    /// Tamanho aproximado do download.
    pub download_bytes: u64,
    /// Quando foi importada (`None` = nunca).
    pub importado_em: Option<NaiveDateTime>,
    /// Registros guardados.
    pub registros: i64,
    /// Versão importada (trimestre, data do arquivo).
    pub referencia: Option<String>,
    /// [F27-R05] O erro da última importação que falhou (só quando é mais nova que a que deu certo).
    pub falha: Option<String>,
    /// [F27-R05] Quando a importação falhou.
    pub falhou_em: Option<NaiveDateTime>,
}

/// As bases, na ordem da tela.
const BASES: [(&str, &str, &str, u64); 11] = [
    (
        "pgfn",
        "Dívida ativa da União (PGFN)",
        "Empresas com dívida de FGTS e previdenciária inscrita na União (e, se você marcar, a não previdenciária). É sinal de risco: pedir pagamento antecipado ou não propor.",
        100_000_000,
    ),
    (
        "sif",
        "Inspeção federal de alimentos (SIF/MAPA)",
        "Frigoríficos, laticínios, entrepostos de pescado, ovos e mel registrados no Ministério da Agricultura: caldeira (NR-13), câmara fria e amônia (NR-36).",
        17_000_000,
    ),
    (
        "semad",
        "Licenças ambientais de MG (Semad)",
        "Empreendimentos licenciados em Minas Gerais, com atividade, classe e validade da licença: indústria por tipo e porte, postos e tanques de combustível.",
        20_000_000,
    ),
    (
        "sancoes",
        "Empresas punidas (CEIS e CNEP)",
        "Empresas proibidas de contratar com o governo ou punidas pela Lei Anticorrupção (CGU). A ficha da empresa avisa em vermelho e as campanhas deixam de fora.",
        10_000_000,
    ),
    (
        "rntrc",
        "Transportadoras de carga (RNTRC)",
        "Empresas registradas na ANTT para transportar carga: munck, guindaste e transporte pesado (rigging, laudos, NR-11 e NR-12).",
        130_000_000,
    ),
    (
        "cadastur",
        "Hotéis e pousadas (Cadastur)",
        "Meios de hospedagem cadastrados no Ministério do Turismo: ar-condicionado em todos os quartos (PMOC).",
        3_000_000,
    ),
    (
        "cnes_equip",
        "Equipamentos de saúde (CNES)",
        "Hospitais e clínicas com ar-condicionado central, gerador, usina de oxigênio, caldeira ou autoclave (PMOC, NR-13, gases). Só as UFs da base da Receita.",
        740_000_000,
    ),
    (
        "ibama_ctf",
        "Atividades poluidoras (CTF do IBAMA)",
        "Empresas no Cadastro Técnico Federal do IBAMA, com a categoria e a atividade: indústria química, combustível, caldeira, alimentos. Só as UFs da base da Receita.",
        60_000_000,
    ),
    (
        "inep_escolas",
        "Escolas privadas (Censo Escolar)",
        "Escolas privadas em atividade no Censo Escolar do INEP, com matrículas, salas com ar-condicionado (PMOC), gerador, elevador e piscina. Só as UFs da base da Receita.",
        30_000_000,
    ),
    (
        "emprego",
        "Empregos por setor (RAIS e Novo Caged)",
        "Vínculos ativos da RAIS e saldo de 12 meses do Novo Caged, por cidade e setor, para o painel dos setores da cidade. Baixa pelo FTP do Ministério do Trabalho.",
        400_000_000,
    ),
    (
        "cat",
        "Acidentes de trabalho (CAT do INSS)",
        "Acidentes comunicados ao INSS nos últimos 12 meses, por cidade e setor, para o painel dos setores da cidade. Nada da pessoa acidentada é guardado.",
        55_000_000,
    ),
];

/// Pasta dos downloads das bases (apagados depois de importar).
pub fn pasta() -> PathBuf {
    eng_sistema::servidor_postgres::pasta_base().join("bases")
}

/// As bases e a situação de cada uma.
pub async fn situacao(db: &Db) -> Resultado<Vec<BasePublica>> {
    let importadas = Bases::listar(db).await?;
    let falhas = Bases::falhas(db).await?;
    Ok(BASES
        .iter()
        .map(|(fonte, nome, descricao, bytes)| {
            let i = importadas.iter().find(|b| b.fonte == *fonte);
            let falha = falhas.iter().find(|f| f.0 == *fonte);
            BasePublica {
                falha: falha.map(|f| f.1.clone()),
                falhou_em: falha.map(|f| f.2),
                fonte: (*fonte).into(),
                nome: (*nome).into(),
                descricao: (*descricao).into(),
                download_bytes: *bytes,
                importado_em: i.map(|b| b.importado_em),
                registros: i.map(|b| b.registros).unwrap_or(0),
                referencia: i.and_then(|b| b.referencia.clone()),
            }
        })
        .collect())
}

/// Confere os códigos das bases pedidas.
pub fn validar(fontes: &[String]) -> Resultado<Vec<String>> {
    let v: Vec<String> = BASES
        .iter()
        .filter(|(f, ..)| fontes.iter().any(|x| x == f))
        .map(|(f, ..)| (*f).to_string())
        .collect();
    if v.is_empty() {
        return Err(Erro::validacao("fontes", "Escolha pelo menos uma base"));
    }
    Ok(v)
}

/// Importa as bases pedidas, uma depois da outra. `ufs` limita a PGFN, o CNES e as bases da fase 24 (vazia = o país todo).
pub async fn importar(
    db: &Db,
    fontes: &[String],
    ufs: &[String],
    nao_previdenciaria: bool,
    t: &Trabalho,
) -> Resultado<String> {
    let (mut feitos, mut falhas) = (Vec::new(), Vec::new());
    for f in fontes {
        if t.cancelado() {
            return Err(Erro::Regra("Importação cancelada".into()));
        }
        let nome = BASES.iter().find(|b| b.0 == f).map(|b| b.1).unwrap_or(f);
        let r = match f.as_str() {
            "pgfn" => pgfn::importar(db, ufs, nao_previdenciaria, t).await,
            "sif" => sif::importar(db, t).await,
            "semad" => semad::importar(db, t).await,
            "sancoes" => sancoes::importar(db, t).await,
            "rntrc" => rntrc::importar(db, t).await,
            "cadastur" => cadastur::importar(db, t).await,
            "cnes_equip" => saude_equip::importar(db, ufs, t).await,
            "ibama_ctf" => ibama::importar(db, ufs, t).await,
            "inep_escolas" => escolas::importar(db, ufs, t).await,
            "emprego" => emprego::importar(db, ufs, t).await,
            "cat" => cat::importar(db, ufs, t).await,
            _ => continue,
        };
        // [F27-R05] a falha fica anotada por base e a importação segue para a próxima (antes, a primeira falha
        // parava as outras e o erro sumia)
        match r {
            Ok(n) => {
                let _ = Bases::apagar_falha(db, f).await;
                feitos.push(format!("{nome}: {} registros", eng_plataforma::dinheiro::milhar(n)));
            }
            Err(e) if t.cancelado() => return Err(e),
            Err(e) => {
                tracing::warn!("importação da base {f}: {e}");
                let _ = Bases::anotar_falha(db, f, &e.to_string()).await;
                falhas.push(format!("{nome}: {e}"));
            }
        }
    }
    if falhas.is_empty() {
        Ok(feitos.join("; "))
    } else {
        Err(Erro::Regra(format!(
            "{}{}Falharam: {}",
            feitos.join("; "),
            if feitos.is_empty() { "" } else { ". " },
            falhas.join("; ")
        )))
    }
}

/// Baixa um arquivo para a pasta das bases, com retomada e a barra de progresso.
pub(crate) async fn baixar(url: &str, nome: &str, t: &Trabalho) -> Resultado<PathBuf> {
    let destino = pasta().join(nome);
    let total = eng_sistema::ia::tamanho_remoto(url).await.unwrap_or(0);
    eng_sistema::disco::exigir(
        &eng_sistema::servidor_postgres::pasta_base(),
        total.saturating_mul(3),
        "baixar a base pública",
    )?;
    t.etapa(format!("Baixando {nome}"), total, "bytes");
    let _ = std::fs::remove_file(&destino);
    eng_sistema::ia::baixar(url, &destino, t).await?;
    Ok(destino)
}

/// Texto latin1 (os CSVs do governo vêm assim) sem espaços nas pontas.
pub(crate) fn latin1(b: &[u8]) -> String {
    b.iter()
        .map(|&c| c as char)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Conserta texto UTF-8 que foi lido como latin1 e gravado de novo ("VALENÃA" → "VALENÇA").
pub(crate) fn consertar_utf8(s: &str) -> String {
    if !s.contains('Ã') && !s.contains('Â') {
        return s.to_string();
    }
    let bytes: Option<Vec<u8>> = s.chars().map(|c| u8::try_from(u32::from(c)).ok()).collect();
    bytes
        .and_then(|b| String::from_utf8(b).ok())
        .unwrap_or_else(|| s.to_string())
}

/// Lê a data "dd/mm/aaaa" dos arquivos do governo.
pub(crate) fn ler_data_br(s: &str) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(s.trim(), "%d/%m/%Y").ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn conserta_texto_e_datas() {
        assert_eq!(consertar_utf8("VALEN\u{c3}\u{87}A"), "VALENÇA");
        assert_eq!(consertar_utf8("São Paulo"), "São Paulo");
        assert_eq!(latin1(b"  JO\xc3O "), "JOÃO");
        assert_eq!(
            ler_data_br("05/03/2031"),
            chrono::NaiveDate::from_ymd_opt(2031, 3, 5)
        );
        assert!(validar(&["semad".into(), "x".into()]).unwrap() == vec!["semad"]);
        assert!(validar(&[]).is_err());
    }
}
