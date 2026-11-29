//! O SQL do SINAPI (F10-R07, migração 0015): `catalogo.sinapi_item` (um item por mês, desoneração, tipo e código, com
//! os preços das UFs num JSON) e `catalogo.sinapi_importacao` (o que foi importado de cada mês). As regras ficam em
//! `mod.rs`.

use super::ler::ItemSinapi;
use super::PrecoSinapi;
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::Resultado;
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use sqlx::types::Json;
use sqlx::{Postgres, QueryBuilder};
use std::collections::BTreeMap;

/// Linhas por `INSERT`.
const LOTE: usize = 1000;

/// A importação de um mês.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaImportacao {
    /// O mês.
    pub mes: NaiveDate,
    /// O nome do arquivo escolhido.
    pub arquivo: Option<String>,
    /// Quantos itens.
    pub itens: i32,
    /// Quando.
    pub importado_em: NaiveDateTime,
}

/// Todo o SQL do SINAPI.
pub struct Sinapi;

impl Sinapi {
    /// Troca os itens do mês pelos lidos agora e anota a importação (na transação de quem chama).
    pub async fn gravar_mes(
        tx: &mut Tx<'_>,
        mes: NaiveDate,
        itens: &[ItemSinapi],
        arquivo: &str,
    ) -> Resultado<()> {
        sqlx::query("DELETE FROM catalogo.sinapi_item WHERE mes = $1")
            .bind(mes)
            .execute(&mut **tx)
            .await?;
        for lote in itens.chunks(LOTE) {
            let mut q = QueryBuilder::<Postgres>::new(
                "INSERT INTO catalogo.sinapi_item (mes, desonerado, tipo, codigo, descricao, unidade, precos) ",
            );
            q.push_values(lote, |mut b, i| {
                let precos: BTreeMap<&str, String> = i
                    .precos
                    .iter()
                    .map(|(u, p)| (u.as_str(), format!("{p:.2}")))
                    .collect();
                b.push_bind(mes)
                    .push_bind(i.desonerado)
                    .push_bind(i.tipo)
                    .push_bind(&i.codigo)
                    .push_bind(&i.descricao)
                    .push_bind(&i.unidade)
                    .push_bind(Json(precos));
            });
            // o mesmo código repetido numa aba fica com a primeira linha
            q.push(" ON CONFLICT DO NOTHING");
            q.build().execute(&mut **tx).await?;
        }
        sqlx::query(
            "INSERT INTO catalogo.sinapi_importacao (mes, arquivo, itens) VALUES ($1, $2, $3) \
             ON CONFLICT (mes) DO UPDATE SET arquivo = EXCLUDED.arquivo, itens = EXCLUDED.itens, \
             importado_em = LOCALTIMESTAMP(3)",
        )
        .bind(mes)
        .bind(arquivo)
        .bind(itens.len() as i32)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// A importação do mês mais novo.
    pub async fn ultima(db: &Db) -> Resultado<Option<LinhaImportacao>> {
        Ok(sqlx::query_as(
            "SELECT mes, arquivo, itens, importado_em FROM catalogo.sinapi_importacao ORDER BY mes DESC LIMIT 1",
        )
        .fetch_optional(db)
        .await?)
    }

    /// Busca no mês pelo código (igual) ou pelas palavras da descrição (todas), com o preço da UF.
    pub async fn buscar(
        db: &Db,
        mes: NaiveDate,
        desonerado: bool,
        uf: &str,
        texto: &str,
        tipo: Option<&str>,
    ) -> Resultado<Vec<PrecoSinapi>> {
        let mut q =
            QueryBuilder::<Postgres>::new("SELECT tipo, codigo, descricao, unidade, (precos ->> ");
        q.push_bind(uf.to_string())
            .push(")::numeric AS preco FROM catalogo.sinapi_item WHERE mes = ")
            .push_bind(mes)
            .push(" AND desonerado = ")
            .push_bind(desonerado);
        if let Some(t) = tipo {
            q.push(" AND tipo = ").push_bind(t.to_string());
        }
        let palavras: Vec<&str> = texto
            .split_whitespace()
            .filter(|p| p.chars().count() >= 2)
            .take(6)
            .collect();
        q.push(" AND (codigo = ")
            .push_bind(texto.trim().to_string())
            .push(" OR (TRUE");
        for p in &palavras {
            q.push(" AND eng_norm(descricao) LIKE '%' || eng_norm(")
                .push_bind(p.to_string())
                .push(") || '%'");
        }
        q.push(if palavras.is_empty() {
            " AND FALSE))"
        } else {
            "))"
        });
        q.push(" ORDER BY (codigo = ")
            .push_bind(texto.trim().to_string())
            .push(") DESC, length(descricao), codigo LIMIT 50");
        Ok(q.build_query_as().fetch_all(db).await?)
    }
}
