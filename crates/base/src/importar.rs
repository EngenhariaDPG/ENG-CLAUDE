//! Importação de empresas por CSV (separador `;` ou `,`, cabeçalho na 1ª linha).
//!
//! Colunas reconhecidas (sem acento, maiúsculas ou minúsculas): razao_social / razao / nome,
//! nome_fantasia / fantasia, cnpj, cidade, uf, segmento, origem, telefone, email, observacoes.
//! Empresas com CNPJ já cadastrado são ignoradas.

use crate::empresa::{inserir_empresa, DadosEmpresa};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{auditar_acao, Db};
use serde::Serialize;
use ts_rs::TS;

/// O que a importação fez.
#[derive(Debug, Serialize, Default, TS)]
pub struct ResultadoImportacao {
    /// Empresas cadastradas.
    pub importadas: usize,
    /// Linhas puladas (empresa já existente ou sem nome)
    pub ignoradas: usize,
    /// Erros por linha.
    pub erros: Vec<String>,
}

fn normalizar_cabecalho(s: &str) -> String {
    let s = s.trim().trim_start_matches('\u{feff}').to_lowercase();
    let s: String = s
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ã' | 'â' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'õ' | 'ô' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            ' ' | '-' => '_',
            c => c,
        })
        .collect();
    match s.as_str() {
        "razao" | "nome" | "empresa" | "razao_social" => "razao_social".into(),
        "fantasia" | "nome_fantasia" => "nome_fantasia".into(),
        "e_mail" | "email" => "email".into(),
        "fone" | "telefone" | "celular" => "telefone".into(),
        "obs" | "observacao" | "observacoes" => "observacoes".into(),
        _ => s,
    }
}

/// Importa as empresas da planilha (CSV) numa transação só; CNPJ já cadastrado é ignorado e
/// linha com erro vai para a lista de erros (as outras entram).
pub async fn empresas_csv(db: &Db, texto: &str) -> Resultado<ResultadoImportacao> {
    let (mut rdr, cab) = ler_csv(texto)?;
    let col = |reg: &csv::StringRecord, nome: &str| coluna(&cab, reg, nome);

    let mut res = ResultadoImportacao::default();
    let mut tx = db.begin().await?;
    for (n, reg) in rdr.records().enumerate() {
        let linha = n + 2;
        let reg = match reg {
            Ok(r) => r,
            Err(e) => {
                res.erros.push(format!("Linha {linha}: {e}"));
                continue;
            }
        };
        // setor pelo nome cadastrado; origem pela chave ou pelo nome que aparece na tela
        let setor_id = match col(&reg, "segmento").or_else(|| col(&reg, "setor")) {
            Some(n) => {
                match crate::cadastros::nome_existente(db, "setor", "nome", &n, None, true).await? {
                    Some((id, _)) => Some(id),
                    None => {
                        res.erros.push(format!(
                        "Linha {linha}: setor \"{n}\" não está cadastrado (Cadastros → Setores)"
                    ));
                        continue;
                    }
                }
            }
            None => None,
        };
        let mut d = dados_da_linha(&cab, &reg, setor_id);
        d = match d.normalizar() {
            Ok(d) => d,
            Err(e) => {
                res.erros.push(format!("Linha {linha}: {e}"));
                continue;
            }
        };
        if let Err(e) = crate::empresa::validar_referencias(&mut d, db, None).await {
            res.erros.push(format!("Linha {linha}: {e}"));
            continue;
        }
        if let Some(c) = &d.cnpj {
            let cnpj = eng_sistema::db::normalizar_cnpj(c);
            if crate::empresa::Empresas::existe_cnpj(&mut tx, &cnpj).await? {
                res.ignoradas += 1;
                continue;
            }
        }
        let id = inserir_empresa(&mut tx, &d).await?;
        auditar_acao(&mut tx, "empresa", id, "importar").await?;
        res.importadas += 1;
    }
    tx.commit().await?;
    Ok(res)
}

/// Abre o CSV (separador `;` ou `,`, o que aparecer mais na primeira linha) e lê o cabeçalho.
fn ler_csv(texto: &str) -> Resultado<(csv::Reader<&[u8]>, Vec<String>)> {
    let primeira = texto.lines().next().unwrap_or("");
    let sep = if primeira.matches(';').count() >= primeira.matches(',').count() {
        b';'
    } else {
        b','
    };
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(sep)
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(texto.as_bytes());
    let cab: Vec<String> = rdr
        .headers()
        .map_err(|e| Erro::Parametros(format!("CSV inválido: {e}")))?
        .iter()
        .map(normalizar_cabecalho)
        .collect();
    if !cab.iter().any(|c| c == "razao_social") {
        return Err(Erro::validacao(
            "arquivo",
            "O CSV precisa de uma coluna razao_social (ou nome)",
        ));
    }
    Ok((rdr, cab))
}

/// O valor de uma coluna pelo nome do cabeçalho (vazio = ausente).
fn coluna(cab: &[String], reg: &csv::StringRecord, nome: &str) -> Option<String> {
    cab.iter()
        .position(|c| c == nome)
        .and_then(|i| reg.get(i))
        .map(|s| s.to_string())
        .filter(|s| !s.trim().is_empty())
}

/// Os dados da empresa numa linha da planilha.
fn dados_da_linha(cab: &[String], reg: &csv::StringRecord, setor_id: Option<i64>) -> DadosEmpresa {
    let origem = coluna(cab, reg, "origem").map(|o| origem_da_planilha(&o));
    DadosEmpresa {
        setor_id,
        razao_social: coluna(cab, reg, "razao_social").unwrap_or_default(),
        nome_fantasia: coluna(cab, reg, "nome_fantasia"),
        cnpj: coluna(cab, reg, "cnpj"),
        cidade: coluna(cab, reg, "cidade"),
        uf: coluna(cab, reg, "uf"),
        origem: origem.or(Some("importacao".into())),
        telefone: coluna(cab, reg, "telefone"),
        email: coluna(cab, reg, "email"),
        observacoes: coluna(cab, reg, "observacoes"),
        endereco: coluna(cab, reg, "endereco"),
        bairro: coluna(cab, reg, "bairro"),
        cep: coluna(cab, reg, "cep"),
        ..Default::default()
    }
}

/// "Indicação", "indicacao", "Google Ads"… → chave da origem (desconhecida = "outro").
fn origem_da_planilha(o: &str) -> String {
    let k = crate::cadastros::chave_nome(o).replace(' ', "_");
    let rotulos = [
        ("indicacao", "indicacao"),
        ("google_ads", "google_ads"),
        ("google", "google_ads"),
        ("site", "site"),
        ("whatsapp", "whatsapp"),
        ("instaladores", "instaladores"),
        ("comunidade_de_instaladores", "instaladores"),
        ("prospeccao_ativa", "prospeccao_ativa"),
        ("prospeccao", "prospeccao_ativa"),
        ("cliente_antigo", "cliente_antigo"),
        ("importacao", "importacao"),
        ("campanha", "campanha"),
    ];
    rotulos
        .iter()
        .find(|(r, _)| *r == k)
        .map(|(_, v)| v.to_string())
        .unwrap_or_else(|| "outro".into())
}
