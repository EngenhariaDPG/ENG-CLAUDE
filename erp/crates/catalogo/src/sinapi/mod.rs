//! Os preços de referência do SINAPI (Caixa) no Eng ERP (fase 10, F10-R07).
//!
//! O Denys baixa no site da Caixa o pacote do mês (o site recusa programas) e escolhe o arquivo em Catálogo →
//! "Importar o SINAPI". O ERP lê os insumos e as composições, com e sem desoneração, de todas as UFs ([`ler`]) e grava o
//! mês ([`repositorio`]); os meses anteriores ficam. Na composição do serviço e do item do orçamento, "Buscar no
//! SINAPI" acha pelo código ou pela descrição e escreve a linha com o código, a descrição, a unidade, o preço da UF
//! escolhida e o mês de referência.

pub mod ler;
pub mod repositorio;

use base64::Engine;
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::Db;
use repositorio::Sinapi;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// O arquivo escolhido na tela: o caminho (programa instalado) ou o conteúdo em base64 (navegador).
#[derive(Debug, Clone, Deserialize, TS)]
pub struct ArquivoSinapi {
    /// O caminho no computador.
    #[ts(optional = nullable)]
    pub caminho: Option<String>,
    /// O nome do arquivo (com `conteudo`).
    #[ts(optional = nullable)]
    pub nome: Option<String>,
    /// O conteúdo em base64 (com ou sem o prefixo `data:`).
    #[ts(optional = nullable)]
    pub conteudo: Option<String>,
}

/// O que está importado.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct EstadoSinapi {
    /// O mês mais novo importado.
    #[ts(optional = nullable)]
    pub mes: Option<NaiveDate>,
    /// O arquivo dele.
    #[ts(optional = nullable)]
    pub arquivo: Option<String>,
    /// Quantos itens (insumos e composições, com e sem desoneração).
    pub itens: i32,
    /// Quando foi importado.
    #[ts(optional = nullable)]
    pub importado_em: Option<NaiveDateTime>,
}

/// Um insumo ou composição achado na busca, com o preço da UF.
#[derive(Debug, Clone, Serialize, TS, PartialEq, sqlx::FromRow)]
pub struct PrecoSinapi {
    /// "insumo" ou "composicao".
    pub tipo: String,
    /// O código da Caixa.
    pub codigo: String,
    /// A descrição.
    pub descricao: String,
    /// A unidade.
    #[ts(optional = nullable)]
    pub unidade: Option<String>,
    /// O preço na UF escolhida (vazio: a Caixa não publicou para ela).
    #[ts(type = "string | null")]
    pub preco: Option<Decimal>,
}

/// O resultado da busca: o mês de referência e os itens.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct BuscaSinapi {
    /// O mês de referência dos preços.
    #[ts(optional = nullable)]
    pub mes: Option<NaiveDate>,
    /// Os itens (até 50).
    pub itens: Vec<PrecoSinapi>,
}

/// Os bytes do arquivo escolhido e o nome dele.
async fn bytes_do(a: &ArquivoSinapi) -> Resultado<(Vec<u8>, String)> {
    if let Some(c) = a
        .caminho
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty())
    {
        let nome = std::path::Path::new(c)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        return Ok((tokio::fs::read(c).await?, nome));
    }
    let conteudo = a
        .conteudo
        .as_deref()
        .ok_or_else(|| Erro::validacao("arquivo", "Escolha o arquivo do SINAPI"))?;
    let b64 = conteudo.split_once(',').map(|(_, d)| d).unwrap_or(conteudo);
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .map_err(|_| Erro::validacao("arquivo", "O arquivo não chegou inteiro"))?;
    Ok((bytes, a.nome.clone().unwrap_or_default()))
}

/// Importa o arquivo (o mês dele troca o que já havia do mesmo mês), com a auditoria na mesma transação.
pub async fn importar(db: &Db, a: ArquivoSinapi) -> Resultado<EstadoSinapi> {
    let (bytes, nome) = bytes_do(&a).await?;
    let n = nome.clone();
    let leitura = tokio::task::spawn_blocking(move || ler::ler(bytes, &n))
        .await
        .map_err(|e| Erro::Regra(format!("SINAPI: {e}")))??;
    let mut tx = db.begin().await?;
    Sinapi::gravar_mes(&mut tx, leitura.mes, &leitura.itens, &nome).await?;
    let resumo =
        serde_json::json!({ "mes": leitura.mes, "itens": leitura.itens.len(), "arquivo": nome });
    auditar(&mut tx, "sinapi", 0, "importar", None::<&()>, Some(&resumo)).await?;
    tx.commit().await?;
    estado(db).await
}

/// O mês mais novo importado.
pub async fn estado(db: &Db) -> Resultado<EstadoSinapi> {
    Ok(match Sinapi::ultima(db).await? {
        Some(l) => EstadoSinapi {
            mes: Some(l.mes),
            arquivo: l.arquivo,
            itens: l.itens,
            importado_em: Some(l.importado_em),
        },
        None => EstadoSinapi {
            mes: None,
            arquivo: None,
            itens: 0,
            importado_em: None,
        },
    })
}

/// Busca no mês mais novo, na UF e na desoneração escolhidas. `tipo`: "insumo", "composicao" ou vazio (os dois).
pub async fn buscar(
    db: &Db,
    texto: &str,
    uf: &str,
    desonerado: bool,
    tipo: Option<&str>,
) -> Resultado<BuscaSinapi> {
    let uf = uf.trim().to_uppercase();
    if !ler::UFS.contains(&uf.as_str()) {
        return Err(Erro::validacao("uf", "Escolha a UF"));
    }
    let tipo = tipo.filter(|t| ["insumo", "composicao"].contains(t));
    let Some(ultima) = Sinapi::ultima(db).await? else {
        return Ok(BuscaSinapi {
            mes: None,
            itens: vec![],
        });
    };
    if texto.trim().is_empty() {
        return Ok(BuscaSinapi {
            mes: Some(ultima.mes),
            itens: vec![],
        });
    }
    let itens = Sinapi::buscar(db, ultima.mes, desonerado, &uf, texto, tipo).await?;
    Ok(BuscaSinapi {
        mes: Some(ultima.mes),
        itens,
    })
}

#[cfg(test)]
mod testes;
