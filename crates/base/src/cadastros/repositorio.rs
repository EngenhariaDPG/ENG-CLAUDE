//! Repositório dos cadastros: o SQL dos nomes, CNAE, municípios, setores e listas simples, e as
//! leituras de apoio que contam quem usa cada setor e cada item de lista (campanhas, segmentos,
//! ativos, títulos — módulos de cima que o Base não pode chamar).

use super::modelo::{Cnae, Municipio, SetorLinha};
use eng_plataforma::erro::Resultado;
use eng_plataforma::Tx;
use eng_sistema::db::{normalizar, padrao_like, Db};
use sqlx::{Postgres, QueryBuilder};

/// `arquivado_em` para arquivar (`true`) ou desarquivar.
fn arquivado_em(arquivar: bool) -> &'static str {
    if arquivar {
        "CURRENT_TIMESTAMP(3)"
    } else {
        "NULL"
    }
}

/// Os nomes de uma tabela de cadastro, para achar repetidos.
pub struct Nomes;

impl Nomes {
    /// (id, nome) de todos os registros da tabela, menos `exceto` (e só os ativos, se pedido).
    pub async fn todos(
        db: &Db,
        tabela: &str,
        coluna: &str,
        exceto: Option<i64>,
        so_ativos: bool,
    ) -> Resultado<Vec<(i64, String)>> {
        let sql = format!(
            "SELECT id, {coluna} FROM {tabela} WHERE id <> $1{}",
            if so_ativos {
                " AND arquivado_em IS NULL"
            } else {
                ""
            }
        );
        Ok(sqlx::query_as(&sql)
            .bind(exceto.unwrap_or(-1))
            .fetch_all(db)
            .await?)
    }
}

/// A tabela oficial de CNAE (só leitura; vem com o Eng).
pub struct Cnaes;

impl Cnaes {
    const SELECT: &'static str =
        "SELECT codigo, descricao, classe, classe_descricao, secao, secao_descricao FROM cnae";

    /// Os que começam com os dígitos (divisão, grupo, classe ou o código inteiro).
    pub async fn pelo_inicio(db: &Db, digitos: &str) -> Resultado<Vec<Cnae>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE LPAD(codigo::text, 7, '0') LIKE $1 ORDER BY codigo LIMIT 60",
            Self::SELECT
        ))
        .bind(format!("{digitos}%"))
        .fetch_all(db)
        .await?)
    }

    /// Os que têm todas as palavras na descrição ou nas atividades (descrição primeiro).
    pub async fn pelas_palavras(db: &Db, palavras: &[String]) -> Resultado<Vec<Cnae>> {
        let mut q = QueryBuilder::<Postgres>::new(format!("{} WHERE 1=1", Self::SELECT));
        for p in palavras {
            let like = padrao_like(p);
            q.push(" AND (eng_norm(descricao) LIKE ")
                .push_bind(like.clone())
                .push(" OR eng_norm(palavras) LIKE ")
                .push_bind(like)
                .push(")");
        }
        if let Some(primeira) = palavras.first() {
            // quem tem a palavra na descrição vem antes de quem só tem nas atividades
            q.push(" ORDER BY (eng_norm(descricao) LIKE ")
                .push_bind(padrao_like(primeira))
                .push(") DESC, codigo");
        }
        q.push(" LIMIT 40");
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// Os códigos que existem, dentre os dados.
    pub async fn existentes(db: &Db, codigos: &[i32]) -> Resultado<Vec<i32>> {
        if codigos.is_empty() {
            return Ok(vec![]);
        }
        let mut q = QueryBuilder::<Postgres>::new("SELECT codigo FROM cnae WHERE codigo IN (");
        let mut s = q.separated(",");
        for c in codigos {
            s.push_bind(*c);
        }
        q.push(")");
        Ok(q.build_query_scalar().fetch_all(db).await?)
    }

    /// Os CNAEs dos códigos, por código.
    pub async fn por_codigos(db: &Db, codigos: &[i32]) -> Resultado<Vec<Cnae>> {
        if codigos.is_empty() {
            return Ok(vec![]);
        }
        let mut q = QueryBuilder::<Postgres>::new(format!("{} WHERE codigo IN (", Self::SELECT));
        let mut s = q.separated(",");
        for c in codigos {
            s.push_bind(*c);
        }
        q.push(") ORDER BY codigo");
        Ok(q.build_query_as().fetch_all(db).await?)
    }
}

/// A tabela oficial de municípios (só leitura; vem com o Eng).
pub struct Municipios;

impl Municipios {
    const SELECT: &'static str = "SELECT codigo_ibge, nome, uf, codigo_receita, ddd FROM municipio";

    /// Os que começam com o texto (capitais primeiro), da UF se dada.
    pub async fn buscar(db: &Db, uf: Option<&str>, texto: &str) -> Resultado<Vec<Municipio>> {
        let mut q =
            QueryBuilder::<Postgres>::new(format!("{} WHERE eng_norm(nome) LIKE ", Self::SELECT));
        q.push_bind(format!("{}%", normalizar(texto.trim()).replace('%', "")));
        if let Some(u) = uf.filter(|u| u.len() == 2) {
            q.push(" AND uf=").push_bind(u.to_uppercase());
        }
        q.push(" ORDER BY capital DESC, nome LIMIT 20");
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// O município com esse nome (comparado sem acento) na UF.
    pub async fn achar(db: &Db, uf: &str, nome: &str) -> Resultado<Option<Municipio>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE uf=$1 AND eng_norm(nome)=eng_norm($2)",
            Self::SELECT
        ))
        .bind(uf)
        .bind(nome)
        .fetch_optional(db)
        .await?)
    }
}

/// Todo o SQL dos setores (`setor`, `setor_cnae`).
pub struct Setores;

impl Setores {
    const SELECT: &'static str =
        "SELECT id, nome, observacao, palavras, incluir_secundarios, origem, arquivado_em FROM setor";

    /// As linhas dos setores por nome (os arquivados também, se pedido).
    pub async fn linhas(db: &Db, arquivados: bool) -> Resultado<Vec<SetorLinha>> {
        Ok(sqlx::query_as(&format!(
            "{}{} ORDER BY nome",
            Self::SELECT,
            if arquivados {
                ""
            } else {
                " WHERE arquivado_em IS NULL"
            }
        ))
        .fetch_all(db)
        .await?)
    }

    /// A linha do setor `id`.
    pub async fn linha(db: &Db, id: i64) -> Resultado<Option<SetorLinha>> {
        Ok(sqlx::query_as(&format!("{} WHERE id=$1", Self::SELECT))
            .bind(id)
            .fetch_optional(db)
            .await?)
    }

    /// Todas as ligações setor → CNAE, por CNAE.
    pub async fn cnaes_de_todos(db: &Db) -> Resultado<Vec<(i64, i32)>> {
        Ok(
            sqlx::query_as("SELECT setor_id, cnae FROM setor_cnae ORDER BY cnae")
                .fetch_all(db)
                .await?,
        )
    }

    /// Os ids de setor guardados nos filtros das campanhas e segmentos ativos (JSON), um texto por
    /// registro. Leitura de apoio (prospecção e vendas ficam acima do Base).
    pub async fn usos(db: &Db) -> Resultado<Vec<String>> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE(filtros->'setores', '[]')::text FROM campanha WHERE arquivado_em IS NULL \
             UNION ALL SELECT COALESCE(filtros->'setores', '[]')::text FROM segmento WHERE arquivado_em IS NULL",
        )
        .fetch_all(db)
        .await?)
    }

    /// Grava um setor novo; devolve o id.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        nome: &str,
        observacao: Option<&str>,
        palavras: Option<&str>,
        incluir_secundarios: bool,
        origem: &str,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO setor (nome, observacao, palavras, incluir_secundarios, origem) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(nome)
        .bind(observacao)
        .bind(palavras)
        .bind(incluir_secundarios)
        .bind(origem)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca os dados do setor; `false` se o setor não existe.
    pub async fn atualizar(
        tx: &mut Tx<'_>,
        id: i64,
        nome: &str,
        observacao: Option<&str>,
        palavras: Option<&str>,
        incluir_secundarios: bool,
    ) -> Resultado<bool> {
        sqlx::query(
            "UPDATE setor SET nome=$1, observacao=$2, palavras=$3, incluir_secundarios=$4 WHERE id=$5",
        )
        .bind(nome)
        .bind(observacao)
        .bind(palavras)
        .bind(incluir_secundarios)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        let existe: Option<i64> = sqlx::query_scalar("SELECT id FROM setor WHERE id=$1")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
        Ok(existe.is_some())
    }

    /// Os CNAEs do setor passam a ser exatamente estes.
    pub async fn trocar_cnaes(tx: &mut Tx<'_>, id: i64, codigos: &[i32]) -> Resultado<()> {
        sqlx::query("DELETE FROM setor_cnae WHERE setor_id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        for c in codigos {
            sqlx::query("INSERT INTO setor_cnae (setor_id, cnae) VALUES ($1, $2)")
                .bind(id)
                .bind(c)
                .execute(&mut **tx)
                .await?;
        }
        Ok(())
    }

    /// Arquiva ou desarquiva.
    pub async fn marcar_arquivado(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<()> {
        sqlx::query(&format!(
            "UPDATE setor SET arquivado_em={} WHERE id=$1",
            arquivado_em(arquivar)
        ))
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}
