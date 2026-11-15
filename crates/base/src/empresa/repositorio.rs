//! Repositório das empresas e contatos: todo o SQL das tabelas `empresa` e `contato`.

use super::modelo::{
    Contato, DadosContato, DadosEmpresa, Empresa, EmpresaExistente, EmpresaLista, FiltroEmpresa,
};
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::{self, limites, opcional, padrao_like, Db};
use sqlx::{Postgres, QueryBuilder};

/// Todo o SQL das empresas.
pub struct Empresas;

impl Repositorio for Empresas {
    type Entidade = Empresa;
    const TABELA: &'static str = "empresa";
    const NOME: &'static str = "Empresa";
    const APELIDO: &'static str = "e";
    const SELECT: &'static str = "SELECT e.id, e.codigo, e.razao_social, e.nome_fantasia, e.cnpj, e.cidade, e.uf, \
        e.endereco, e.bairro, e.cep, e.segmento, e.setor_id, e.municipio_ibge, e.cliente, e.fornecedor, e.cnae, \
        e.porte, e.data_abertura, e.situacao_receita, e.consultado_receita_em, e.origem, e.telefone, e.email, \
        e.observacoes, e.criado_em, e.arquivado_em FROM empresa e";
}

impl Empresas {
    /// Grava uma empresa nova (dados já conferidos) com o código dado; devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, codigo: &str, d: &DadosEmpresa) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO empresa (codigo, razao_social, nome_fantasia, cnpj, cidade, uf, endereco, bairro, cep, segmento, \
             cnae, porte, data_abertura, situacao_receita, consultado_receita_em, origem, telefone, email, observacoes, \
             setor_id, municipio_ibge, cliente, fornecedor) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, CASE WHEN $15 THEN LOCALTIMESTAMP(3) ELSE NULL END, $16, $17, $18, $19, $20, $21, $22, $23) RETURNING id",
        )
        .bind(codigo)
        .bind(&d.razao_social)
        .bind(&d.nome_fantasia)
        .bind(&d.cnpj)
        .bind(&d.cidade)
        .bind(&d.uf)
        .bind(&d.endereco)
        .bind(&d.bairro)
        .bind(&d.cep)
        .bind(&d.segmento)
        .bind(&d.cnae)
        .bind(&d.porte)
        .bind(d.data_abertura)
        .bind(&d.situacao_receita)
        .bind(d.consultado_receita)
        .bind(&d.origem)
        .bind(&d.telefone)
        .bind(&d.email)
        .bind(&d.observacoes)
        .bind(d.setor_id)
        .bind(d.municipio_ibge)
        .bind(d.cliente.unwrap_or(true))
        .bind(d.fornecedor)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca os dados da empresa (dados já conferidos).
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, d: &DadosEmpresa) -> Resultado<()> {
        sqlx::query(
            "UPDATE empresa SET razao_social=$1, nome_fantasia=$2, cnpj=$3, cidade=$4, uf=$5, endereco=$6, bairro=$7, cep=$8, \
             segmento=$9, cnae=$10, porte=$11, data_abertura=$12, situacao_receita=$13, \
             consultado_receita_em = CASE WHEN $14 THEN LOCALTIMESTAMP(3) ELSE consultado_receita_em END, \
             origem=$15, telefone=$16, email=$17, observacoes=$18, setor_id=$19, municipio_ibge=$20, cliente=$21, fornecedor=$22 WHERE id=$23",
        )
        .bind(&d.razao_social)
        .bind(&d.nome_fantasia)
        .bind(&d.cnpj)
        .bind(&d.cidade)
        .bind(&d.uf)
        .bind(&d.endereco)
        .bind(&d.bairro)
        .bind(&d.cep)
        .bind(&d.segmento)
        .bind(&d.cnae)
        .bind(&d.porte)
        .bind(d.data_abertura)
        .bind(&d.situacao_receita)
        .bind(d.consultado_receita)
        .bind(&d.origem)
        .bind(&d.telefone)
        .bind(&d.email)
        .bind(&d.observacoes)
        .bind(d.setor_id)
        .bind(d.municipio_ibge)
        .bind(d.cliente.unwrap_or(true))
        .bind(d.fornecedor)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Arquiva ou reativa.
    pub async fn marcar_arquivada(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<()> {
        sqlx::query("UPDATE empresa SET arquivado_em = CASE WHEN $1 THEN LOCALTIMESTAMP(3) ELSE NULL END WHERE id=$2")
            .bind(arquivar)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// O texto de segmento gravado (empresas de antes dos setores).
    pub async fn segmento_gravado(db: &Db, id: i64) -> Resultado<Option<String>> {
        Ok(
            sqlx::query_scalar::<_, Option<String>>("SELECT segmento FROM empresa WHERE id=$1")
                .bind(id)
                .fetch_optional(db)
                .await?
                .flatten(),
        )
    }

    /// A empresa com este CNPJ (só dígitos), se houver.
    pub async fn por_cnpj(db: &Db, cnpj: &str) -> Resultado<Option<EmpresaExistente>> {
        Ok(sqlx::query_as(
            "SELECT id, COALESCE(nome_fantasia, razao_social) AS nome FROM empresa WHERE cnpj=$1",
        )
        .bind(cnpj)
        .fetch_optional(db)
        .await?)
    }

    /// Já existe empresa com este CNPJ (só dígitos)? Dentro da transação: vê também as gravadas
    /// nela (importação de planilha com o mesmo CNPJ duas vezes).
    pub async fn existe_cnpj(tx: &mut Tx<'_>, cnpj: &str) -> Resultado<bool> {
        let r: Option<i64> = sqlx::query_scalar("SELECT id FROM empresa WHERE cnpj=$1")
            .bind(cnpj)
            .fetch_optional(&mut **tx)
            .await?;
        Ok(r.is_some())
    }

    /// A lista com filtro, paginada, por nome.
    pub async fn listar(db: &Db, f: &FiltroEmpresa) -> Resultado<Vec<EmpresaLista>> {
        let (lim, off) = limites(f.limite, f.pagina);
        let mut q: QueryBuilder<Postgres> = QueryBuilder::new(
            "SELECT e.id, e.codigo, e.razao_social, e.nome_fantasia, e.cnpj, e.cidade, e.uf, e.segmento, e.telefone, \
             (SELECT c.nome FROM contato c WHERE c.empresa_id=e.id AND c.arquivado_em IS NULL ORDER BY c.principal DESC, c.id LIMIT 1) AS contato_principal, \
             (SELECT COUNT(*) FROM oportunidade o WHERE o.empresa_id=e.id AND o.arquivado_em IS NULL AND o.estagio NOT IN ('ganha','perdida')) AS oportunidades_abertas, \
             e.arquivado_em FROM empresa e WHERE 1=1",
        );
        if !f.arquivadas {
            q.push(" AND e.arquivado_em IS NULL");
        }
        match f.papel.as_deref() {
            Some("fornecedor") => {
                q.push(" AND e.fornecedor");
            }
            Some("cliente") => {
                q.push(" AND e.cliente");
            }
            _ => {}
        }
        if let Some(t) = opcional(&f.texto) {
            let p = padrao_like(&t);
            let dig = if t.chars().any(|c| c.is_ascii_digit()) {
                db::normalizar_cnpj(&t)
            } else {
                String::new()
            };
            q.push(" AND (eng_norm(e.razao_social) LIKE ")
                .push_bind(p.clone())
                .push(" OR eng_norm(e.nome_fantasia) LIKE ")
                .push_bind(p.clone())
                .push(" OR eng_norm(e.codigo) LIKE ")
                .push_bind(p.clone())
                .push(" OR eng_norm(e.cidade) LIKE ")
                .push_bind(p.clone());
            if dig.len() >= 3 {
                q.push(" OR e.cnpj LIKE ").push_bind(format!("%{dig}%"));
            }
            q.push(" OR EXISTS (SELECT 1 FROM contato c WHERE c.empresa_id=e.id AND eng_norm(c.nome) LIKE ")
                .push_bind(p)
                .push("))");
        }
        if let Some(c) = opcional(&f.cidade) {
            q.push(" AND eng_norm(e.cidade) = eng_norm(")
                .push_bind(c)
                .push(")");
        }
        if let Some(s) = opcional(&f.segmento) {
            q.push(" AND e.segmento = ").push_bind(s);
        }
        q.push(" ORDER BY COALESCE(e.nome_fantasia, e.razao_social) LIMIT ")
            .push_bind(lim)
            .push(" OFFSET ")
            .push_bind(off);
        Ok(q.build_query_as::<EmpresaLista>().fetch_all(db).await?)
    }
}

/// Todo o SQL dos contatos.
pub struct Contatos;

impl Repositorio for Contatos {
    type Entidade = Contato;
    const TABELA: &'static str = "contato";
    const NOME: &'static str = "Contato";
    const APELIDO: &'static str = "c";
    const SELECT: &'static str =
        "SELECT c.id, c.empresa_id, c.nome, c.cargo, c.telefone, c.whatsapp, c.email, c.principal FROM contato c";
}

impl Contatos {
    /// Nenhum contato da empresa fica como principal (antes de marcar outro).
    pub async fn tirar_principal(tx: &mut Tx<'_>, empresa_id: i64) -> Resultado<()> {
        sqlx::query("UPDATE contato SET principal=FALSE WHERE empresa_id=$1")
            .bind(empresa_id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava um contato novo (telefones já conferidos); devolve o id.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        nome: &str,
        email: Option<&str>,
        d: &DadosContato,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO contato (empresa_id, nome, cargo, telefone, whatsapp, email, principal) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING id",
        )
        .bind(d.empresa_id)
        .bind(nome)
        .bind(opcional(&d.cargo))
        .bind(opcional(&d.telefone))
        .bind(opcional(&d.whatsapp))
        .bind(email)
        .bind(d.principal)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca os dados do contato `id` da empresa; `false` se nenhuma linha mudou.
    pub async fn atualizar(
        tx: &mut Tx<'_>,
        id: i64,
        nome: &str,
        email: Option<&str>,
        d: &DadosContato,
    ) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE contato SET nome=$1, cargo=$2, telefone=$3, whatsapp=$4, email=$5, principal=$6 WHERE id=$7 AND empresa_id=$8",
        )
        .bind(nome)
        .bind(opcional(&d.cargo))
        .bind(opcional(&d.telefone))
        .bind(opcional(&d.whatsapp))
        .bind(email)
        .bind(d.principal)
        .bind(id)
        .bind(d.empresa_id)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// O contato `id` é desta empresa?
    pub async fn existe(tx: &mut Tx<'_>, id: i64, empresa_id: i64) -> Resultado<bool> {
        let r: Option<i64> =
            sqlx::query_scalar("SELECT id FROM contato WHERE id=$1 AND empresa_id=$2")
                .bind(id)
                .bind(empresa_id)
                .fetch_optional(&mut **tx)
                .await?;
        Ok(r.is_some())
    }

    /// Os contatos da empresa (sem os arquivados), o principal primeiro.
    pub async fn da_empresa(db: &Db, empresa_id: i64) -> Resultado<Vec<Contato>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE c.empresa_id=$1 AND c.arquivado_em IS NULL ORDER BY c.principal DESC, c.nome",
            Self::SELECT
        ))
        .bind(empresa_id)
        .fetch_all(db)
        .await?)
    }
}
