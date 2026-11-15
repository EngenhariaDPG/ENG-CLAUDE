//! Repositório da base da Receita local: todo o SQL de `receita_estabelecimento`, `receita_empresa`,
//! `receita_socio`, `receita_cnae`, `receita_municipio` e `receita_importacao`.
//!
//! A base é um espelho dos dados abertos (um cache refeito a cada importação), por isso aqui se
//! apaga de verdade: não é registro do escritório, não tem auditoria nem arquivamento.

use super::leitura::{LinhaEmpresa, LinhaEstabelecimento, LinhaSocio};
use super::{Codigo, MunicipioReceita, UfImportada};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use sqlx::QueryBuilder;
use std::collections::HashSet;

/// Tira as chaves repetidas do lote, ficando com a última ocorrência. O PostgreSQL não
/// aceita a mesma chave duas vezes num `INSERT ... ON CONFLICT DO UPDATE`.
fn sem_repetidos<T, K: std::hash::Hash + Eq>(linhas: &[T], chave: impl Fn(&T) -> K) -> Vec<&T> {
    let mut vistos = HashSet::new();
    let mut v: Vec<&T> = linhas
        .iter()
        .rev()
        .filter(|l| vistos.insert(chave(l)))
        .collect();
    v.reverse();
    v
}

/// A base da Receita no banco.
pub(super) struct BaseDaReceita;

impl BaseDaReceita {
    /// Grava um lote de estabelecimentos (o repetido fica como estava).
    pub async fn gravar_estabelecimentos(
        db: &Db,
        linhas: &[LinhaEstabelecimento],
    ) -> Resultado<()> {
        let mut q = QueryBuilder::new(
            "INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, matriz, nome_fantasia, data_inicio, \
             cnae_principal, cnaes_secundarios, tipo_logradouro, logradouro, numero, complemento, bairro, cep, \
             uf, municipio, telefone1, telefone2, email) ",
        );
        q.push_values(linhas, |mut b, l| {
            b.push_bind(&l.cnpj)
                .push_bind(l.cnpj_basico)
                .push_bind(l.matriz)
                .push_bind(&l.nome_fantasia)
                .push_bind(l.data_inicio)
                .push_bind(l.cnae_principal)
                .push_bind(&l.cnaes_secundarios)
                .push_bind(&l.tipo_logradouro)
                .push_bind(&l.logradouro)
                .push_bind(&l.numero)
                .push_bind(&l.complemento)
                .push_bind(&l.bairro)
                .push_bind(&l.cep)
                .push_bind(&l.uf)
                .push_bind(l.municipio)
                .push_bind(&l.telefone1)
                .push_bind(&l.telefone2)
                .push_bind(&l.email);
        });
        q.push(" ON CONFLICT DO NOTHING");
        q.build().execute(db).await?;
        Ok(())
    }

    /// Grava um lote de empresas (a repetida é atualizada).
    pub async fn gravar_empresas(db: &Db, linhas: &[LinhaEmpresa]) -> Resultado<()> {
        let linhas = sem_repetidos(linhas, |l| l.cnpj_basico);
        let mut q = QueryBuilder::new(
            "INSERT INTO receita_empresa (cnpj_basico, razao_social, natureza_juridica, capital_social, porte) ",
        );
        q.push_values(linhas, |mut b, l| {
            b.push_bind(l.cnpj_basico)
                .push_bind(&l.razao_social)
                .push_bind(l.natureza_juridica)
                .push_bind(l.capital_social)
                .push_bind(&l.porte);
        });
        q.push(
            " ON CONFLICT (cnpj_basico) DO UPDATE SET razao_social=EXCLUDED.razao_social, \
             natureza_juridica=EXCLUDED.natureza_juridica, capital_social=EXCLUDED.capital_social, porte=EXCLUDED.porte",
        );
        q.build().execute(db).await?;
        Ok(())
    }

    /// Grava um lote de sócios.
    pub async fn gravar_socios(db: &Db, linhas: &[LinhaSocio]) -> Resultado<()> {
        let mut q = QueryBuilder::new(
            "INSERT INTO receita_socio (cnpj_basico, nome, tipo, qualificacao, data_entrada) ",
        );
        q.push_values(linhas, |mut b, l| {
            b.push_bind(l.cnpj_basico)
                .push_bind(&l.nome)
                .push_bind(l.tipo)
                .push_bind(l.qualificacao)
                .push_bind(l.data_entrada);
        });
        q.push(" ON CONFLICT DO NOTHING");
        q.build().execute(db).await?;
        Ok(())
    }

    /// Grava um lote de uma tabela de códigos (`receita_cnae` ou `receita_municipio`).
    pub async fn gravar_codigos(db: &Db, tabela: &str, lote: &[(i32, String)]) -> Resultado<()> {
        let (col, maiusculas) = match tabela {
            "receita_cnae" => ("descricao", false),
            _ => ("nome", true),
        };
        let unicos = sem_repetidos(lote, |(c, _)| *c);
        let mut q = QueryBuilder::new(format!("INSERT INTO {tabela} (codigo, {col}) "));
        q.push_values(unicos, |mut b, (c, d)| {
            let d = if maiusculas {
                eng_base::cnpj::capitalizar(d)
            } else {
                d.clone()
            };
            b.push_bind(*c)
                .push_bind(d.chars().take(250).collect::<String>());
        });
        q.push(format!(
            " ON CONFLICT (codigo) DO UPDATE SET {col}=EXCLUDED.{col}"
        ));
        q.build().execute(db).await?;
        Ok(())
    }

    /// Apaga um pedaço (até 20 mil) dos estabelecimentos da UF; devolve quantos apagou.
    pub async fn apagar_pedaco_da_uf(db: &Db, uf: &str) -> Resultado<u64> {
        let r = sqlx::query(
            "DELETE FROM receita_estabelecimento WHERE ctid IN \
             (SELECT ctid FROM receita_estabelecimento WHERE uf=$1 LIMIT 20000)",
        )
        .bind(uf)
        .execute(db)
        .await?;
        Ok(r.rows_affected())
    }

    /// Esquece que a UF foi importada.
    pub async fn esquecer_importacao(db: &Db, uf: &str) -> Resultado<()> {
        sqlx::query("DELETE FROM receita_importacao WHERE uf=$1")
            .bind(uf)
            .execute(db)
            .await?;
        Ok(())
    }

    /// Apaga os sócios das empresas (a importação grava os atuais depois).
    pub async fn apagar_socios(db: &Db, basicos: &[i32]) -> Resultado<()> {
        sqlx::query("DELETE FROM receita_socio WHERE cnpj_basico = ANY($1)")
            .bind(basicos)
            .execute(db)
            .await?;
        Ok(())
    }

    /// Anota a UF importada, o mês dos arquivos e quantos estabelecimentos vieram.
    pub async fn registrar_importacao(
        db: &Db,
        uf: &str,
        mes: &str,
        estabelecimentos: i64,
    ) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO receita_importacao (uf, mes, estabelecimentos) VALUES ($1, $2, $3) \
             ON CONFLICT (uf) DO UPDATE SET mes=EXCLUDED.mes, estabelecimentos=EXCLUDED.estabelecimentos, importado_em=LOCALTIMESTAMP(3)",
        )
        .bind(uf)
        .bind(mes)
        .bind(estabelecimentos)
        .execute(db)
        .await?;
        Ok(())
    }

    /// Apaga empresas sem estabelecimento e sócios sem empresa.
    pub async fn limpar_orfaos(db: &Db) -> Resultado<()> {
        sqlx::query(
            "DELETE FROM receita_empresa e WHERE NOT EXISTS \
             (SELECT 1 FROM receita_estabelecimento s WHERE s.cnpj_basico=e.cnpj_basico)",
        )
        .execute(db)
        .await?;
        sqlx::query(
            "DELETE FROM receita_socio so WHERE NOT EXISTS \
             (SELECT 1 FROM receita_empresa e WHERE e.cnpj_basico=so.cnpj_basico)",
        )
        .execute(db)
        .await?;
        Ok(())
    }

    /// As UFs importadas.
    pub async fn importadas(db: &Db) -> Resultado<Vec<UfImportada>> {
        Ok(sqlx::query_as(
            "SELECT uf, mes, estabelecimentos, importado_em FROM receita_importacao ORDER BY uf",
        )
        .fetch_all(db)
        .await?)
    }

    /// Espaço ocupado pelas tabelas da Receita (bytes, com índices).
    pub async fn tamanho(db: &Db) -> Resultado<u64> {
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COALESCE(SUM(pg_total_relation_size(c.oid)), 0)::bigint FROM pg_class c \
             JOIN pg_namespace s ON s.oid = c.relnamespace \
             WHERE s.nspname = 'crm' AND c.relkind = 'r' AND c.relname LIKE 'receita\\_%'",
        )
        .fetch_one(db)
        .await?;
        Ok(n.max(0) as u64)
    }

    /// CNAEs cujo código começa pelos dígitos.
    pub async fn cnaes_pelo_codigo(db: &Db, digitos: &str) -> Resultado<Vec<Codigo>> {
        Ok(sqlx::query_as(
            "SELECT codigo, descricao FROM receita_cnae WHERE CAST(codigo AS TEXT) LIKE $1 ORDER BY codigo LIMIT 50",
        )
        .bind(format!("{digitos}%"))
        .fetch_all(db)
        .await?)
    }

    /// CNAEs com todas as palavras na descrição (até seis palavras de duas letras ou mais).
    pub async fn cnaes_pelo_texto(db: &Db, texto: &str) -> Resultado<Vec<Codigo>> {
        let mut q = QueryBuilder::new("SELECT codigo, descricao FROM receita_cnae WHERE 1=1");
        for palavra in texto.split_whitespace().filter(|p| p.len() >= 2).take(6) {
            q.push(" AND eng_norm(descricao) LIKE ")
                .push_bind(eng_sistema::db::padrao_like(palavra));
        }
        q.push(" ORDER BY codigo LIMIT 50");
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// Municípios das UFs com estabelecimentos, pelo nome, dos que têm mais para os que têm menos.
    pub async fn municipios(
        db: &Db,
        ufs: &[String],
        texto: &str,
    ) -> Resultado<Vec<MunicipioReceita>> {
        let mut q = QueryBuilder::new(
            "SELECT m.codigo, m.nome, x.uf, x.n AS estabelecimentos FROM (SELECT municipio, uf, COUNT(*) n FROM receita_estabelecimento WHERE uf IN (",
        );
        let mut sep = q.separated(", ");
        for u in ufs {
            sep.push_bind(u);
        }
        q.push(") GROUP BY municipio, uf) x JOIN receita_municipio m ON m.codigo=x.municipio");
        if !texto.trim().is_empty() {
            q.push(" WHERE eng_norm(m.nome) LIKE ")
                .push_bind(eng_sistema::db::padrao_like(texto));
        }
        q.push(" ORDER BY x.n DESC LIMIT 60");
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// Descrição do CNAE.
    pub async fn nome_do_cnae(db: &Db, codigo: i32) -> Resultado<Option<String>> {
        let r: Option<(String,)> =
            sqlx::query_as("SELECT descricao FROM receita_cnae WHERE codigo=$1")
                .bind(codigo)
                .fetch_optional(db)
                .await?;
        Ok(r.map(|x| x.0))
    }

    /// Nome do município.
    pub async fn nome_do_municipio(db: &Db, codigo: i32) -> Resultado<Option<String>> {
        let r: Option<(String,)> =
            sqlx::query_as("SELECT nome FROM receita_municipio WHERE codigo=$1")
                .bind(codigo)
                .fetch_optional(db)
                .await?;
        Ok(r.map(|x| x.0))
    }

    /// UF do município, pela primeira empresa achada nele.
    pub async fn uf_do_municipio(db: &Db, codigo: i32) -> Resultado<Option<String>> {
        let r: Option<(String,)> =
            sqlx::query_as("SELECT uf FROM receita_estabelecimento WHERE municipio=$1 LIMIT 1")
                .bind(codigo)
                .fetch_optional(db)
                .await?;
        Ok(r.map(|x| x.0))
    }
}
